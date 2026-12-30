// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Static covering-eligibility check and optional `Stuttering::Checked` predicate generation.

use std::collections::HashMap;

use ultrastate_tla::{ClusterShape, CoveringEligibility, Stuttering, TlaModel};

use super::generator_cluster::{Field, checked, field, local};
use super::generator_cluster_code::ClusterCode;
use crate::types::expr_scope::ExprScope;
use crate::utils::code::uses;
use crate::utils::names::snake;
use crate::utils::wrap::method_doc;
use crate::{GenError, GeneratedCovering, IntRange, Printer, RustType, TypeKind};

/// Methods already defined on every generated cluster state struct.
const CLUSTER_METHODS: [&str; 4] = ["init", "next", "actions", "addressee"];

/// Result of attempting to print all `Stuttering::Checked` history updates.
enum CheckedHistories {
    Printed {
        r_node: String,
        updates: Vec<(String, String)>,
    },
    Refused(String),
}

/// Checks covering eligibility and configuration overrides for the cluster, emitting an
/// `impl` block for `Stuttering::Checked` history checks when eligible.
///
/// Eligibility and printing refusals are returned in `Err(reason)` inside the first tuple item
/// so generation still succeeds for `plain`, `steps`, `edges`, `alpha`, and `receipt` modes.
pub(super) fn analyze_covering(
    printer: &mut Printer<'_>,
    model: &TlaModel,
    shape: &ClusterShape<'_>,
    fields: &[Field],
    code: &ClusterCode,
    vars: &HashMap<usize, (String, RustType)>,
    claims: &[String],
) -> Result<(Result<GeneratedCovering, String>, Option<String>), GenError> {
    let claim_refs: Vec<&str> = claims.iter().map(String::as_str).collect();
    let elig = match CoveringEligibility::check(model.module(), shape, &claim_refs) {
        Ok(elig) => elig,
        Err(error) => return Ok((Err(error.to_string()), None)),
    };
    if let Some(reason) = override_refusal(printer, model, claims) {
        return Ok((Err(reason), None));
    }
    let net_field = code.field_name(shape.net().index());
    if elig.stuttering() == Stuttering::Always {
        let covering = GeneratedCovering::new(
            net_field,
            elig.preserved().to_vec(),
            elig.not_covered().to_vec(),
            None,
        );
        return Ok((Ok(covering), None));
    }
    let method = still_method_name(fields, claims);
    match print_checked_histories(printer, shape, fields, code, vars, &elig)? {
        CheckedHistories::Printed { r_node, updates } => {
            let impl_block = still_impl(printer, shape, code, &method, &r_node, &updates);
            let covering = GeneratedCovering::new(
                net_field,
                elig.preserved().to_vec(),
                elig.not_covered().to_vec(),
                Some(method),
            );
            Ok((Ok(covering), Some(impl_block)))
        }
        CheckedHistories::Refused(reason) => Ok((Err(reason), None)),
    }
}

/// Refuses configurations that replace a non-type or scoped definition reachable from the core or
/// any translated claim.
fn override_refusal(printer: &Printer<'_>, model: &TlaModel, claims: &[String]) -> Option<String> {
    let module = model.module();
    let spec = module.spec();
    for replaced in model.replacements(claims) {
        if !replaced.in_core() {
            continue;
        }
        let name = replaced.name();
        let is_root = !replaced.line().contains('[');
        let parameterless = module
            .definition(name)
            .is_some_and(|def| spec.def(def).params.is_empty());
        let allowed_type = name == "NodeOut"
            || (!matches!(name, "Node" | "Message" | "Event" | "LocalEvent")
                && printer
                    .table()
                    .defs()
                    .iter()
                    .any(|def| def.name() == name && matches!(def.kind(), TypeKind::Enum(_))));
        if !(is_root && parameterless && allowed_type) {
            return Some(format!("configuration overrides {}", replaced.line()));
        }
    }
    None
}

/// Picks a stuttering-check method name that collides with no field, built-in method, or claim.
fn still_method_name(fields: &[Field], claims: &[String]) -> String {
    let mut name = "is_still".to_owned();
    let clashes = |candidate: &str| {
        CLUSTER_METHODS.contains(&candidate)
            || fields.iter().any(|(field, _, _)| field == candidate)
            || claims.iter().any(|claim| snake(claim) == candidate)
    };
    while clashes(&name) {
        name.push_str("_value");
    }
    name
}

