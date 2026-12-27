// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//! What runs when, and what follows from how it ended.

use ultrastate_receipts::{ClaimName, RocqGate};

use crate::utils_tests::toy_gate::{claim_of, lemma_of, ToyGate, CLUSTER, COUNTER};

const STEP: &str = "examples/counter/rocq/hand/Step.v";
const KEEP: &str = "examples/counter/rocq/out/attempt2/Keep.v";
const LAST: &str = "examples/counter/rocq/out/attempt10/Keep.v";

#[test]
fn the_outcome_of_the_attempts_that_says_the_most() {
    let refused = "(*! echo 'Error: refused'; exit 1 *)\n";
    let open = "(*? printf 'Axioms:\\nx : T\\n' *)\n";
    let stray = "From Proof Require Nowhere.\n";
    for (second, last, wanted) in [
        (refused, open, "open: it rests on x"),
        (open, refused, "open: it rests on x"),
        (stray, stray, "refused: the first"),
        // Of two that say as much, the first.
        (refused, stray, "refused: the first"),
    ] {
        let toy = ToyGate::new();
        toy.put(KEEP, second);
        toy.put(LAST, last);
        let (proved, _) = toy.prove(COUNTER, &["Keep"]);
        assert_eq!(lemma_of(&proved, "Keep"), wanted);
    }
}

#[test]
fn an_attempt_whose_probe_is_refused_gives_way_to_the_next() {
    let toy = ToyGate::new();
    toy.put(KEEP, "(*? echo 'Error: another statement'; exit 1 *)\n");
    let (proved, report) = toy.prove(COUNTER, &[]);
    assert!(proved.is_proved(), "{report}");
    assert!(
        report.contains("  lemma Keep: proved by out/attempt10/Keep.v, "),
        "{report}"
    );
    let probed = toy
        .scratch
        .read("target/rocq/examples/counter/outputs/probes/out/attempt2/Keep.v.txt");
    assert_eq!(probed, "Error: another statement\n");
}

#[test]
fn the_reason_of_a_refusal() {
    for (command, wanted) in [
        (
            "exit 3",
            "refused: rocq ended with the status 3 and printed nothing",
        ),
        (
            "kill -9 $PPID; sleep 5",
            "refused: something other than the gate ended rocq",
        ),
        ("echo no error; exit 1", "refused: no error"),
        (
            "echo 'Error: a'; echo 'Error:  b'; echo '  c'; exit 1",
            "refused: b c",
        ),
    ] {
        let toy = ToyGate::new();
        toy.put(STEP, &format!("(*! {command} *)\n"));
        let (proved, _) = toy.prove(COUNTER, &["Step"]);
        assert_eq!(lemma_of(&proved, "Step"), wanted);
    }
    let toy = ToyGate::new();
    toy.put(STEP, "(*! printf 'Error: %0500d' 1; exit 1 *)\n");
    let (proved, _) = toy.prove(COUNTER, &["Step"]);
    assert_eq!(
        lemma_of(&proved, "Step"),
        format!("refused: {}", "0".repeat(400))
    );
}

#[test]
fn a_file_that_requires_what_is_none_of_the_proof() {
    let toy = ToyGate::new();
    toy.put(STEP, "From Proof Require Nowhere.\n");
    let (proved, _) = toy.prove(COUNTER, &["Step"]);
    let why = "not tried: hand/Step.v requires examples/counter/files/Nowhere.v, which is no file of the \
               proof or the library";
    assert_eq!(lemma_of(&proved, "Step"), why);
    assert_eq!(toy.calls(), ["dep"]);
}

#[test]
fn files_that_require_each_other() {
    let toy = ToyGate::new();
    toy.put("examples/counter/rocq/Spec.v", "From Proof Require Step.\n");
    let (proved, report) = toy.prove(COUNTER, &["Step"]);
    assert_eq!(
        lemma_of(&proved, "Step"),
        "not tried: files that it needs require each other"
    );
    assert!(!proved.is_proved(), "{report}");
}

#[test]
fn a_listing_that_fails_or_leaves_a_file_out() {
    let toy = ToyGate::new();
    toy.put("bin/dep_forgets", "examples/counter/files/Step.v");
    let (proved, _) = toy.prove(COUNTER, &["Step"]);
    assert_eq!(
        lemma_of(&proved, "Step"),
        "not tried: rocq dep lists no hand/Step.v"
    );
    toy.put("bin/dep_fails", "");
    let error = toy.try_prove(&toy.gate(), COUNTER).unwrap_err().to_string();
    assert_eq!(error, "rocq dep failed: Error: no dep");
}

