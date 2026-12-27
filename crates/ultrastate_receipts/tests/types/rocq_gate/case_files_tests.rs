// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
use ultrastate_receipts::ClaimName;

use crate::utils_tests::toy_gate::{claim_of, ToyGate, CLUSTER};

/// How the comparison ends after `change`, where nothing is compiled for it.
fn refused(change: impl Fn(&ToyGate)) -> String {
    let toy = ToyGate::new();
    change(&toy);
    let (proved, report) = toy.prove(CLUSTER, &["comparison"]);
    assert!(toy.calls().is_empty());
    let found = claim_of(&proved, &ClaimName::Comparison);
    assert!(
        report.contains(&format!("  the comparison: {found}\n")),
        "{report}"
    );
    let root = toy.scratch.root().display().to_string();
    found.replace(&root, "ROOT")
}

#[test]
fn cases_that_show_nothing_of_the_specification() {
    let sources = "cases/sources.txt";
    let without = |start: &'static str| {
        move |toy: &ToyGate| {
            let text = toy.scratch.read(sources);
            let kept: Vec<&str> = text
                .lines()
                .filter(|line| !line.starts_with(start))
                .collect();
            assert_eq!(kept.len() + 1, text.lines().count());
            let _file = toy.put(sources, &(kept.join("\n") + "\n"));
        }
    };
    assert_eq!(
        refused(|toy| toy.scratch.remove("cases/cases.txt")),
        "not tried: no cases in ROOT/cases: run rocq_gen --cases"
    );
    assert_eq!(
        refused(|toy| toy.scratch.remove(sources)),
        "not tried: the cases in ROOT/cases have no sources.txt"
    );
    assert_eq!(
        refused(without("- Module `Toy.tla`")),
        "not tried: the cases were computed without Module `Toy.tla`"
    );
    assert_eq!(
        refused(without("- Proof `config/2-One.cfg`")),
        "not tried: the cases were computed without Proof `config/2-One.cfg`"
    );
    assert_eq!(
        refused(|toy| {
            let _file = toy.put("examples/cluster/rocq/config/2-One.cfg", "CONSTANT N = 2\n");
        }),
        "not tried: the cases are of an older specification: Proof `config/2-One.cfg` changed"
    );
    assert_eq!(
        refused(|toy| {
            let _file = toy.put(
                "examples/cluster/rocq/proof.txt",
                &(toy.scratch.read("examples/cluster/rocq/proof.txt") + "property More\n"),
            );
        }),
        "not tried: the cases are of an older specification: Proof `proof.txt` changed"
    );
}

#[test]
fn a_configuration_without_a_kind_of_cases() {
    for (left_out, kind) in [
        ("start", "start"),
        ("steps_1", "steps"),
        ("states", "states"),
    ] {
        let found = refused(|toy| {
            let index = toy.scratch.read("cases/cases.txt");
            let kept = index.lines().filter(|line| !line.contains(left_out));
            let kept: String = kept.map(|line| format!("{line}\n")).collect();
            let _file = toy.put("cases/cases.txt", &kept);
        });
        assert_eq!(
            found,
            format!("not tried: no cases of the kind `{kind}` at config/2-One.cfg")
        );
    }
    // The files of another configuration, whose name begins with that of this one, are none of it.
    let found = refused(|toy| {
        let index = toy.scratch.read("cases/cases.txt");
        for name in index.lines() {
            let _file = toy.put(&format!("cases/{}", name.replace("One", "One_b")), "");
        }
        let _file = toy.put("cases/cases.txt", &index.replace("One", "One_b"));
    });
    assert_eq!(
        found,
        "not tried: no cases of the kind `start` at config/2-One.cfg"
    );
}

#[test]
fn an_index_that_names_no_case_file() {
    for (line, why) in [
        (
            "C2_One_start",
            "/cases/cases.txt: `C2_One_start` is no case file",
        ),
        ("../x.v", "/cases/cases.txt: `../x.v` is no case file"),
        ("2.v", "Proof `2.v` has no name of a Rocq module"),
        ("Absent.v", "/cases/Absent.v: "),
    ] {
        let toy = ToyGate::new();
        let _file = toy.put("cases/cases.txt", &format!("{line}\n"));
        let error = toy.try_prove(&toy.gate(), CLUSTER).unwrap_err().to_string();
        assert!(error.contains(why), "{error}");
    }
}

#[test]
fn the_cases_of_the_build_folder() {
    let toy = ToyGate::new();
    let root = toy.scratch.root();
    let own = root.join("target/rocq/examples/cluster");
    std::fs::create_dir_all(&own).unwrap();
    std::fs::rename(root.join("cases"), own.join("cases")).unwrap();
    let gate = ultrastate_receipts::RocqGate::new(root).with_rocq(root.join("bin/rocq"));
    assert!(gate.jobs() > 0);
    let (proved, report) = toy.try_prove(&gate, CLUSTER).unwrap();
    assert!(proved.is_proved(), "{report}");
}
