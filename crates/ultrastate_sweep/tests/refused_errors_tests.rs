// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The errors that an exploration must refuse, held to the crate's lines of
//! `conformance/refused/checks.txt` and `conformance/refused/covering.txt`.

use crate::traits::expansion_observer_tests as observer;
use crate::types::checker::checker_tests as checker;
use crate::types::covering_search::{
    covering_search_bounds_tests as cov_bounds, covering_search_parallel_tests as cov_parallel,
    covering_search_symmetry_tests as cov_sym, covering_search_tests as cov_search,
};
use crate::types::path::path_replay_tests as replay;
use crate::utils::{
    sweep_exhaustive_tests as bounds, sweep_tests as sweep, verify_certificate_tests as cert,
};
use crate::utils_tests::refused_errors::{
    assert_listed_and_refused, assert_listed_in_and_refused, Planted,
};

/// Each error a check must refuse, with the test that plants it.
const PLANTED: &[Planted] = &[
    (
        "the exploration",
        "a reachable state that violates a property required of every state",
        checker::discoveries_are_named_and_classified,
    ),
    (
        "the exploration",
        "a run that its bound on the states ends",
        bounds::the_state_bound_ends_a_run_naming_it,
    ),
    (
        "the exploration",
        "a run that shows its observer only some of the states",
        observer::a_run_that_shows_its_observer_only_some_of_the_states_fails,
    ),
    (
        "the exploration",
        "a panic in the model",
        checker::a_panic_in_the_model_fails_the_outcome,
    ),
    (
        "the exploration",
        "a panic on one of several threads",
        sweep::a_panic_on_a_thread_that_shares_the_frontier_ends_the_run,
    ),
    (
        "the exploration",
        "a violation whose recorded path starts at no initial state",
        checker::a_path_that_does_not_replay_fails_the_outcome,
    ),
    (
        "the exploration",
        "a violation whose recorded path leads to another state",
        replay::a_discovery_that_replays_to_another_state_fails_the_run,
    ),
];

#[test]
fn every_listed_error_is_planted_and_refused() {
    assert_listed_and_refused(PLANTED);
}

/// Each covering error a check must refuse, with the test that plants it.
const COVERING_PLANTED: &[Planted] = &[
    (
        "the covering search",
        "a broken covering condition (step reads messages, order ignores messages, control leaves out history, or preserved is wrong)",
        cov_search::each_broken_condition_is_seen_by_the_comparison,
    ),
    (
        "the covering search",
        "a property that is not always",
        cov_bounds::a_property_that_is_not_always_is_refused,
    ),
    (
        "the covering search",
        "a model with fairness",
        cov_bounds::fairness_is_refused,
    ),
    (
        "the covering search",
        "a preserved property name the model lacks",
        cov_bounds::a_preserved_name_the_model_lacks_is_refused,
    ),
    (
        "the covering search",
        "a state bound with states left",
        cov_bounds::the_state_bound_ends_a_search_only_with_states_left,
    ),
    (
        "the covering search",
        "a time bound that expires",
        cov_bounds::the_time_bound_ends_a_search,
    ),
    (
        "the covering search",
        "a parallel state bound with states left",
        cov_parallel::parallel_max_states_returns_bounded,
    ),
    (
        "the covering search",
        "a parallel time bound that expires",
        cov_parallel::parallel_timeout_returns_bounded,
    ),
    (
        "the covering search",
        "a panic on a worker thread",
        cov_parallel::worker_panic_returns_panicked_error,
    ),
    (
        "the covering search",
        "a panic in covers or actions on a worker thread",
        cov_parallel::worker_panic_in_covers_and_actions_returns_panicked,
    ),
    (
        "the covering search",
        "a non-still state in single- or multi-threaded search",
        cov_parallel::non_still_state_is_refused_single_and_parallel,
    ),
    (
        "the covering search",
        "symmetry with fairness or a non-always property",
        cov_sym::symmetry_refuses_fairness_and_non_always_properties,
    ),
    (
        "the covering certificate verifier",
        "a certificate missing an initial state",
        cert::missing_initial_state_is_refused,
    ),
    (
        "the covering certificate verifier",
        "a certificate missing a successor",
        cert::missing_successor_is_refused,
    ),
    (
        "the covering certificate verifier",
        "a kept state violating a preserved property",
        cert::violated_preserved_property_is_refused,
    ),
    (
        "the covering certificate verifier",
        "a kept state that is not still",
        cert::non_still_kept_state_is_refused,
    ),
    (
        "the covering certificate verifier",
        "a kept state that is not canonical or not mutually covering with its representative",
        cert::non_canonical_kept_state_is_refused_under_symmetry,
    ),
    (
        "the covering certificate verifier",
        "a kept state outside the boundary",
        cert::out_of_bounds_kept_state_is_refused_and_oob_transitions_ignored,
    ),
    (
        "the covering certificate verifier",
        "a model with fairness or a non-always covered property",
        cert::fair_or_non_always_model_is_refused,
    ),
    (
        "the covering certificate verifier",
        "a symmetric certificate missing an initial state or successor",
        cert::symmetry_missing_initial_and_successor_are_refused,
    ),
    (
        "the covering certificate verifier",
        "an unknown covered property name",
        cert::unknown_covered_property_is_refused,
    ),
    (
        "the covering certificate verifier",
        "a preserved property violated even when another claim fails",
        cert::report_verify_checks_covered_even_with_violations,
    ),
];

#[test]
fn every_listed_covering_error_is_planted_and_refused() {
    assert_listed_in_and_refused("covering.txt", COVERING_PLANTED);
}
