// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::path::PathBuf;

use ultrastate_tla::{ClusterShape, CoveringEligibility, Stuttering, TlaModule};

use crate::utils_tests::fixture;

/// Reads `module_path` relative to `examples/` under the workspace root.
fn example_module(rel: &str) -> TlaModule {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../examples")
        .join(rel);
    TlaModule::read(&path).unwrap()
}

/// Derives a copy of `CoverCluster.tla` with `from` replaced by `to`.
fn derived(case: &str, from: &str, to: &str) -> TlaModule {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join("covering_eligibility")
        .join(case);
    std::fs::create_dir_all(&dir).unwrap();
    let text = std::fs::read_to_string(fixture("covering/CoverCluster.tla")).unwrap();
    assert!(text.contains(from), "{case}: {from}");
    let path = dir.join("CoverCluster.tla");
    std::fs::write(&path, text.replace(from, to)).unwrap();
    TlaModule::read(&path).unwrap()
}

fn check_example(
    rel: &str,
    claims: &[&str],
    expected_stuttering: Stuttering,
    expected_histories: &[(&str, Stuttering)],
) {
    let module = example_module(rel);
    let shape = ClusterShape::read(&module).unwrap();
    let report = CoveringEligibility::check(&module, &shape, claims).unwrap();
    assert_eq!(report.stuttering(), expected_stuttering);
    let histories: Vec<_> = report
        .histories()
        .iter()
        .map(|history| (history.name(), history.stuttering()))
        .collect();
    assert_eq!(histories, expected_histories);
    assert_eq!(report.preserved(), claims);
    assert!(report.not_covered().is_empty());
}

#[test]
fn election_is_eligible_with_always_stuttering() {
    check_example(
        "book/election/spec/ElectionCluster.tla",
        &["OneLeader"],
        Stuttering::Always,
        &[],
    );
}

#[test]
fn paxos_single_is_eligible_with_always_stuttering() {
    check_example(
        "paxos/paxos_single/spec/SynodCluster.tla",
        &["Consistent", "OutcomeChosen"],
        Stuttering::Always,
        &[("votes", Stuttering::Always)],
    );
}

#[test]
fn paxos_multi_is_eligible_with_always_stuttering() {
    check_example(
        "paxos/paxos_multi/spec/ParliamentCluster.tla",
        &["Consistent", "OutcomeChosen", "Ordering"],
        Stuttering::Always,
        &[("votes", Stuttering::Always)],
    );
}

#[test]
fn vsr_is_eligible_with_checked_stuttering() {
    check_example(
        "vsr/spec/VsrCluster.tla",
        &[
            "CommitInLog",
            "CommittedAgree",
            "CommittedKept",
            "CommittedSurvives",
        ],
        Stuttering::Checked,
        &[("committed", Stuttering::Checked)],
    );
}

#[test]
fn claims_reading_net_directly_or_indirectly_are_not_covered() {
    let module = TlaModule::read(&fixture("covering/CoverCluster.tla")).unwrap();
    let shape = ClusterShape::read(&module).unwrap();
    let report = CoveringEligibility::check(
        &module,
        &shape,
        &["SafeClaim", "DirectNetClaim", "IndirectNetClaim"],
    )
    .unwrap();
    assert_eq!(report.stuttering(), Stuttering::Always);
    assert_eq!(report.histories().len(), 1);
    let history = &report.histories()[0];
    assert_eq!(history.name(), "hist");
    assert_eq!(history.var(), shape.history()[0].0);
    assert_eq!(history.stuttering(), Stuttering::Always);
    assert_eq!(report.preserved(), ["SafeClaim"]);
    assert_eq!(report.not_covered(), ["DirectNetClaim", "IndirectNetClaim"]);
}

const HIST_LINE: &str = "      /\\ hist' = IF r.node.v = nodes[p].v THEN hist ELSE [hist EXCEPT ![p] = @ \\cup {r.node.v}]";

fn check_hist_cases(cases: &[(&str, &str, Stuttering)]) {
    for (case, replacement, expected) in cases {
        let module = derived(case, HIST_LINE, &format!("      /\\ hist' = {replacement}"));
        let shape = ClusterShape::read(&module).unwrap();
        let report = CoveringEligibility::check(&module, &shape, &["SafeClaim"]).unwrap();
        assert_eq!(report.stuttering(), *expected, "{case}");
        assert_eq!(report.histories()[0].stuttering(), *expected, "{case}");
    }
}

#[test]
fn always_stuttering_updates_are_classified_always() {
    check_hist_cases(&[
        ("identity", "hist", Stuttering::Always),
        (
            "whole_node_eq",
            "IF r.node = nodes[p] THEN hist ELSE [hist EXCEPT ![p] = @ \\cup {r.node.v}]",
            Stuttering::Always,
        ),
        (
            "swapped_eq",
            "IF nodes[p].v = r.node.v THEN hist ELSE [hist EXCEPT ![p] = @ \\cup {r.node.v}]",
            Stuttering::Always,
        ),
        (
            "whole_node_neq",
            "IF r.node # nodes[p] THEN [hist EXCEPT ![p] = @ \\cup {r.node.v}] ELSE hist",
            Stuttering::Always,
        ),
        (
            "negated_neq",
            "IF ~(r.node.v # nodes[p].v) THEN hist ELSE [hist EXCEPT ![p] = @ \\cup {r.node.v}]",
            Stuttering::Always,
        ),
        (
            "nested_if",
            "IF r.node.v = nodes[p].v THEN (IF nodes[p].me = 0 THEN hist ELSE hist) ELSE [hist EXCEPT ![p] = @ \\cup {r.node.v}]",
            Stuttering::Always,
        ),
        (
            "disjunction_with_eq",
            "IF r.node.v = nodes[p].v \\/ nodes[p].me = 0 THEN hist ELSE [hist EXCEPT ![p] = @ \\cup {r.node.v}]",
            Stuttering::Always,
        ),
        (
            "conjunction_with_neq",
            "IF r.node.v # nodes[p].v /\\ nodes[p].me = 0 THEN [hist EXCEPT ![p] = @ \\cup {r.node.v}] ELSE hist",
            Stuttering::Always,
        ),
        (
            "event_only_in_non_stuttering_branch",
            "IF r.node.v = nodes[p].v THEN hist ELSE [hist EXCEPT ![p] = @ \\cup {IF e.tag = \"Bump\" THEN 1 ELSE 0}]",
            Stuttering::Always,
        ),
    ]);
}

