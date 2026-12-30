// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Independent verifier for covering certificates.

use crate::utils::plan::Representation;
use crate::{Covering, Expectation, SweepError};
use ahash::RandomState;
use std::collections::HashMap;
use std::fmt;

/// Independently verifies that `kept` forms a valid covering certificate for `model`.
///
/// The verifier ignores the search's frontier, rank ordering, pruning, and threading:
///
/// 1. Checks that `model` declares no fairness and that every name in `covered` matches at least
///    one [`Expectation::Always`] property of `model` (and no non-`Always` property).
/// 2. Indexes `kept` by [`Covering::control`] using whole-control equality, checking that every
///    kept state lies within [`Model::within_boundary`](crate::Model::within_boundary), is
///    canonical when `symmetry` is `Some(rep)`, and satisfies [`Covering::is_still`].
/// 3. Checks that every in-bounds initial state (canonicalized if `symmetry` is `Some`) is
///    covered by some kept state of equal control.
/// 4. Checks that every in-bounds successor of every kept state (canonicalized if `symmetry` is
///    `Some`) is covered by some kept state of equal control.
/// 5. When `check_covered` is `true`, checks that every property named in `covered` holds on
///    every kept state.
///
/// # Errors
///
/// Returns [`SweepError::InvalidCertificate`] naming the failed check and offending state.
pub fn verify_covering_certificate<M>(
    model: &M,
    kept: &[M::State],
    covered: &[&'static str],
    check_covered: bool,
    symmetry: Option<Representation<M::State>>,
) -> Result<(), SweepError>
where
    M: Covering,
    M::State: fmt::Debug,
{
    if !model.fairness().is_empty() {
        return Err(invalid(
            "model declares fairness, which a covering certificate does not cover".to_owned(),
        ));
    }
    let properties = model.properties();
    let checked_props = validate_covered_names(&properties, covered)?;
    let index = index_and_check_kept(model, kept, symmetry)?;
    check_initial_coverage(model, &index, symmetry)?;
    check_successor_coverage(model, kept, &index, symmetry)?;
    if check_covered {
        check_covered_holds(model, kept, &checked_props)?;
    }
    Ok(())
}

type ControlIndex<'s, C, S> = HashMap<C, Vec<&'s S>, RandomState>;

/// Builds a whole-control index of `kept`, checking boundary, canonicality, and stillness.
fn index_and_check_kept<'s, M>(
    model: &M,
    kept: &'s [M::State],
    symmetry: Option<Representation<M::State>>,
) -> Result<ControlIndex<'s, M::Control, M::State>, SweepError>
where
    M: Covering,
    M::State: fmt::Debug,
{
    let mut index: ControlIndex<'s, M::Control, M::State> =
        HashMap::with_hasher(RandomState::with_seeds(1, 2, 3, 4));
    for state in kept {
        if !model.within_boundary(state) {
            return Err(invalid(format!(
                "kept state {state:?} lies outside the boundary"
            )));
        }
        let control = model.control(state);
        if let Some(rep) = symmetry {
            let canonical = rep(state);
            let same_control = model.control(&canonical) == control;
            let mutual =
                same_control && model.covers(&canonical, state) && model.covers(state, &canonical);
            if !mutual {
                return Err(invalid(format!(
                    "kept state {state:?} is not canonical (representative {canonical:?})"
                )));
            }
        }
        if !model.is_still(state) {
            return Err(invalid(format!("kept state {state:?} is not still")));
        }
        index.entry(control).or_default().push(state);
    }
    Ok(index)
}

/// Checks that every in-bounds initial state is covered by some kept state of equal control.
fn check_initial_coverage<M>(
    model: &M,
    index: &HashMap<M::Control, Vec<&M::State>, RandomState>,
    symmetry: Option<Representation<M::State>>,
) -> Result<(), SweepError>
where
    M: Covering,
    M::State: fmt::Debug,
{
    for mut init in model.init_states() {
        if !model.within_boundary(&init) {
            continue;
        }
        if let Some(rep) = symmetry {
            init = rep(&init);
        }
        if !is_covered(model, index, &init) {
            return Err(invalid(format!("uncovered initial state {init:?}")));
        }
    }
    Ok(())
}

/// Checks that every in-bounds successor of every kept state is covered.
fn check_successor_coverage<M>(
    model: &M,
    kept: &[M::State],
    index: &HashMap<M::Control, Vec<&M::State>, RandomState>,
    symmetry: Option<Representation<M::State>>,
) -> Result<(), SweepError>
where
    M: Covering,
    M::State: fmt::Debug,
{
    let mut actions = Vec::new();
    for state in kept {
        actions.clear();
        model.actions(state, &mut actions);
        for action in actions.drain(..) {
            let Some(mut next) = model.next_state(state, action) else {
                continue;
            };
            if !model.within_boundary(&next) {
                continue;
            }
            if let Some(rep) = symmetry {
                next = rep(&next);
            }
            if !is_covered(model, index, &next) {
                return Err(invalid(format!(
                    "uncovered successor {next:?} from kept state {state:?}"
                )));
            }
        }
    }
    Ok(())
}

/// Validates that every name in `covered` matches at least one `always` property and no
/// non-`always` property.
fn validate_covered_names<'p, M: Covering>(
    properties: &'p [crate::Property<M>],
    covered: &[&'static str],
) -> Result<Vec<&'p crate::Property<M>>, SweepError> {
    let mut matched_props = Vec::new();
    for &name in covered {
        let mut matched = false;
        for property in properties.iter().filter(|p| p.name() == name) {
            matched = true;
            if property.expectation() != Expectation::Always {
                return Err(invalid(format!(
                    "covered property \"{name}\" is not an `always` property"
                )));
            }
            matched_props.push(property);
        }
        if !matched {
            return Err(invalid(format!("unknown covered property \"{name}\"")));
        }
    }
    Ok(matched_props)
}

/// Checks that every validated covered property holds on every kept state.
fn check_covered_holds<M>(
    model: &M,
    kept: &[M::State],
    properties: &[&crate::Property<M>],
) -> Result<(), SweepError>
where
    M: Covering,
    M::State: fmt::Debug,
{
    for property in properties {
        for state in kept {
            if !property.holds(model, state) {
                return Err(invalid(format!(
                    "covered property \"{}\" violated at kept state {state:?}",
                    property.name()
                )));
            }
        }
    }
    Ok(())
}

/// Whether some kept state in `index` of equal control covers `state`.
fn is_covered<M: Covering>(
    model: &M,
    index: &HashMap<M::Control, Vec<&M::State>, RandomState>,
    state: &M::State,
) -> bool {
    let control = model.control(state);
    index
        .get(&control)
        .is_some_and(|bucket| bucket.iter().any(|kept| model.covers(kept, state)))
}

fn invalid(reason: String) -> SweepError {
    SweepError::InvalidCertificate { reason }
}
