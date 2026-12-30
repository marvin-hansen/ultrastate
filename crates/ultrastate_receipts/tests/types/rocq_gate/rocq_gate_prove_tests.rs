// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use ultrastate_receipts::{ClaimName, Outcome, Status};

use crate::utils_tests::toy_gate::{claim_of, lemma_of, ToyGate, CLUSTER, COUNTER};

const LEMMAS: [&str; 4] = ["I_A", "L_A_B_Full", "L_A_Tick", "P_Safe"];

#[test]
fn a_specification_written_in_rocq_is_proved_and_then_known() {
    let toy = ToyGate::new();
    let (proved, report) = toy.prove(COUNTER, &[]);
    assert!(proved.is_proved(), "{report}");
    assert!(report.starts_with("examples/counter\n"), "{report}");
    let end = "  2 of 2 lemmas are proved; 0 claims were known\n  proved: the theorem `safety`, 2 lemmas; the \
               specification is the Rocq text, no TLA+ was compared\n";
    assert!(report.ends_with(end), "{report}");
    assert!(
        report.contains("  lemma Step: proved by hand/Step.v, "),
        "{report}"
    );
    assert!(report.contains("  the theorem: proved, "), "{report}");
    assert_eq!(toy.known(COUNTER), ["Keep", "Step", "safety"]);

    let (again, second) = toy.prove(COUNTER, &[]);
    assert!(again.is_proved());
    assert!(again
        .outcomes()
        .values()
        .all(|each| *each == Outcome::Known));
    assert!(
        second.contains("2 of 2 lemmas are proved; 3 claims were known"),
        "{second}"
    );
    assert_eq!(toy.calls(), Vec::<String>::new());
}

#[test]
fn attempts_are_tried_in_the_order_of_their_numbers() {
    let toy = ToyGate::new();
    let (proved, report) = toy.prove(COUNTER, &["Keep"]);
    assert_eq!(lemma_of(&proved, "Keep"), "proved");
    assert!(
        report.contains("  lemma Keep: proved by out/attempt2/Keep.v, "),
        "{report}"
    );
    // Spec.v once, the first attempt and the second, and neither the tenth nor another lemma.
    assert_eq!(toy.compiled(), ["Keep", "Keep", "Spec"]);
    let kept = toy
        .scratch
        .read("target/rocq/examples/counter/outputs/out/attempt1/Keep.v.txt");
    assert_eq!(kept, "Error: the first\n");
    // The theorem is not proved, so neither is the specification.
    assert!(!proved.is_proved());
    let record = toy.scratch.read("examples/counter/rocq/rocq.receipt.md");
    assert!(
        record.contains("`out/attempt2/Keep.v`") && !record.contains("attempt1"),
        "{record}"
    );
    // With the theorem, the accepted attempt alone is used.
    let (all, _) = toy.prove(COUNTER, &[]);
    assert!(all.is_proved());
    assert_eq!(lemma_of(&all, "Keep"), "known");
    assert!(!toy.compiled().contains(&"Keep".to_owned()));
}

#[test]
fn a_lemma_written_by_hand_takes_the_place_of_the_attempts() {
    let toy = ToyGate::new();
    toy.put(
        "examples/counter/rocq/hand/Keep.v",
        "(*! echo 'Error: by hand'; exit 1 *)\n",
    );
    let (proved, _) = toy.prove(COUNTER, &["Keep"]);
    assert_eq!(lemma_of(&proved, "Keep"), "refused: by hand");
    assert_eq!(toy.compiled(), ["Keep"]);
}

#[test]
fn the_theorem_alone_runs_the_lemmas_it_requires() {
    let toy = ToyGate::new();
    let (proved, report) = toy.prove(COUNTER, &["theorem"]);
    assert!(proved.is_proved(), "{report}");
    assert_eq!(toy.known(COUNTER), ["Keep", "Step", "safety"]);
    assert_eq!(proved.outcomes().len(), 3);
}

#[test]
fn a_translated_specification_is_proved_with_its_comparison() {
    let toy = ToyGate::new();
    let (proved, report) = toy.prove(CLUSTER, &[]);
    assert!(proved.is_proved(), "{report}");
    assert!(report.contains("  the comparison: proved, "), "{report}");
    assert!(
        report.contains("agrees with the TLA+ specification on 12 cases\n"),
        "{report}"
    );
    let mut wanted = vec!["comparison"];
    wanted.extend(LEMMAS);
    wanted.push("safety");
    assert_eq!(toy.known(CLUSTER), wanted);
    let record = toy.scratch.read("examples/cluster/rocq/rocq.receipt.md");
    for counted in ["3 `start`", "3 `steps`", "6 `states`"] {
        assert!(record.contains(counted), "{record}");
    }
}

#[test]
fn lemmas_without_a_theorem() {
    let toy = ToyGate::new();
    toy.scratch.remove("examples/cluster/rocq/out/Safety.v");
    let (proved, report) = toy.prove(CLUSTER, &[]);
    assert!(!proved.is_proved());
    assert_eq!(
        claim_of(&proved, &ClaimName::Theorem),
        "not tried: there is no Safety.v"
    );
    assert!(report.contains("  4 of 4 lemmas are proved; "), "{report}");
    assert!(
        report.contains("  there is no theorem: no Safety.v\n"),
        "{report}"
    );
}