#[test]
fn non_syntactic_state_only_updates_are_classified_checked() {
    check_hist_cases(&[
        (
            "swapped_then_else_eq",
            "IF r.node.v = nodes[p].v THEN [hist EXCEPT ![p] = @ \\cup {r.node.v}] ELSE hist",
            Stuttering::Checked,
        ),
        (
            "swapped_then_else_neq",
            "IF r.node.v # nodes[p].v THEN hist ELSE [hist EXCEPT ![p] = @ \\cup {r.node.v}]",
            Stuttering::Checked,
        ),
        (
            "deceptive_conjunct_pure",
            "IF r.node.v = nodes[p].v /\\ nodes[p].v = 1 THEN hist ELSE [hist EXCEPT ![p] = @ \\cup {r.node.v}]",
            Stuttering::Checked,
        ),
        (
            "deceptive_disjunct_pure",
            "IF r.node.v # nodes[p].v \\/ nodes[p].v = 1 THEN [hist EXCEPT ![p] = @ \\cup {r.node.v}] ELSE hist",
            Stuttering::Checked,
        ),
        (
            "let_r_node_only",
            "LET n == r.node IN [hist EXCEPT ![p] = @ \\cup {n.v}]",
            Stuttering::Checked,
        ),
        (
            "state_only_without_guard",
            "[hist EXCEPT ![p] = @ \\cup {r.node.v}]",
            Stuttering::Checked,
        ),
    ]);
}

#[test]
fn recursive_helper_terminates_cleanly() {
    let from = "NetHelper == net";
    let to = "RECURSIVE Loop(_)\n\
              Loop(n) == IF n = 0 THEN TRUE ELSE Loop(n - 1)\n\
              NetHelper == IF Loop(0) THEN net ELSE net";
    let module = derived("recursive_helper", from, to);
    let shape = ClusterShape::read(&module).unwrap();
    let report =
        CoveringEligibility::check(&module, &shape, &["SafeClaim", "IndirectNetClaim"]).unwrap();
    assert_eq!(report.preserved(), ["SafeClaim"]);
    assert_eq!(report.not_covered(), ["IndirectNetClaim"]);
}

#[test]
fn recursive_helper_in_step_and_history_terminates_cleanly() {
    let from = "Helper(s) == s";
    let to = "RECURSIVE Loop(_)\n\
              Loop(n) == IF n = 0 THEN TRUE ELSE Loop(n - 1)\n\
              Helper(s) == IF Loop(0) THEN s ELSE s";
    let module = derived("recursive_step_history", from, to);
    let shape = ClusterShape::read(&module).unwrap();
    let report = CoveringEligibility::check(&module, &shape, &["SafeClaim"]).unwrap();
    assert_eq!(report.stuttering(), Stuttering::Always);
    assert_eq!(report.preserved(), ["SafeClaim"]);
}

#[test]
fn recursive_let_in_checked_history_terminates_cleanly() {
    let from = "      /\\ hist' = IF r.node.v = nodes[p].v THEN hist ELSE [hist EXCEPT ![p] = @ \\cup {r.node.v}]";
    let to = "      /\\ hist' = LET RECURSIVE L(_) L(n) == IF n = 0 THEN r.node.v ELSE L(n - 1) IN [hist EXCEPT ![p] = @ \\cup {L(0)}]";
    let module = derived("recursive_let_history", from, to);
    let shape = ClusterShape::read(&module).unwrap();
    let report = CoveringEligibility::check(&module, &shape, &["SafeClaim"]).unwrap();
    assert_eq!(report.stuttering(), Stuttering::Checked);
}

#[test]
fn claim_reading_net_through_instance_is_not_covered() {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join("covering_eligibility")
        .join("instance_net_claim");
    std::fs::create_dir_all(&dir).unwrap();
    let inner = "\
\\* SPDX-License-Identifier: Apache-2.0
---- MODULE NetObs ----
VARIABLE x
Empty == x = {}
====
";
    std::fs::write(dir.join("NetObs.tla"), inner).unwrap();
    let text = std::fs::read_to_string(fixture("covering/CoverCluster.tla")).unwrap();
    let updated = text.replace(
        "DirectNetClaim == net = {}",
        "O == INSTANCE NetObs WITH x <- net\nDirectNetClaim == O!Empty",
    );
    let path = dir.join("CoverCluster.tla");
    std::fs::write(&path, updated).unwrap();
    let module = TlaModule::read(&path).unwrap();
    let shape = ClusterShape::read(&module).unwrap();
    let report =
        CoveringEligibility::check(&module, &shape, &["SafeClaim", "DirectNetClaim"]).unwrap();
    assert_eq!(report.preserved(), ["SafeClaim"]);
    assert_eq!(report.not_covered(), ["DirectNetClaim"]);
}
