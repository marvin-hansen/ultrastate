// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
use std::time::Duration;

use ultrastate_receipts::{Caps, ClaimName, Command};

use crate::utils_tests::toy_gate::{claim_of, lemma_of, ToyGate, CLUSTER, COUNTER};

/// The exit status of the command line `text` on the checkout, and what it printed on both outputs.
fn run(toy: &ToyGate, text: &str) -> (u8, String, String) {
    let args: Vec<String> = text.split(' ').map(str::to_owned).collect();
    let command = Command::parse(&args, toy.scratch.root()).unwrap();
    let (mut out, mut errors) = (Vec::new(), Vec::new());
    let status = command
        .run(&mut std::io::empty(), &mut out, &mut errors)
        .unwrap();
    (
        status,
        String::from_utf8(out).unwrap(),
        String::from_utf8(errors).unwrap(),
    )
}

#[test]
fn the_exit_status_of_the_binary() {
    let toy = ToyGate::new();
    let gate = "gate examples/counter --rocq bin/rocq";
    let (status, out, errors) = run(&toy, &format!("{gate} --only Step"));
    assert_eq!((status, errors.as_str()), (1, ""), "{out}");
    let (status, out, errors) = run(&toy, gate);
    assert_eq!((status, errors.as_str()), (0, ""), "{out}");
    let (status, _, errors) = run(&toy, "gate examples/nothing --rocq bin/rocq");
    assert_eq!(status, 2);
    assert!(
        errors.starts_with("rocq gate: ")
            && errors.ends_with("/examples/nothing/rocq holds no proof.txt\n"),
        "{errors}"
    );
}

#[test]
fn another_version_of_rocq() {
    for (printed, given) in [
        ("The Rocq Prover, version 9.3.2\n", "9.3.2"),
        ("The Rocq Prover, version 9.3.10\n", "9.3.10"),
        ("9.3.1\n", "none"),
        ("The Rocq Prover, version\n", "none"),
    ] {
        let toy = ToyGate::new();
        let _file = toy.put("bin/version", printed);
        let (status, _, errors) = run(&toy, "gate examples/counter --rocq bin/rocq");
        assert_eq!(status, 2);
        assert_eq!(
            errors,
            format!("rocq gate: rocq is of the version {given}, and rocq-version pins 9.3.1\n")
        );
        assert!(toy.calls().is_empty());
        assert!(!toy.scratch.root().join("target").exists());
    }
    // One that prints the version and fails.
    let toy = ToyGate::new();
    toy.scratch.remove("bin/version");
    let (status, _, errors) = run(&toy, "gate examples/counter --rocq bin/rocq");
    assert_eq!(
        (status, errors.contains("the version none")),
        (2, true),
        "{errors}"
    );
    let (status, _, errors) = run(&toy, "gate examples/counter --rocq bin/none");
    assert_eq!((status, errors.contains("bin/none")), (2, true), "{errors}");
}

#[test]
fn a_current_record_needs_no_rocq() {
    let toy = ToyGate::new();
    assert!(toy.prove(COUNTER, &[]).0.is_proved());
    let (status, _, errors) = run(&toy, "gate examples/counter --rocq bin/none");
    assert_eq!((status, errors.as_str()), (0, ""));
}

#[test]
fn every_proof_of_the_checkout() {
    let toy = ToyGate::new();
    let _fixture = toy.put(
        "conformance/fixtures/rocq/planted/rocq/proof.txt",
        "no proof\n",
    );
    let mut out = Vec::new();
    assert_eq!(toy.gate().run(&[], &mut out).unwrap(), 0);
    let report = String::from_utf8(out).unwrap();
    let titles: Vec<&str> = report
        .lines()
        .filter(|line| !line.starts_with(' '))
        .collect();
    assert_eq!(titles, [CLUSTER, COUNTER]);
    // One that fails counts, whichever comes after it.
    let _file = toy.put("examples/cluster/rocq/out/inv/A.v", "(*! exit 3 *)\n");
    let mut out = Vec::new();
    assert_eq!(toy.gate().run(&[], &mut out).unwrap(), 1);
    let report = String::from_utf8(out).unwrap();
    assert!(
        report.contains("not tried: out/inv/A.v was not accepted"),
        "{report}"
    );
    std::fs::remove_dir_all(toy.scratch.root().join("examples")).unwrap();
    let error = toy
        .gate()
        .run(&[], &mut Vec::new())
        .unwrap_err()
        .to_string();
    assert!(error.starts_with("no rocq/proof.txt below "), "{error}");
}

