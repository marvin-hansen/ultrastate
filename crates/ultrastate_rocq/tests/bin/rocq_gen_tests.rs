// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! `rocq_gen --cases`, each run in its own process, as each loads other configurations.

use std::path::Path;

use crate::utils_tests::{copied_timers, replace_in, rocq_gen, scratch};

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

#[test]
fn rocq_gen_without_its_arguments_prints_its_usage() {
    let output = rocq_gen(&[Path::new("--cases")]);
    assert_eq!(output.status.code(), Some(2));
    assert!(text(&output.stderr).contains("rocq_gen --cases <dir> <rocq folder>"));
}

#[test]
fn rocq_gen_writes_the_cases_and_prints_their_numbers() {
    let scratch = scratch("rocq_gen_cases");
    let rocq = copied_timers(&scratch);
    std::fs::rename(rocq.join("config/Two.cfg"), rocq.join("config/2-two.cfg")).unwrap();
    replace_in(
        &rocq.join("proof.txt"),
        "config/Two.cfg",
        "config/2-two.cfg",
    );
    let out = scratch.join("cases");
    let output = rocq_gen(&[Path::new("--cases"), &out, &rocq]);
    let printed = text(&output.stdout);
    assert!(output.status.success(), "{}", text(&output.stderr));
    assert!(
        printed.starts_with("config/2-two.cfg: InitNode 1, "),
        "{printed}"
    );
    assert!(
        printed.contains("config/Three.cfg: InitNode 1, "),
        "{printed}"
    );
    assert!(out.join("C2_two_start.v").exists());
    assert!(out.join("Three_steps_1.v").exists());
}

#[test]
fn rocq_gen_refuses_constants_of_one_value_and_assumptions_never_held() {
    let scratch = scratch("rocq_gen_one");
    let rocq = copied_timers(&scratch);
    replace_in(
        &rocq.join("proof.txt"),
        "configuration config/Two.cfg\n",
        "",
    );
    replace_in(
        &rocq.join("TimersInvariant.tla"),
        "MaxTime \\in Nat",
        "MaxTime \\in Nat\n                    /\\ Slots < 3",
    );
    let output = rocq_gen(&[Path::new("--cases"), &scratch.join("cases"), &rocq]);
    let refusal = text(&output.stderr);
    assert!(!output.status.success());
    for missing in [
        "the constant Slots has one value, 3",
        "the constant MaxTime has one value, 1",
        "the assumptions hold at no configuration",
    ] {
        assert!(refusal.contains(missing), "{missing}: {refusal}");
    }
    assert!(!scratch.join("cases").exists());
}

#[test]
fn rocq_gen_refuses_a_property_that_no_case_shows_false() {
    let scratch = scratch("rocq_gen_true");
    let rocq = copied_timers(&scratch);
    replace_in(
        &rocq.join("TimersInvariant.tla"),
        "\n=====",
        "\nAlwaysTrue == table.first \\in Deadline\n=====",
    );
    replace_in(
        &rocq.join("proof.txt"),
        "property NoneEarlier\n",
        "property NoneEarlier\nproperty AlwaysTrue\n",
    );
    let output = rocq_gen(&[Path::new("--cases"), &scratch.join("cases"), &rocq]);
    let refusal = text(&output.stderr);
    assert!(!output.status.success());
    assert!(
        refusal.contains("the property AlwaysTrue is never false"),
        "{refusal}"
    );
    assert!(!refusal.contains("NoneEarlier is never"), "{refusal}");
}

/// The invariant of the timers fixture with `conjunct` beside its last one, and `rocq_gen` run on
/// it with the output folder `out`.
fn tried(name: &str, conjunct: &str) -> (std::path::PathBuf, String) {
    let scratch = scratch(name);
    let rocq = copied_timers(&scratch);
    replace_in(
        &rocq.join("TimersInvariant.tla"),
        "/\\ NoneEarlier",
        &format!("/\\ NoneEarlier\n       /\\ {conjunct}"),
    );
    let output = rocq_gen(&[&rocq]);
    assert!(!output.status.success());
    (rocq.join("out"), text(&output.stderr))
}