#[test]
fn a_wrong_translation_whose_theorem_is_proved() {
    let toy = ToyGate::new();
    toy.put(
        "cases/C2_One_steps_1.v",
        "(*! echo 'Error: These cases disagree'; exit 1 *)\n",
    );
    let (proved, report) = toy.prove(CLUSTER, &[]);
    assert!(!proved.is_proved());
    assert_eq!(
        claim_of(&proved, &ClaimName::Comparison),
        "refused: These cases disagree"
    );
    assert_eq!(claim_of(&proved, &ClaimName::Theorem), "proved");
    assert!(
        report.contains("  the comparison (C2_One_steps_1.v): refused: "),
        "{report}"
    );
    assert_eq!(
        toy.known(CLUSTER),
        ["I_A", "L_A_B_Full", "L_A_Tick", "P_Safe", "safety"]
    );
}

#[test]
fn a_change_runs_what_rests_on_it_and_nothing_else() {
    let run = |path: &str, text: &str, wanted: &[&str]| {
        let toy = ToyGate::new();
        assert!(toy.prove(CLUSTER, &[]).0.is_proved());
        toy.put(path, text);
        if path.ends_with(".tla") {
            toy.compute_cases();
        }
        let (proved, report) = toy.prove(CLUSTER, &[]);
        assert!(proved.is_proved(), "{report}");
        let ran = proved
            .outcomes()
            .iter()
            .filter(|(_, how)| **how == Outcome::Proved);
        let ran: Vec<String> = ran.map(|(claim, _)| claim.shown()).collect();
        assert_eq!(ran, wanted, "{path}");
    };
    let conjunct = "From Proof Require Spec.\n(* another *)\n";
    // The lemmas of A_B, and those that rest on the whole invariant.
    run(
        "examples/cluster/rocq/out/inv/A_B.v",
        conjunct,
        &["lemma L_A_B_Full", "lemma P_Safe", "the theorem"],
    );
    let all = [
        "the comparison",
        "lemma I_A",
        "lemma L_A_B_Full",
        "lemma L_A_Tick",
        "lemma P_Safe",
        "the theorem",
    ];
    run("rocq/lib/Unused.v", "(* changed *)\n", &all);
    run("rocq/lib/Added.v", "(* added *)\n", &all);
    run(
        "examples/cluster/spec/Toy.tla",
        "---- MODULE Toy ----\n\\* why\n====\n",
        &["the comparison"],
    );
}

#[test]
fn a_name_of_no_claim() {
    let toy = ToyGate::new();
    for (folder, name, shown) in [
        (COUNTER, "comparison", "comparison"),
        (COUNTER, "Spec", "lemma Spec"),
        (CLUSTER, "Nothing", "lemma Nothing"),
    ] {
        let gate = toy.gate().with_only(vec![name.to_owned()]);
        let error = toy.try_prove(&gate, folder).unwrap_err().to_string();
        assert_eq!(error, format!("--only: the proof has no {shown}"));
    }
}

#[test]
fn nothing_is_written_beside_a_source() {
    let toy = ToyGate::new();
    let files = |folder: &str| {
        let mut found = Vec::new();
        let mut waiting = vec![toy.scratch.root().join(folder)];
        while let Some(next) = waiting.pop() {
            for entry in std::fs::read_dir(next).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    waiting.push(path);
                } else {
                    found.push(path);
                }
            }
        }
        found.sort();
        found
    };
    let (examples, library) = (files("examples"), files("rocq"));
    assert!(toy.prove(COUNTER, &[]).0.is_proved());
    let record = toy
        .scratch
        .root()
        .join("examples/counter/rocq/rocq.receipt.md");
    let after: Vec<_> = files("examples")
        .into_iter()
        .filter(|file| *file != record)
        .collect();
    assert_eq!(after, examples);
    assert_eq!(files("rocq"), library);
}

#[test]
fn a_translation_without_an_invariant_is_compared_alone() {
    let toy = ToyGate::new();
    toy.put(
        "examples/cluster/rocq/proof.txt",
        "module ToyInvariant\nproperty Safe\nconfiguration config/2-One.cfg\n",
    );
    toy.compute_cases();
    let gate = toy.gate().with_only(vec!["theorem".to_owned()]);
    let error = toy.try_prove(&gate, CLUSTER).unwrap_err().to_string();
    assert_eq!(error, "--only: the proof has no theorem");

    let (proved, report) = toy.prove(CLUSTER, &[]);
    assert!(proved.is_proved(), "{report}");
    assert_eq!(toy.known(CLUSTER), ["comparison"]);
    assert!(
        report.contains(
            "  compared, nothing is proved: the translation agrees with the TLA+ specification on 12 cases\n"
        ),
        "{report}"
    );
    assert!(!report.contains("no Safety.v"), "{report}");
    assert_eq!(
        toy.proof(CLUSTER).compare().unwrap().status(),
        Status::Current
    );
    assert_eq!(
        toy.proof(CLUSTER).summary().unwrap(),
        "compared, nothing is proved: the translation agrees with the TLA+ specification on 12 cases"
    );

    let (again, second) = toy.prove(CLUSTER, &[]);
    assert!(again.is_proved(), "{second}");
    assert!(second.contains("  the comparison was known\n"), "{second}");
    assert_eq!(toy.calls(), Vec::<String>::new());

    let broken = ToyGate::new();
    broken.put(
        "examples/cluster/rocq/proof.txt",
        "module ToyInvariant\nproperty Safe\nconfiguration config/2-One.cfg\n",
    );
    broken.compute_cases();
    broken.put(
        "cases/C2_One_steps_1.v",
        "(*! echo 'Error: These cases disagree'; exit 1 *)\n",
    );
    let (failed, failed_report) = broken.prove(CLUSTER, &[]);
    assert!(!failed.is_proved(), "{failed_report}");
    assert!(
        failed_report.contains(
            "  not compared, nothing is proved: no comparison with the TLA+ specification\n"
        ),
        "{failed_report}"
    );
}
