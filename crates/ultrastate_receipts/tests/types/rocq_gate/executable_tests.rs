// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use ultrastate_receipts::{ClaimName, Outcome, Status};

use crate::utils_tests::toy_gate::{claim_of, ToyGate, COUNTER};

const LEASE_PRINTED_STATE: &str = "\
Record State : Type := mkState { server : Proof.Spec.Node;  grants : Proof.Spec.Grant -> Prop }.\n\
\n\
Arguments Proof.Spec.mkState server grants%_function_scope\n\
Arguments Proof.Spec.server s\n\
Arguments Proof.Spec.grants s _\n";

fn with_printed_state(toy: &ToyGate, output: &str) {
    let escaped = output.replace('\'', "'\\''").replace('\n', "\\n");
    toy.put(
        "examples/counter/rocq/Spec.v",
        &format!("(*? printf '%b' '{escaped}' *)\nFrom UltraState Require Cluster.\n"),
    );
    toy.put("examples/counter/rocq/Exec.v", "From Proof Require Spec.\n");
}

#[test]
fn a_hand_written_exec_is_probed_in_isolation_and_recorded_after_theorem() {
    let toy = ToyGate::new();
    with_printed_state(&toy, LEASE_PRINTED_STATE);
    let (proved, report) = toy.prove(COUNTER, &[]);
    assert!(proved.is_proved(), "{report}");
    assert_eq!(toy.known(COUNTER), ["Keep", "Step", "safety", "executable"]);
    let spec_probe = toy.probe(COUNTER, "Spec");
    assert!(
        spec_probe.contains("Print Proof.Spec.State."),
        "{spec_probe}"
    );
    let exec_probe = toy.probe(COUNTER, "Exec");
    assert!(!exec_probe.contains("Require Import"), "{exec_probe}");
    for expected in [
        "Proof.Spec.Init (Proof.Exec.den Proof.Exec.initX)",
        "Proof.Spec.Next (Proof.Exec.den sx) (Proof.Exec.den y)",
        "Proof.Exec.next_complete",
        "Proof.Spec.Bounded (Proof.Exec.den sx)",
        "Proof.Spec.server (Proof.Exec.den sx) = Proof.Exec.serverX sx",
        "Proof.Spec.grants (Proof.Exec.den sx) y <-> Stdlib.Lists.List.In y (Proof.Exec.grantsX sx)",
        "Proof.Exec.Same a b -> Proof.Spec.server a = Proof.Spec.server b",
        "Proof.Exec.Same a b -> forall y, Proof.Spec.grants a y <-> Proof.Spec.grants b y",
        "Proof.Exec.Next_same",
        "Proof.Exec.Bounded_same",
        "UltraState.Cluster.Reachable (fun x => x = Proof.Exec.initX) \
         (fun x y => Stdlib.Lists.List.In y (Proof.Exec.nextX x)) sx",
    ] {
        assert!(exec_probe.contains(expected), "{expected}\n{exec_probe}");
    }
    assert!(!exec_probe.contains("NodeEq"), "{exec_probe}");
    assert!(!exec_probe.contains("Message_eqb"), "{exec_probe}");
    assert!(!exec_probe.contains("AssumptionsX"), "{exec_probe}");
    assert_eq!(
        toy.proof(COUNTER).compare().unwrap().status(),
        Status::Current
    );
    let record = toy.scratch.read("examples/counter/rocq/rocq.receipt.md");
    let thm_pos = record.find("- Theorem ").unwrap();
    let exec_pos = record.find("- Executable by `Exec.v`").unwrap();
    assert!(thm_pos < exec_pos, "{record}");
}

