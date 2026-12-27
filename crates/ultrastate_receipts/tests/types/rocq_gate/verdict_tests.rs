// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use crate::utils_tests::toy_gate::{claim_of, lemma_of, ToyGate, CLUSTER, COUNTER};
use ultrastate_receipts::ClaimName;

const STEP: &str = "examples/counter/rocq/hand/Step.v";
const AXIOMS: &str = "From Proof Require Spec.\n(*? printf 'Axioms:\\n";

#[test]
fn a_proof_that_rests_on_axioms() {
    for (printed, wanted) in [
        ("Proof.Spec.listed : False\\n'", "proved"),
        ("Proof.Spec.listed\\n  : a type\\n    below\\n'", "proved"),
        ("Proof.Spec.listed :\\n  a type\\n'", "proved"),
        (
            "Proof.Step.Step : True\\n'",
            "open: it rests on Proof.Step.Step",
        ),
        (
            "Proof.Spec.listed : False\\nb : nat\\na : nat\\n'",
            "open: it rests on b, a",
        ),
        // A definition whose check was turned off is printed as a sentence.
        (
            "f is assumed to be guarded.\\n'",
            "open: it rests on f is assumed to be guarded.",
        ),
        ("'", "refused: Rocq printed no list of axioms on it"),
    ] {
        let toy = ToyGate::new();
        let _file = toy.put(STEP, &format!("{AXIOMS}{printed} *)\n"));
        let (proved, _) = toy.prove(COUNTER, &["Step"]);
        let found = lemma_of(&proved, "Step");
        assert_eq!(found, wanted, "{printed}");
        assert_eq!(toy.known(COUNTER).len(), usize::from(found == "proved"));
    }
}

#[test]
fn an_output_that_no_probe_prints() {
    for printed in [
        "true",
        "echo something",
        "printf 'Closed under the global context\\nmore\\n'",
    ] {
        let toy = ToyGate::new();
        let _file = toy.put(
            STEP,
            &format!("From Proof Require Spec.\n(*? {printed} *)\n"),
        );
        let (proved, _) = toy.prove(COUNTER, &["Step"]);
        assert_eq!(
            lemma_of(&proved, "Step"),
            "refused: Rocq printed no list of axioms on it"
        );
        assert!(toy.known(COUNTER).is_empty());
    }
}

#[test]
fn a_file_of_cases_that_holds_none() {
    for (count, wanted) in [
        (
            "\\n     = 0\\n     : nat",
            "refused: C2_One_start.v holds no case",
        ),
        ("", "refused: C2_One_start.v holds no case"),
        (
            "\\n     = many\\n",
            "refused: Rocq printed no list of axioms on it",
        ),
    ] {
        let toy = ToyGate::new();
        let text = format!(
            "From Proof Require Exec.\n(*? printf 'Closed under the global context{count}\\n' *)\n"
        );
        let _file = toy.put("cases/C2_One_start.v", &text);
        let (proved, _) = toy.prove(CLUSTER, &["comparison"]);
        assert_eq!(claim_of(&proved, &ClaimName::Comparison), wanted);
        assert!(toy.known(CLUSTER).is_empty());
    }
}
