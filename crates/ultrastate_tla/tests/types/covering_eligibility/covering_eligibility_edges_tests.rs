// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::fmt::Write as _;
use std::path::PathBuf;

use ultrastate_tla::{ClusterShape, CoveringEligibility, Refusal, Stuttering, TlaModule};

use crate::utils_tests::fixture;

const HIST_LINE: &str = "      /\\ hist' = IF r.node.v = nodes[p].v THEN hist ELSE [hist EXCEPT ![p] = @ \\cup {r.node.v}]";

fn temp_dir(case: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join("covering_eligibility_edges")
        .join(case);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn derived(case: &str, from: &str, to: &str) -> TlaModule {
    let dir = temp_dir(case);
    let text = std::fs::read_to_string(fixture("covering/CoverCluster.tla")).unwrap();
    assert!(text.contains(from), "{case}: {from}");
    let path = dir.join("CoverCluster.tla");
    std::fs::write(&path, text.replace(from, to)).unwrap();
    TlaModule::read(&path).unwrap()
}

fn derived_with_extra(
    case: &str,
    extra_name: &str,
    extra_src: &str,
    from: &str,
    to: &str,
) -> TlaModule {
    let dir = temp_dir(case);
    std::fs::write(dir.join(extra_name), extra_src).unwrap();
    let text = std::fs::read_to_string(fixture("covering/CoverCluster.tla")).unwrap();
    assert!(text.contains(from), "{case}: {from}");
    let path = dir.join("CoverCluster.tla");
    std::fs::write(&path, text.replace(from, to)).unwrap();
    TlaModule::read(&path).unwrap()
}

fn diamond_let(depth: usize, leaf: &str) -> String {
    let mut out = format!("LET L0 == {leaf}");
    for i in 1..=depth {
        let _written = write!(out, " L{i} == L{} + L{}", i - 1, i - 1);
    }
    let _written = write!(
        out,
        " IN [hist EXCEPT ![p] = @ \\cup {{IF L{depth} = 0 THEN 0 ELSE 1}}]"
    );
    out
}

#[test]
fn claims_are_deduplicated_preserving_first_seen_order() {
    let module = TlaModule::read(&fixture("covering/CoverCluster.tla")).unwrap();
    let shape = ClusterShape::read(&module).unwrap();
    let report = CoveringEligibility::check(
        &module,
        &shape,
        &[
            "SafeClaim",
            "DirectNetClaim",
            "SafeClaim",
            "IndirectNetClaim",
            "DirectNetClaim",
        ],
    )
    .unwrap();
    assert_eq!(report.preserved(), ["SafeClaim"]);
    assert_eq!(report.not_covered(), ["DirectNetClaim", "IndirectNetClaim"]);
}

#[test]
fn diamond_dag_let_terminates_quickly_and_still_detects_leaf_event() {
    let safe_dag = derived(
        "diamond_dag_safe",
        HIST_LINE,
        &format!("      /\\ hist' = {}", diamond_let(28, "r.node.v")),
    );
    let shape = ClusterShape::read(&safe_dag).unwrap();
    let report = CoveringEligibility::check(&safe_dag, &shape, &["SafeClaim"]).unwrap();
    assert_eq!(report.stuttering(), Stuttering::Checked);

    let event_dag = derived(
        "diamond_dag_event",
        HIST_LINE,
        &format!(
            "      /\\ hist' = {}",
            diamond_let(28, "IF e.tag = \"Bump\" THEN 1 ELSE 0")
        ),
    );
    let event_shape = ClusterShape::read(&event_dag).unwrap();
    let error = CoveringEligibility::check(&event_dag, &event_shape, &["SafeClaim"]).unwrap_err();
    let Refusal::Covering(what) = error.refusal() else {
        panic!("expected Refusal::Covering, got: {error}");
    };
    assert!(
        what.contains("the action's event parameter in L0"),
        "{what}"
    );
}

#[test]
fn net_walk_handles_function_bounds_body_op_arg_and_param_instance() {
    let cases = [
        (
            "net_fn_bound",
            "F[x \\in IF net = {} THEN 0..1 ELSE 0..1] == x\nNetHelper == F[0]",
            "in F",
        ),
        (
            "net_fn_body",
            "F[x \\in 0..1] == IF net = {} THEN x ELSE x\nNetHelper == F[0]",
            "in F",
        ),
        (
            "net_op_arg",
            "Apply(Op(_), x) == Op(x)\nUsesNet(x) == IF net = {} THEN x ELSE x\nNetHelper == Apply(UsesNet, 0)",
            "in UsesNet",
        ),
    ];
    for (case, net_helper, operator) in cases {
        let dir = temp_dir(case);
        let path = dir.join("CoverCluster.tla");
        let text = std::fs::read_to_string(fixture("covering/CoverCluster.tla"))
            .unwrap()
            .replace("NetHelper == net", net_helper)
            .replace(
                HIST_LINE,
                "      /\\ hist' = IF NetHelper = 0 THEN hist ELSE hist",
            );
        std::fs::write(&path, text).unwrap();
        let module = TlaModule::read(&path).unwrap();
        let shape = ClusterShape::read(&module).unwrap();
        let err = CoveringEligibility::check(&module, &shape, &["SafeClaim"]).unwrap_err();
        assert!(
            matches!(err.refusal(), Refusal::Covering(w) if w.contains(operator)),
            "{case}: {err}"
        );
    }

    let inner = "\
\\* SPDX-License-Identifier: Apache-2.0
---- MODULE ParamNetInner ----
CONSTANT K
Op == K = {}
====
";
    let _kept = derived_with_extra(
        "net_param_instance",
        "ParamNetInner.tla",
        inner,
        "NetHelper == net",
        "I(k) == INSTANCE ParamNetInner WITH K <- k\nNetHelper == I(net)!Op",
    );
    let path = temp_dir("net_param_instance").join("CoverCluster.tla");
    let text = std::fs::read_to_string(&path).unwrap().replace(
        HIST_LINE,
        "      /\\ hist' = IF NetHelper THEN hist ELSE hist",
    );
    std::fs::write(&path, text).unwrap();
    let param_inst = TlaModule::read(&path).unwrap();
    let shape = ClusterShape::read(&param_inst).unwrap();
    let err = CoveringEligibility::check(&param_inst, &shape, &["SafeClaim"]).unwrap_err();
    assert!(
        matches!(err.refusal(), Refusal::Covering(w) if w.contains("in NetHelper")),
        "{err}"
    );
}

#[test]
fn step_and_history_reading_net_via_instance_point_to_substitution() {
    let inner = "\
\\* SPDX-License-Identifier: Apache-2.0
---- MODULE NetObs ----
VARIABLE x
Empty == x = {}
====
";
    let step_inst = derived_with_extra(
        "step_net_instance",
        "NetObs.tla",
        inner,
        "Helper(s) == s",
        "O == INSTANCE NetObs WITH x <- net\nHelper(s) == IF O!Empty THEN s ELSE s",
    );
    let shape = ClusterShape::read(&step_inst).unwrap();
    let err = CoveringEligibility::check(&step_inst, &shape, &["SafeClaim"]).unwrap_err();
    assert!(
        matches!(err.refusal(), Refusal::Covering(w) if w.contains("Step reads net in Empty")),
        "{err}"
    );
    let loc = err.location().unwrap();
    assert_eq!((loc.module(), loc.line()), ("CoverCluster", 13));

    let hist_inst = derived_with_extra(
        "hist_net_instance",
        "NetObs.tla",
        inner,
        "NetHelper == net",
        "O == INSTANCE NetObs WITH x <- net\nNetHelper == O!Empty",
    );
    let hist_mod = {
        let dir = temp_dir("hist_net_instance");
        let path = dir.join("CoverCluster.tla");
        let text = std::fs::read_to_string(&path).unwrap().replace(
            HIST_LINE,
            "      /\\ hist' = IF NetHelper THEN hist ELSE hist",
        );
        std::fs::write(&path, text).unwrap();
        TlaModule::read(&path).unwrap()
    };
    let hist_shape = ClusterShape::read(&hist_mod).unwrap();
    let hist_err = CoveringEligibility::check(&hist_mod, &hist_shape, &["SafeClaim"]).unwrap_err();
    assert!(
        matches!(hist_err.refusal(), Refusal::Covering(w) if w.contains("history variable hist reads net in Empty")),
        "{hist_err}"
    );
    let hist_loc = hist_err.location().unwrap();
    assert_eq!((hist_loc.module(), hist_loc.line()), ("CoverCluster", 23));
    let _kept = hist_inst;
}

#[test]
fn event_walk_handles_function_bounds_body_op_arg_and_param_instance() {
    let cases = [
        (
            "event_fn_bound",
            "LET F[x \\in IF e.tag = \"Bump\" THEN 0..1 ELSE 0..1] == x IN [hist EXCEPT ![p] = @ \\cup {F[0]}]",
            "in F",
        ),
        (
            "event_fn_body",
            "LET F[x \\in 0..1] == IF e.tag = \"Bump\" THEN x ELSE x IN [hist EXCEPT ![p] = @ \\cup {F[0]}]",
            "in F",
        ),
        (
            "event_op_arg",
            "LET LocalApply(Op(_), x) == Op(x) UsesE(x) == IF e.tag = \"Bump\" THEN x ELSE x IN [hist EXCEPT ![p] = @ \\cup {LocalApply(UsesE, 0)}]",
            "in UsesE",
        ),
    ];
    for (case, expr, operator) in cases {
        let module = derived(case, HIST_LINE, &format!("      /\\ hist' = {expr}"));
        let shape = ClusterShape::read(&module).unwrap();
        let err = CoveringEligibility::check(&module, &shape, &["SafeClaim"]).unwrap_err();
        assert!(
            matches!(err.refusal(), Refusal::Covering(w) if w.contains("event parameter") && w.contains(operator)),
            "{case}: {err}"
        );
    }

    let inner = "\
\\* SPDX-License-Identifier: Apache-2.0
---- MODULE ParamEvInner ----
CONSTANT K
Op == K = [tag |-> \"Bump\"]
====
";
    let param_inst = derived_with_extra(
        "event_param_instance",
        "ParamEvInner.tla",
        inner,
        "NetHelper == net",
        "I(k) == INSTANCE ParamEvInner WITH K <- k\nNetHelper == net",
    );
    let _kept = param_inst;
    let dir = temp_dir("event_param_instance");
    let path = dir.join("CoverCluster.tla");
    let text = std::fs::read_to_string(&path).unwrap().replace(
        HIST_LINE,
        "      /\\ hist' = [hist EXCEPT ![p] = @ \\cup {IF I(e)!Op THEN 1 ELSE 0}]",
    );
    std::fs::write(&path, text).unwrap();
    let module = TlaModule::read(&path).unwrap();
    let shape = ClusterShape::read(&module).unwrap();
    let err = CoveringEligibility::check(&module, &shape, &["SafeClaim"]).unwrap_err();
    assert!(
        matches!(err.refusal(), Refusal::Covering(w) if w.contains("event parameter in Take")),
        "{err}"
    );
}

#[test]
fn stuttering_handles_bool_not_or_fallback_and_projection_edges() {
    let cases = [
        (
            "unknown_cond_fallback",
            "IF nodes[p].me = 0 THEN hist ELSE hist",
            Stuttering::Always,
        ),
        (
            "bool_true",
            "IF TRUE THEN hist ELSE [hist EXCEPT ![p] = @ \\cup {r.node.v}]",
            Stuttering::Always,
        ),
        (
            "bool_false",
            "IF FALSE THEN [hist EXCEPT ![p] = @ \\cup {r.node.v}] ELSE hist",
            Stuttering::Always,
        ),
        (
            "implies_false_not",
            "IF ~(r.node.v = nodes[p].v) THEN [hist EXCEPT ![p] = @ \\cup {r.node.v}] ELSE hist",
            Stuttering::Always,
        ),
        (
            "implies_false_or",
            "IF r.node.v # nodes[p].v \\/ r.node.me # nodes[p].me THEN [hist EXCEPT ![p] = @ \\cup {r.node.v}] ELSE hist",
            Stuttering::Always,
        ),
        (
            "mismatched_field",
            "IF r.node.v = nodes[p].me THEN hist ELSE [hist EXCEPT ![p] = @ \\cup {r.node.v}]",
            Stuttering::Checked,
        ),
        (
            "wrong_index",
            "IF r.node = nodes[1 - p] THEN hist ELSE [hist EXCEPT ![p] = @ \\cup {r.node.v}]",
            Stuttering::Checked,
        ),
        (
            "wrong_index_rhs_result",
            "IF nodes[1 - p] = r.node THEN hist ELSE [hist EXCEPT ![p] = @ \\cup {r.node.v}]",
            Stuttering::Checked,
        ),
        (
            "non_result_lhs_nodes_rhs",
            "IF InitNode(p).v = nodes[p].v THEN hist ELSE [hist EXCEPT ![p] = @ \\cup {r.node.v}]",
            Stuttering::Checked,
        ),
    ];
    for (case, replacement, expected) in cases {
        let module = derived(case, HIST_LINE, &format!("      /\\ hist' = {replacement}"));
        let shape = ClusterShape::read(&module).unwrap();
        let report = CoveringEligibility::check(&module, &shape, &["SafeClaim"]).unwrap();
        assert_eq!(report.stuttering(), expected, "{case}");
    }
}

#[test]
fn stuttering_handles_nested_projections_depth_mismatch_and_other_history_var() {
    let text = std::fs::read_to_string(fixture("covering/CoverCluster.tla")).unwrap();
    let nested_base = text
        .replace(
            "Node == [me : Id, v : 0..1]",
            "Node == [me : Id, v : 0..1, sub : [b : 0..1]]",
        )
        .replace(
            "InitNode(p) == [me |-> p, v |-> 0]",
            "InitNode(p) == [me |-> p, v |-> 0, sub |-> [b |-> 0]]",
        );
    for (case, replacement, expected) in [
        (
            "multi_level_projection",
            "IF r.node.sub.b = nodes[p].sub.b THEN hist ELSE [hist EXCEPT ![p] = @ \\cup {r.node.v}]",
            Stuttering::Always,
        ),
        (
            "mismatched_depth",
            "IF r.node.sub.b = nodes[p].sub THEN hist ELSE [hist EXCEPT ![p] = @ \\cup {r.node.v}]",
            Stuttering::Checked,
        ),
    ] {
        let dir = temp_dir(case);
        let path = dir.join("CoverCluster.tla");
        std::fs::write(
            &path,
            nested_base.replace(HIST_LINE, &format!("      /\\ hist' = {replacement}")),
        )
        .unwrap();
        let module = TlaModule::read(&path).unwrap();
        let shape = ClusterShape::read(&module).unwrap();
        let report = CoveringEligibility::check(&module, &shape, &["SafeClaim"]).unwrap();
        assert_eq!(report.stuttering(), expected, "{case}");
    }

    let two_hist = text
        .replace("VARIABLES nodes, net, hist", "VARIABLES nodes, net, hist, hist2")
        .replace(
            "        /\\ hist = [p \\in Id |-> {}]",
            "        /\\ hist = [p \\in Id |-> {}]\n        /\\ hist2 = [p \\in Id |-> {}]",
        )
        .replace(
            HIST_LINE,
            "      /\\ hist' = IF r.node.v = nodes[p].v THEN hist2 ELSE hist\n      /\\ hist2' = hist2",
        );
    let dir = temp_dir("other_history_var");
    let path = dir.join("CoverCluster.tla");
    std::fs::write(&path, two_hist).unwrap();
    let module = TlaModule::read(&path).unwrap();
    let shape = ClusterShape::read(&module).unwrap();
    let report = CoveringEligibility::check(&module, &shape, &["SafeClaim"]).unwrap();
    assert_eq!(report.histories()[0].name(), "hist");
    assert_eq!(report.histories()[0].stuttering(), Stuttering::Checked);
    assert_eq!(report.histories()[1].name(), "hist2");
    assert_eq!(report.histories()[1].stuttering(), Stuttering::Always);
    assert_eq!(report.stuttering(), Stuttering::Checked);
}

// Regression test for a multi-parameter `LET ... INSTANCE` operator containing
// a nested `LET` (not a mutant killer for `Scope::Instance` depth arithmetic in
// `covering_walk.rs`).
#[test]
fn instance_with_two_bound_vars_and_nested_let_is_not_confused_with_event() {
    let inner = "\
\\* SPDX-License-Identifier: Apache-2.0
---- MODULE TwoBoundInner ----
EXTENDS Integers
Op(a, b) == a + b = 0 /\\ (LET z == 1 IN b + z = 1)
====
";
    let dir = temp_dir("instance_two_bound");
    std::fs::write(dir.join("TwoBoundInner.tla"), inner).unwrap();
    let text = std::fs::read_to_string(fixture("covering/CoverCluster.tla")).unwrap();
    let path = dir.join("CoverCluster.tla");
    std::fs::write(
        &path,
        text.replace(
            HIST_LINE,
            "      /\\ hist' = LET TB == INSTANCE TwoBoundInner IN [hist EXCEPT ![p] = @ \\cup {IF TB!Op(0, 0) THEN 1 ELSE 0}]",
        ),
    )
    .unwrap();
    let updated = TlaModule::read(&path).unwrap();
    let shape = ClusterShape::read(&updated).unwrap();
    let report = CoveringEligibility::check(&updated, &shape, &["SafeClaim"]).unwrap();
    assert_eq!(report.stuttering(), Stuttering::Checked);
}
