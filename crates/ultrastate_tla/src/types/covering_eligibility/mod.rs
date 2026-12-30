// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

mod covering_stutter;
mod covering_walk;

use std::collections::HashSet;

use tla_tools_resolve::{DefBody, DefId, Expr, ExprKind};

use crate::utils::patterns::global_call;
use crate::{ClusterShape, HistoryCovering, Location, Refusal, Stuttering, SubsetError, TlaModule};
use covering_stutter::is_stuttering_unchanged;
use covering_walk::{find_event_or_out_read, find_net_read_in_def, find_net_read_in_expr};

/// Result of the static covering-eligibility check on a cluster specification.
///
/// [`ClusterShape::read`] enforces monotonic `net' = net \cup Range(r.out)` in the action and
/// non-removing message delivery in `Next`. [`CoveringEligibility::check`] verifies:
/// 1. `Init` initializes `net` to `{}`;
/// 2. `Step` and the operators it calls never read `net`;
/// 3. every history variable's update never reads `net`, and either guarantees `h' = h` when
///    `r.node = nodes[p]` ([`Stuttering::Always`]) or reads neither the event parameter nor `r.out`
///    ([`Stuttering::Checked`]);
/// 4. each requested claim is placed in `preserved` if it never reads `net`, or `not_covered`
///    otherwise.
///
/// This check inspects module-level definitions only, not model-configuration (`.cfg`)
/// replacements (`TlaModel` overrides). Callers loading a configuration must disallow or
/// separately check overrides of `Step`, history helpers, and claims.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CoveringEligibility {
    stuttering: Stuttering,
    histories: Vec<HistoryCovering>,
    preserved: Vec<String>,
    not_covered: Vec<String>,
}

impl CoveringEligibility {
    /// Checks whether `module` with shape `shape` is eligible for monotonic-network covering and
    /// classifies each definition named in `claims` (deduplicating repeated names while preserving
    /// first-seen order).
    ///
    /// Inspects module-level definitions only; `.cfg` overrides must be disallowed or checked
    /// separately.
    ///
    /// # Errors
    /// A [`SubsetError`] naming the offending variable, operator, or claim and its source
    /// location when eligibility fails or a claim is missing or parameterized.
    pub fn check(
        module: &TlaModule,
        shape: &ClusterShape<'_>,
        claims: &[&str],
    ) -> Result<Self, SubsetError> {
        check_initial_net(module, shape)?;
        check_step_independent(module, shape)?;
        let histories = check_histories(module, shape)?;
        let (preserved, not_covered) = classify_claims(module, shape, claims)?;
        let stuttering = if histories
            .iter()
            .all(|history| history.stuttering() == Stuttering::Always)
        {
            Stuttering::Always
        } else {
            Stuttering::Checked
        };
        Ok(Self {
            stuttering,
            histories,
            preserved,
            not_covered,
        })
    }

    /// `Always` when every history variable is syntactically stuttering-invariant, else `Checked`.
    #[must_use]
    pub fn stuttering(&self) -> Stuttering {
        self.stuttering
    }

    /// Per-history eligibility results, in declaration order.
    #[must_use]
    pub fn histories(&self) -> &[HistoryCovering] {
        &self.histories
    }

    /// Claims that never reference `net`.
    #[must_use]
    pub fn preserved(&self) -> &[String] {
        &self.preserved
    }

    /// Claims that reference `net` directly or through a called operator.
    #[must_use]
    pub fn not_covered(&self) -> &[String] {
        &self.not_covered
    }
}

/// Check 1: `Init` initializes `net` to `{}`.
fn check_initial_net(module: &TlaModule, shape: &ClusterShape<'_>) -> Result<(), SubsetError> {
    let net_name = module.spec().variables[shape.net().index()].name.as_str();
    let Some((_, init_net)) = shape.initial().iter().find(|(var, _)| *var == shape.net()) else {
        return Err(refuse(
            format!("the variable {net_name}, which Init does not assign"),
            Some(module.definition_location(shape.init())),
        ));
    };
    if matches!(&init_net.kind, ExprKind::SetEnum(items) if items.is_empty()) {
        Ok(())
    } else {
        let location = module.expr_location(shape.init(), init_net);
        Err(refuse(
            format!("initial {net_name} other than {{}}"),
            Some(location),
        ))
    }
}

