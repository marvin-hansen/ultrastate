// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::path::PathBuf;

use ultrastate_tla::{ClusterShape, CoveringEligibility, Refusal, SubsetError, TlaModule};

use crate::utils_tests::fixture;

fn derived(case: &str, from: &str, to: &str) -> TlaModule {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join("covering_eligibility_refused")
        .join(case);
    std::fs::create_dir_all(&dir).unwrap();
    let text = std::fs::read_to_string(fixture("covering/CoverCluster.tla")).unwrap();
    assert!(text.contains(from), "{case}: {from}");
    let path = dir.join("CoverCluster.tla");
    std::fs::write(&path, text.replace(from, to)).unwrap();
    TlaModule::read(&path).unwrap()
}

fn refused(case: &str, from: &str, to: &str, claims: &[&str]) -> SubsetError {
    let module = derived(case, from, to);
    let shape = ClusterShape::read(&module).unwrap();
    CoveringEligibility::check(&module, &shape, claims).unwrap_err()
}

fn assert_covering_refusal(error: &SubsetError, needle: &str, line: usize) {
    let Refusal::Covering(what) = error.refusal() else {
        panic!("expected Refusal::Covering, got: {error}");
    };
    assert!(what.contains(needle), "{needle:?} not in {what:?}");
    let location = error.location().unwrap();
    assert_eq!((location.module(), location.line()), ("CoverCluster", line));
}

#[test]
pub fn non_monotonic_net_update_is_refused_by_cluster_shape() {
    let module = derived(
        "non_monotonic_net",
        "      /\\ net' = net \\cup Range(r.out)",
        "      /\\ net' = (net \\cup Range(r.out)) \\ {e}",
    );
    let error = ClusterShape::read(&module).unwrap_err();
    let Refusal::ClusterShape(what) = error.refusal() else {
        panic!("expected Refusal::ClusterShape, got: {error}");
    };
    assert!(what.contains("net \\cup Range(r.out)"), "{what}");
    assert_eq!(error.location().unwrap().line(), 28);
}

#[test]
pub fn non_empty_initial_net_is_refused() {
    let error = refused(
        "non_empty_init_net",
        "        /\\ net = {}",
        "        /\\ net = {[tag |-> \"Push\", to |-> 0, v |-> 0]}",
        &["SafeClaim"],
    );
    assert_covering_refusal(&error, "initial net other than {}", 21);
}

#[test]
pub fn step_reading_net_directly_and_indirectly_is_refused() {
    let direct = refused(
        "step_direct_net",
        "  CASE e.tag = \"Bump\" -> Quiet(Helper([s EXCEPT !.v = 1]))",
        "  CASE e.tag = \"Bump\" -> IF net = {} THEN Quiet([s EXCEPT !.v = 1]) ELSE Quiet(s)",
        &["SafeClaim"],
    );
    assert_covering_refusal(&direct, "Step reads net in Step", 15);

    let indirect = refused(
        "step_indirect_net",
        "Helper(s) == s",
        "Helper(s) == IF net = {} THEN s ELSE s",
        &["SafeClaim"],
    );
    assert_covering_refusal(&indirect, "Step reads net in Helper", 13);
}

#[test]
pub fn history_reading_net_directly_and_indirectly_is_refused() {
    let orig = "      /\\ hist' = IF r.node.v = nodes[p].v THEN hist ELSE [hist EXCEPT ![p] = @ \\cup {r.node.v}]";
    let direct = refused(
        "hist_direct_net",
        orig,
        "      /\\ hist' = IF net = {} THEN hist ELSE hist",
        &["SafeClaim"],
    );
    assert_covering_refusal(&direct, "history variable hist reads net in Take", 29);

    let indirect = refused(
        "hist_indirect_net",
        orig,
        "      /\\ hist' = IF NetHelper = {} THEN hist ELSE hist",
        &["SafeClaim"],
    );
    assert_covering_refusal(
        &indirect,
        "history variable hist reads net in NetHelper",
        23,
    );
}

const HIST_LINE: &str = "      /\\ hist' = IF r.node.v = nodes[p].v THEN hist ELSE [hist EXCEPT ![p] = @ \\cup {r.node.v}]";

fn check_refused_hist_cases(cases: &[(&str, &str, &str)]) {
    for (case, replacement, needle) in cases {
        let error = refused(
            case,
            HIST_LINE,
            &format!("      /\\ hist' = {replacement}"),
            &["SafeClaim"],
        );
        assert_covering_refusal(&error, needle, 29);
    }
}