#[test]
fn invalid_printed_state_shapes_are_refused() {
    for (printed, expected) in [
        (
            "Inductive State : Set := A : State | B : State.\n",
            "not a Record",
        ),
        (
            "Record State (A : Type) : Type := mkState { x : A }.\n",
            "takes parameters",
        ),
        ("Record State : Prop := mkState {  }.\n", "no fields"),
        (
            "Record State : Type := mkState { nodes : Z -> Proof.Spec.Node }.\n",
            "unsupported type",
        ),
        (
            "Record State : Type := mkState { votes : Z -> Z -> Prop }.\n",
            "unsupported type",
        ),
        (
            "Record State : Type := mkState { bad : forall x : Z, Prop }.\n",
            "unsupported type",
        ),
        (
            "Record State : Type := mkState { bad : (forall x : Z, Z) }.\n",
            "unsupported type",
        ),
        (
            "Record State : Type := mkState { sub : { n : Z | 0 <= n }; ok : Z }.\n",
            "unsupported type",
        ),
        (
            "Record State : Type := mkState { x : Z; y := x }.\n",
            "local definition",
        ),
    ] {
        let toy = ToyGate::new();
        with_printed_state(&toy, printed);
        let (proved, report) = toy.prove(COUNTER, &["executable"]);
        assert!(!proved.outcomes().values().all(Outcome::holds), "{report}");
        let outcome = claim_of(&proved, &ClaimName::Executable);
        assert!(
            outcome.contains("refused:") && outcome.contains(expected),
            "{printed}: {outcome}"
        );
    }
}

#[test]
fn multi_line_record_with_prod_and_list_fields_is_accepted() {
    let toy = ToyGate::new();
    with_printed_state(
        &toy,
        "Record State : Type := mkState\n  { pair_v : prod Z Z;\n    items : list Z;\n    tags : prod Z Z -> Prop }.\n",
    );
    let (proved, report) = toy.prove(COUNTER, &["executable"]);
    assert!(proved.outcomes().values().all(Outcome::holds), "{report}");
    let exec_probe = toy.probe(COUNTER, "Exec");
    assert!(exec_probe.contains("Proof.Spec.pair_v (Proof.Exec.den sx) = Proof.Exec.pair_vX sx"));
    assert!(exec_probe.contains("Proof.Spec.items (Proof.Exec.den sx) = Proof.Exec.itemsX sx"));
    assert!(exec_probe.contains(
        "Proof.Spec.tags (Proof.Exec.den sx) y <-> Stdlib.Lists.List.In y (Proof.Exec.tagsX sx)"
    ));
}

#[test]
fn only_executable_exits_one_on_failure_and_zero_on_pass() {
    let toy = ToyGate::new();
    with_printed_state(&toy, "Inductive State : Set := A : State.\n");
    let gate = toy.gate().with_only(vec!["executable".to_owned()]);
    let mut out = Vec::new();
    let status = gate
        .run(&[toy.scratch.root().join(COUNTER)], &mut out)
        .unwrap();
    assert_eq!(status, 1, "{}", String::from_utf8_lossy(&out));
}

#[test]
fn only_executable_exits_zero_and_errors_without_exec_v() {
    let toy = ToyGate::new();
    let gate = toy.gate().with_only(vec!["executable".to_owned()]);
    let err = toy.try_prove(&gate, COUNTER).unwrap_err().to_string();
    assert_eq!(err, "--only: the proof has no executable");

    with_printed_state(&toy, LEASE_PRINTED_STATE);
    let mut out = Vec::new();
    let status = gate
        .run(&[toy.scratch.root().join(COUNTER)], &mut out)
        .unwrap();
    assert_eq!(status, 0, "{}", String::from_utf8_lossy(&out));
    assert_eq!(toy.known(COUNTER), ["executable"]);
}

#[test]
fn folder_without_exec_v_never_runs_state_or_exec_probes() {
    let toy = ToyGate::new();
    let (proved, report) = toy.prove(COUNTER, &[]);
    assert!(proved.is_proved(), "{report}");
    assert!(
        !toy.calls().iter().any(|c| c.contains("Of_Spec")),
        "{:?}",
        toy.calls()
    );
    assert!(
        !toy.calls().iter().any(|c| c.contains("Of_Exec")),
        "{:?}",
        toy.calls()
    );
}

#[test]
fn editing_exec_v_marks_only_executable_stale() {
    let toy = ToyGate::new();
    with_printed_state(&toy, LEASE_PRINTED_STATE);
    assert!(toy.prove(COUNTER, &[]).0.is_proved());
    toy.put(
        "examples/counter/rocq/Exec.v",
        "From Proof Require Spec.\n(* edited *)\n",
    );
    let (proved, report) = toy.prove(COUNTER, &[]);
    assert!(proved.is_proved(), "{report}");
    let ran: Vec<String> = proved
        .outcomes()
        .iter()
        .filter(|(_, how)| **how == Outcome::Proved)
        .map(|(claim, _)| claim.shown())
        .collect();
    assert_eq!(ran, ["the executable"]);
}