/// Prints each `Stuttering::Checked` history update with `r.node` bound to a fresh local,
/// rolling back all `printer` mutations if any checked history cannot be printed.
fn print_checked_histories(
    printer: &mut Printer<'_>,
    shape: &ClusterShape<'_>,
    fields: &[Field],
    code: &ClusterCode,
    vars: &HashMap<usize, (String, RustType)>,
    elig: &CoveringEligibility,
) -> Result<CheckedHistories, GenError> {
    let saved = printer.checkpoint();
    let mut taken = code.locals();
    taken.push(code.node.clone());
    taken.push(code.result.clone());
    let r_node = local(printer, "r_node", &taken);
    taken.push(r_node.clone());
    let id = RustType::Int(IntRange::new(0, i64::try_from(code.count).unwrap_or(1) - 1));
    let mut updates = Vec::new();
    printer.table_mut().set_proved(true);
    let outcome = (|| -> Result<Option<String>, GenError> {
        for (var, expr) in shape.history() {
            let is_checked = elig
                .histories()
                .iter()
                .any(|h| h.var() == *var && h.stuttering() == Stuttering::Checked);
            if !is_checked {
                continue;
            }
            let (name, ty, _) = field(fields, var.index())?;
            let scope = ExprScope {
                params: vec![(code.node.clone(), id.clone())],
                lets: vec![(
                    shape.result(),
                    code.result.clone(),
                    RustType::record("NodeOut"),
                )],
                let_fields: vec![((code.result.clone(), "node".to_owned()), r_node.clone())],
                vars: vars.clone(),
                locals: taken.clone(),
            };
            match printer
                .print_scoped(shape.action(), expr, &scope, Some(ty))
                .and_then(|(value, got)| checked(&value, &got, ty))
            {
                Ok(value) => updates.push((name.clone(), ty.store(&value))),
                Err(GenError::Unsupported { .. } | GenError::Subset(_)) => {
                    return Ok(Some(format!(
                        "cannot print stuttering check for history variable {name}"
                    )));
                }
                Err(error) => return Err(error),
            }
        }
        Ok(None)
    })();
    printer.table_mut().set_proved(false);
    match outcome {
        Ok(None) => Ok(CheckedHistories::Printed { r_node, updates }),
        Ok(Some(reason)) => {
            printer.rollback(saved);
            Ok(CheckedHistories::Refused(reason))
        }
        Err(error) => {
            printer.rollback(saved);
            Err(error)
        }
    }
}

/// Builds the `impl <Cluster> { pub fn <method>(&self) -> bool { ... } }` block.
fn still_impl(
    printer: &Printer<'_>,
    shape: &ClusterShape<'_>,
    code: &ClusterCode,
    method: &str,
    r_node: &str,
    updates: &[(String, String)],
) -> String {
    let mut taken = code.locals();
    taken.push(code.node.clone());
    taken.push(code.result.clone());
    taken.push(r_node.to_owned());
    let mut checks = String::new();
    for (field_name, value) in updates {
        let tmp = local(printer, &format!("next_{field_name}"), &taken);
        taken.push(tmp.clone());
        checks.push_str(&format!(
            "let {tmp} = {value};\nif {tmp} != self.{field_name} {{\n    return false;\n}}\n"
        ));
    }
    let body = wrap_checks(shape, code, r_node, &checks);
    let doc = method_doc(
        "Whether every single-node step that leaves its node unchanged also leaves each checked \
         history variable unchanged.",
    );
    format!(
        "impl {name} {{\n{doc}    #[must_use]\n    pub fn {method}(&self) -> bool {{\n{body}    }}\n}}\n",
        name = code.name,
    )
}

/// Wraps `checks` in a loop over node identities only when `checks` references `r_node` or `p`.
fn wrap_checks(shape: &ClusterShape<'_>, code: &ClusterCode, r_node: &str, checks: &str) -> String {
    let uses_r_node = uses(checks, r_node);
    let uses_p = uses(checks, &code.node);
    if !uses_r_node && !uses_p {
        let indented = indent(checks, "        ");
        return format!("{indented}        true\n");
    }
    let nodes = code.field_name(shape.nodes().index());
    let bind = if uses_r_node {
        format!(
            "            let {r_node} = at(&self.{nodes}, {});\n",
            code.node
        )
    } else {
        String::new()
    };
    let indented = indent(checks, "            ");
    format!(
        "        for {} in {} {{\n{bind}{indented}        }}\n        true\n",
        code.node, code.ids,
    )
}

/// Indents every non-empty line of `text` by `prefix`.
fn indent(text: &str, prefix: &str) -> String {
    text.lines()
        .map(|line| format!("{prefix}{line}\n"))
        .collect()
}

#[cfg(test)]
#[path = "../../../tests/types/generator/generator_cluster_covering_tests.rs"]
mod generator_cluster_covering_tests;