#[test]
pub fn history_reading_event_or_result_out_is_refused() {
    check_refused_hist_cases(&[
        (
            "hist_direct_e",
            "[hist EXCEPT ![p] = @ \\cup {IF e.tag = \"Bump\" THEN 1 ELSE 0}]",
            "history variable hist reads the action's event parameter in Take",
        ),
        (
            "hist_let_e",
            "LET ev == e IN [hist EXCEPT ![p] = @ \\cup {IF ev.tag = \"Bump\" THEN 1 ELSE 0}]",
            "history variable hist reads the action's event parameter in ev",
        ),
        (
            "hist_helper_e",
            "Helper([hist EXCEPT ![p] = @ \\cup {IF e.tag = \"Bump\" THEN 1 ELSE 0}])",
            "history variable hist reads the action's event parameter in Take",
        ),
        (
            "hist_direct_out",
            "[hist EXCEPT ![p] = @ \\cup {IF r.out = <<>> THEN 0 ELSE 1}]",
            "history variable hist reads r.out in Take",
        ),
        (
            "hist_let_out",
            "LET o == r.out IN [hist EXCEPT ![p] = @ \\cup {IF o = <<>> THEN 0 ELSE 1}]",
            "history variable hist reads r.out in o",
        ),
        (
            "hist_whole_result",
            "LET x == r IN [hist EXCEPT ![p] = @ \\cup {IF x.out = <<>> THEN 0 ELSE 1}]",
            "history variable hist reads the step result r in x",
        ),
        (
            "hist_unknown_result_field",
            "LET x == r.foo IN [hist EXCEPT ![p] = @ \\cup {IF x = 0 THEN 0 ELSE 1}]",
            "history variable hist reads the step result r in x",
        ),
    ]);
}

#[test]
pub fn history_with_deceptive_guard_or_nested_let_is_refused() {
    check_refused_hist_cases(&[
        (
            "hist_deceptive_conjunct_e",
            "IF r.node.v = nodes[p].v /\\ e.tag = \"Bump\" THEN hist ELSE [hist EXCEPT ![p] = @ \\cup {r.node.v}]",
            "history variable hist reads the action's event parameter in Take",
        ),
        (
            "hist_deceptive_disjunct_e",
            "IF r.node.v # nodes[p].v \\/ e.tag = \"Bump\" THEN [hist EXCEPT ![p] = @ \\cup {r.node.v}] ELSE hist",
            "history variable hist reads the action's event parameter in Take",
        ),
        (
            "hist_swapped_eq_with_e",
            "IF r.node.v = nodes[p].v THEN [hist EXCEPT ![p] = @ \\cup {IF e.tag = \"Bump\" THEN 1 ELSE 0}] ELSE hist",
            "history variable hist reads the action's event parameter in Take",
        ),
        (
            "hist_swapped_neq_with_e",
            "IF r.node.v # nodes[p].v THEN hist ELSE [hist EXCEPT ![p] = @ \\cup {IF e.tag = \"Bump\" THEN 1 ELSE 0}]",
            "history variable hist reads the action's event parameter in Take",
        ),
        (
            "hist_nested_let_e",
            "LET a == 0 IN LET b == IF e.tag = \"Bump\" THEN a ELSE 1 IN [hist EXCEPT ![p] = @ \\cup {b}]",
            "history variable hist reads the action's event parameter in b",
        ),
        (
            "hist_param_let_e",
            "LET H(x) == IF e.tag = \"Bump\" THEN x ELSE 0 IN [hist EXCEPT ![p] = @ \\cup {H(0)}]",
            "history variable hist reads the action's event parameter in H",
        ),
        (
            "hist_param_let_out",
            "LET H(x) == IF r.out = <<>> THEN x ELSE 1 IN [hist EXCEPT ![p] = @ \\cup {H(0)}]",
            "history variable hist reads r.out in H",
        ),
    ]);
}

#[test]
pub fn missing_or_parameterized_claim_is_refused() {
    let module = TlaModule::read(&fixture("covering/CoverCluster.tla")).unwrap();
    let shape = ClusterShape::read(&module).unwrap();

    let missing = CoveringEligibility::check(&module, &shape, &["NoSuchClaim"]).unwrap_err();
    assert_eq!(
        missing.refusal(),
        &Refusal::MissingDefinition("NoSuchClaim".to_owned())
    );
    assert_eq!(missing.location(), None);

    let param = CoveringEligibility::check(&module, &shape, &["ParamClaim"]).unwrap_err();
    assert_covering_refusal(&param, "the claim ParamClaim, which takes parameters", 36);
}