/// Check 2: `Step` and all operators it calls never read `net`.
fn check_step_independent(module: &TlaModule, shape: &ClusterShape<'_>) -> Result<(), SubsetError> {
    let step = step_def(module, shape)?;
    if let Some((operator, location)) = find_net_read_in_def(module, shape.net(), step) {
        let net_name = module.spec().variables[shape.net().index()].name.as_str();
        return Err(refuse(
            format!("Step reads {net_name} in {operator}"),
            Some(location),
        ));
    }
    Ok(())
}

/// Resolves the `Step` definition called by the action's `LET` binding `r == Step(nodes[p], e)`.
fn step_def(module: &TlaModule, shape: &ClusterShape<'_>) -> Result<DefId, SubsetError> {
    if let DefBody::Expr(body) = &module.spec().def(shape.result()).body
        && let Some((def, _)) = global_call(body)
    {
        return Ok(def);
    }
    module
        .definition("Step")
        .ok_or_else(|| SubsetError::new(Refusal::MissingDefinition("Step".to_owned()), None))
}

/// Check 3: every history variable is independent of `net` and stuttering-safe.
fn check_histories(
    module: &TlaModule,
    shape: &ClusterShape<'_>,
) -> Result<Vec<HistoryCovering>, SubsetError> {
    let net_name = module.spec().variables[shape.net().index()].name.as_str();
    let mut results = Vec::with_capacity(shape.history().len());
    for &(var, expr) in shape.history() {
        let name = module.spec().variables[var.index()].name.as_str();
        if let Some((operator, location)) =
            find_net_read_in_expr(module, shape.net(), shape.action(), expr)
        {
            return Err(refuse(
                format!("history variable {name} reads {net_name} in {operator}"),
                Some(location),
            ));
        }
        let stuttering = classify_history(module, shape, var, name, expr)?;
        results.push(HistoryCovering::new(var, name.to_owned(), stuttering));
    }
    Ok(results)
}

/// Classifies one history variable update as `Always`, `Checked`, or refused.
fn classify_history(
    module: &TlaModule,
    shape: &ClusterShape<'_>,
    var: tla_tools_resolve::VarId,
    name: &str,
    expr: &Expr,
) -> Result<Stuttering, SubsetError> {
    if is_stuttering_unchanged(expr, var, shape.nodes(), shape.result()) {
        return Ok(Stuttering::Always);
    }
    if let Some(found) = find_event_or_out_read(module, shape.action(), shape.result(), expr) {
        return Err(refuse(
            format!(
                "history variable {name} reads {} in {}",
                found.what, found.operator
            ),
            Some(found.location),
        ));
    }
    Ok(Stuttering::Checked)
}

/// Check 4: partitions `claims` (deduplicated, preserving first-seen order) into `preserved`
/// (no `net` read) and `not_covered` (reads `net`).
fn classify_claims(
    module: &TlaModule,
    shape: &ClusterShape<'_>,
    claims: &[&str],
) -> Result<(Vec<String>, Vec<String>), SubsetError> {
    let mut seen = HashSet::new();
    let mut preserved = Vec::new();
    let mut not_covered = Vec::new();
    for name in claims {
        if !seen.insert(*name) {
            continue;
        }
        let def = module.definition(name).ok_or_else(|| {
            SubsetError::new(Refusal::MissingDefinition((*name).to_owned()), None)
        })?;
        if !module.spec().def(def).params.is_empty() {
            return Err(refuse(
                format!("the claim {name}, which takes parameters"),
                Some(module.definition_location(def)),
            ));
        }
        if find_net_read_in_def(module, shape.net(), def).is_some() {
            not_covered.push((*name).to_owned());
        } else {
            preserved.push((*name).to_owned());
        }
    }
    Ok((preserved, not_covered))
}

fn refuse(what: String, location: Option<Location>) -> SubsetError {
    SubsetError::new(Refusal::Covering(what), location)
}