#[test]
fn a_file_that_compiled_is_not_compiled_again() {
    let toy = ToyGate::new();
    assert_eq!(toy.prove(COUNTER, &["Step"]).0.outcomes().len(), 1);
    assert_eq!(toy.compiled(), ["Spec", "Step"]);
    toy.scratch.remove("examples/counter/rocq/rocq.receipt.md");
    let again = |wanted: &[&str]| {
        let (proved, _) = toy.prove(COUNTER, &["Step"]);
        assert_eq!(lemma_of(&proved, "Step"), "proved");
        assert_eq!(toy.compiled(), wanted);
        toy.scratch.remove("examples/counter/rocq/rocq.receipt.md");
    };
    // The probe runs again, as the record forgot the lemma.
    again(&[]);
    // A compiled file that is not the one of its key.
    toy.put("target/rocq/examples/counter/files/Step.vo", "another");
    again(&["Step"]);
    // A file and what requires it.
    toy.put("examples/counter/rocq/Spec.v", "(* changed *)\n");
    again(&["Spec", "Step"]);
    // Another build of the pinned version.
    toy.put(
        "bin/version",
        "The Rocq Prover, version 9.3.1\ncompiled with another\n",
    );
    again(&["Spec", "Step"]);
}

#[test]
fn a_build_folder_forgets_the_files_the_proof_lost() {
    let toy = ToyGate::new();
    assert!(toy.prove(COUNTER, &[]).0.is_proved());
    toy.scratch.remove("examples/counter/rocq/hand/Step.v");
    toy.put(
        "examples/counter/rocq/Safety.v",
        "From Proof Require Keep.\n",
    );
    assert!(toy.prove(COUNTER, &[]).0.is_proved());
    let built = toy.scratch.root().join("target/rocq/examples/counter");
    assert!(!built.join("files/Step.vo").exists() && !built.join("files/Step.v").exists());
    assert!(built.join("files/Spec.vo").is_file());
}

#[test]
fn a_rocq_that_writes_no_compiled_file() {
    let toy = ToyGate::new();
    toy.put(STEP, "(*! exit 0 *)\n");
    let error = toy.try_prove(&toy.gate(), COUNTER).unwrap_err().to_string();
    assert_eq!(error, "rocq wrote no examples/counter/files/Step.vo");
}

#[test]
fn a_source_that_changes_while_rocq_runs() {
    let changed = |folder: &str, path: &str, only: &str| {
        let toy = ToyGate::new();
        let file = toy.scratch.root().join(path);
        let own = toy.scratch.read(path);
        let text = format!("{own}(*! echo >> '{}' *)\n", file.display());
        toy.put(path, &text);
        let gate: RocqGate = toy.gate().with_only(vec![only.to_owned()]);
        let error = toy.try_prove(&gate, folder).unwrap_err().to_string();
        assert!(toy.known(folder).is_empty());
        error
    };
    assert_eq!(
        changed(COUNTER, STEP, "Step"),
        "hand/Step.v changed while Rocq ran: run the gate again"
    );
    assert_eq!(
        changed(CLUSTER, "examples/cluster/rocq/out/Exec.v", "comparison"),
        "out/Exec.v changed while Rocq ran: run the gate again"
    );
}

#[test]
fn the_theorem_needs_its_witness() {
    let toy = ToyGate::new();
    toy.put(
        "examples/counter/rocq/Witness.v",
        "(*! echo 'Error: none'; exit 1 *)\n",
    );
    let (proved, report) = toy.prove(COUNTER, &[]);
    assert_eq!(claim_of(&proved, &ClaimName::Theorem), "refused: none");
    assert!(
        report.contains("  the theorem (Witness.v): refused: none\n"),
        "{report}"
    );
    toy.scratch.remove("examples/counter/rocq/Witness.v");
    let (without, _) = toy.prove(COUNTER, &[]);
    assert_eq!(
        claim_of(&without, &ClaimName::Theorem),
        "not tried: there is no Witness.v"
    );
    assert_eq!(toy.known(COUNTER), ["Keep", "Step"]);
}

#[test]
fn a_record_that_was_edited_does_not_count() {
    let toy = ToyGate::new();
    assert!(toy.prove(COUNTER, &[]).0.is_proved());
    let record = "examples/counter/rocq/rocq.receipt.md";
    toy.put(
        record,
        &toy.scratch.read(record).replace("proved: ", "proved : "),
    );
    let (proved, report) = toy.prove(COUNTER, &[]);
    assert!(report.contains("  the record does not count: "), "{report}");
    assert!(proved.is_proved());
    assert_eq!(claim_of(&proved, &ClaimName::Theorem), "proved");
}

#[test]
fn a_lemma_that_fails_beside_a_theorem_that_is_known() {
    let toy = ToyGate::new();
    assert!(toy.prove(COUNTER, &[]).0.is_proved());
    toy.put(
        "examples/counter/rocq/hand/Extra.v",
        "(*! echo 'Error: no'; exit 1 *)\n",
    );
    let (proved, report) = toy.prove(COUNTER, &[]);
    assert_eq!(lemma_of(&proved, "Extra"), "refused: no");
    assert_eq!(claim_of(&proved, &ClaimName::Theorem), "known");
    assert!(!proved.is_proved());
    let end = "  not proved: 1 claims failed; the record holds: proved: the theorem `safety`, ";
    assert!(report.contains(end), "{report}");
}