#[test]
fn a_root_with_another_list_of_refused_errors() {
    let toy = ToyGate::new();
    let _file = toy.put("conformance/refused/rocq.txt", "case\trefused\terror\n");
    let (status, out, errors) = run(&toy, "gate examples/counter --rocq bin/rocq");
    assert_eq!((status, out.as_str()), (2, ""));
    assert!(
        errors.ends_with("differs from the list this gate was built with\n"),
        "{errors}"
    );
    let (status, _, second) = run(&toy, "gate --self-test --rocq bin/rocq");
    assert_eq!((status, second), (2, errors));
}

#[test]
fn a_root_without_a_library_of_its_own() {
    let toy = ToyGate::new();
    let root = toy.scratch.root();
    std::fs::rename(root.join("rocq/lib"), root.join("shared")).unwrap();
    let before = toy.scratch.read("shared/Cluster.v");
    let (status, _, errors) = run(&toy, "gate examples/counter --rocq bin/rocq");
    assert_eq!(status, 2);
    assert!(errors.contains("no shared Rocq library"), "{errors}");
    let gate = "gate examples/counter --rocq bin/rocq --library shared --build built";
    let (status, out, _) = run(&toy, gate);
    assert_eq!(status, 0, "{out}");
    assert!(root.join("built/examples/counter/files/Spec.vo").is_file());
    assert!(!root.join("target").exists());
    assert_eq!(toy.scratch.read("shared/Cluster.v"), before);
    assert!(root.join("examples/counter/rocq/rocq.receipt.md").is_file());
}

#[test]
fn a_build_folder_that_another_gate_holds() {
    let toy = ToyGate::new();
    let lock = toy.put("target/rocq/lock", "");
    let held = std::fs::File::create(lock).unwrap();
    held.lock().unwrap();
    let error = toy.try_prove(&toy.gate(), COUNTER).unwrap_err().to_string();
    assert!(error.starts_with("another gate runs in "), "{error}");
    drop(held);
    assert!(toy.prove(COUNTER, &[]).0.is_proved());
}

#[test]
fn a_capped_lemma_is_unknown_and_not_recorded() {
    let toy = ToyGate::new();
    let step = "examples/counter/rocq/hand/Step.v";
    let _file = toy.put(step, "(*! sleep 60 *)\n");
    let gate = toy.gate().with_only(vec!["Step".to_owned()]);
    let short = gate
        .clone()
        .with_jobs(2, Caps::new(1024, Duration::from_secs(2)));
    let (proved, _) = toy.try_prove(&short, COUNTER).unwrap();
    assert_eq!(
        lemma_of(&proved, "Step"),
        "time cap: unknown whether it holds"
    );
    let hold = "(*! dd if=/dev/zero bs=33554432 count=1 2>/dev/null | sleep 60 *)\n";
    let _file = toy.put(step, hold);
    let small = gate.with_jobs(2, Caps::new(28, Duration::from_secs(60)));
    let (proved, _) = toy.try_prove(&small, COUNTER).unwrap();
    assert_eq!(
        lemma_of(&proved, "Step"),
        "memory cap: unknown whether it holds"
    );
    assert!(toy.known(COUNTER).is_empty());
    let (all, _) = toy
        .try_prove(&small.with_only(Vec::new()), COUNTER)
        .unwrap();
    assert_eq!(
        claim_of(&all, &ClaimName::Theorem),
        "not tried: hand/Step.v was not accepted"
    );
}

#[test]
fn a_proof_in_a_folder_with_a_space_and_one_at_the_root() {
    let toy = ToyGate::new();
    let root = toy.scratch.root();
    std::fs::rename(root.join(COUNTER), root.join("examples/a counter")).unwrap();
    let (proved, report) = toy.prove("examples/a counter", &[]);
    assert!(proved.is_proved(), "{report}");
    std::fs::rename(root.join("examples/a counter/rocq"), root.join("own")).unwrap();
    for file in [
        "proof.txt",
        "Spec.v",
        "Safety.v",
        "Witness.v",
        "hand/Step.v",
        "out/attempt2/Keep.v",
    ] {
        let _file = toy.put(
            &format!("rocq/{file}"),
            &toy.scratch.read(&format!("own/{file}")),
        );
    }
    let library = root.join("shared");
    std::fs::rename(root.join("rocq/lib"), &library).unwrap();
    let mut out = Vec::new();
    let proved = toy
        .gate()
        .with_library(library)
        .prove(root, &mut out)
        .unwrap();
    let report = String::from_utf8(out).unwrap();
    assert!(proved.is_proved() && report.starts_with(".\n"), "{report}");
    assert!(root.join("target/rocq/root/files/Spec.vo").is_file());
}