#[test]
fn rocq_gen_names_a_conjunct_that_a_step_breaks() {
    let (out, refusal) = tried("rocq_gen_broken", "table.first = Never");
    for part in [
        "does not hold at config/Two.cfg, broken by Arm from the state",
        "table = ",
        "- table.first = Never",
    ] {
        assert!(refusal.contains(part), "{part}: {refusal}");
    }
    assert!(!out.exists());
}

#[test]
fn rocq_gen_names_a_conjunct_that_an_initial_state_breaks() {
    let (out, refusal) = tried("rocq_gen_initial", "table.first < Never");
    assert!(refusal.contains("broken by an initial state"), "{refusal}");
    assert!(refusal.contains("table.first < Never"), "{refusal}");
    assert!(!out.exists());
}

#[test]
fn rocq_gen_refuses_an_invariant_that_no_configuration_tries() {
    let scratch = scratch("rocq_gen_untried");
    let rocq = copied_timers(&scratch);
    replace_in(
        &rocq.join("TimersInvariant.tla"),
        "MaxTime \\in Nat",
        "MaxTime \\in Nat\n                    /\\ Slots > 10",
    );
    let output = rocq_gen(&[&rocq]);
    assert!(!output.status.success());
    assert!(text(&output.stderr).contains("the assumptions hold at no configuration"));
}

#[test]
fn rocq_gen_check_finds_what_differs_and_writing_repairs_it() {
    let scratch = scratch("rocq_gen_check");
    let rocq = copied_timers(&scratch);
    let check = || rocq_gen(&[Path::new("--check"), &rocq]);
    assert!(text(&check().stderr).contains("Spec.v: missing"));
    assert!(rocq_gen(&[&rocq]).status.success());
    assert!(check().status.success(), "{}", text(&check().stderr));

    let out = rocq.join("out");
    std::fs::write(out.join("Spec.v"), "changed").unwrap();
    std::fs::write(out.join("attempt1/L_Old.v"), "").unwrap();
    std::fs::write(out.join("notes.txt"), "kept").unwrap();
    let found = check();
    assert_eq!(found.status.code(), Some(1));
    let found = text(&found.stderr);
    for part in [
        "Spec.v: not as generated",
        "L_Old.v: not generated",
        "notes.txt: not generated",
    ] {
        assert!(found.contains(part), "{part}: {found}");
    }
    assert_eq!(found.lines().count(), 4, "{found}");

    assert!(rocq_gen(&[&rocq]).status.success());
    assert!(!out.join("attempt1/L_Old.v").exists());
    assert_eq!(
        std::fs::read_to_string(out.join("notes.txt")).unwrap(),
        "kept"
    );
}

#[test]
fn rocq_gen_does_not_write_into_a_folder_by_hand() {
    let scratch = scratch("rocq_gen_by_hand");
    let rocq = copied_timers(&scratch);
    let output = rocq_gen(&[&rocq, &rocq]);
    assert!(text(&output.stderr).contains("a folder of files by hand, as output"));
    assert!(!rocq.join("Spec.v").exists());
}

#[test]
fn rocq_gen_without_an_invariant_writes_only_spec_and_exec() {
    let scratch = scratch("rocq_gen_translation_only");
    let rocq = copied_timers(&scratch);
    replace_in(&rocq.join("proof.txt"), "invariant Inv\n", "");
    let output = rocq_gen(&[&rocq]);
    assert!(output.status.success(), "{}", text(&output.stderr));
    let out = rocq.join("out");
    assert!(out.join("Spec.v").is_file());
    assert!(out.join("Exec.v").is_file());
    assert!(!out.join("Safety.v").exists());
    assert!(!out.join("Inv.v").exists());
    assert!(!out.join("inv").exists());
    assert!(rocq_gen(&[Path::new("--check"), &rocq]).status.success());

    let cases = scratch.join("cases");
    let cases_output = rocq_gen(&[Path::new("--cases"), &cases, &rocq]);
    assert!(
        cases_output.status.success(),
        "{}",
        text(&cases_output.stderr)
    );
    assert!(cases.join("cases.txt").is_file());

    std::fs::create_dir_all(rocq.join("hand")).unwrap();
    std::fs::write(rocq.join("hand/L_Old.v"), "").unwrap();
    let refused = rocq_gen(&[&rocq]);
    assert!(!refused.status.success());
    assert!(text(&refused.stderr).contains("hand/L_Old.v, the name of no lemma"));
}
