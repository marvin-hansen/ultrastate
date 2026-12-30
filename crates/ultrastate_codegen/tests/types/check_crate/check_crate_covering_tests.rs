// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! End-to-end tests of generated `MessageSet::is_superset`, `impl Covering`, `is_still`,
//! `CheckMode::Cover`, `--verify-certificate`, `--compare`, eligibility refusals, panic
//! freedom, and planted covering errors.
#![cfg(test)]

#[expect(
    dead_code,
    reason = "this target builds covering fixtures in debug mode without receipt lists"
)]
#[path = "../../utils_tests/check_workspace.rs"]
mod check_workspace;

#[expect(
    dead_code,
    reason = "this target pins conformance/refused/covering.txt via assert_listed_in_and_refused"
)]
#[path = "../../../../ultrastate_reads/tests/utils_tests/refused_errors.rs"]
mod refused_errors;

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;

use check_workspace::{
    build, check, cluster_fixtures, generate, line, number, repo, scratch, spec_scratch, succeeded,
    target, write_workspace,
};
use ultrastate_codegen::PanicCheck;

/// Workspace containing eligible, checked, ineligible, overridden, and planted-error crates.
fn workspace() -> &'static Path {
    static DIR: OnceLock<PathBuf> = OnceLock::new();
    DIR.get_or_init(|| {
        let (spec, dir) = spec_scratch("check_covering", &cluster_fixtures());
        generate(&spec, &dir, "TinyCluster.cfg", "tinycov", &[]);
        generate(&spec, &dir, "MixedCluster.cfg", "mixedcov", &[]);
        generate(&spec, &dir, "CheckedCluster.cfg", "checkedcov", &[]);
        generate(&spec, &dir, "UnsafeCheckedCluster.cfg", "unsafecov", &[]);
        generate(&spec, &dir, "WideCluster.cfg", "widecov", &[]);
        generate(
            &spec,
            &dir,
            "OverrideCluster.cfg",
            "overridecov",
            &["--skip_obligations"],
        );
        // Planted errors.
        generate(&spec, &dir, "TinyCluster.cfg", "tinybadsuper", &[]);
        let bad_super_path = dir.join("tinybadsuper/src/lib.rs");
        let bad_super_text = std::fs::read_to_string(&bad_super_path).unwrap();
        let msg_start = bad_super_text
            .find("impl MessageSet {")
            .expect("impl MessageSet in tinybadsuper");
        let (before, after) = bad_super_text.split_at(msg_start);
        let patched = after.replacen(
            ".all(|(a, b)| (*a & b) == b)",
            ".all(|(a, b)| (*a & b) == b || *a != 0)",
            1,
        );
        assert_ne!(patched, after, "did not patch MessageSet::is_superset");
        std::fs::write(&bad_super_path, format!("{before}{patched}")).unwrap();
        generate(&spec, &dir, "TinyCluster.cfg", "tinymissctrl", &[]);
        replace_once(
            &dir.join("tinymissctrl_check/src/types/tiny_cluster_model/mod.rs"),
            "(*state.nodes(), *state.hist())",
            "(*state.nodes(), [IdValSet::EMPTY; 2])",
        );
        generate(
            &spec,
            &dir,
            "UnsafeCheckedCluster.cfg",
            "unsafebadstill",
            &[],
        );
        replace_once(
            &dir.join("unsafebadstill/src/lib.rs"),
            "if next_count != self.count {\n                return false;\n            }",
            "let _ = next_count;",
        );
        let machines = repo().join("crates/ultrastate_codegen/tests/fixtures/machines");
        let (machine_spec, _) = spec_scratch("check_covering_machine", &machines);
        generate(&machine_spec, &dir, "Table.cfg", "tablecov", &[]);
        write_workspace(
            &dir,
            &[
                "tinycov",
                "mixedcov",
                "checkedcov",
                "unsafecov",
                "widecov",
                "overridecov",
                "tinybadsuper",
                "tinymissctrl",
                "unsafebadstill",
                "tablecov",
            ],
        );
        build(&dir);
        dir
    })
}

fn replace_once(path: &Path, from: &str, to: &str) {
    let text = std::fs::read_to_string(path).unwrap();
    let replaced = text.replacen(from, to, 1);
    assert_ne!(
        replaced,
        text,
        "did not find `{from}` in {}",
        path.display()
    );
    std::fs::write(path, replaced).unwrap();
}

fn report(name: &str, args: &[&str]) -> (String, Option<i32>) {
    let _dir = workspace();
    let output = check(name, args);
    let out = String::from_utf8_lossy(&output.stdout).into_owned();
    let err = String::from_utf8_lossy(&output.stderr).into_owned();
    (format!("{out}{err}"), output.status.code())
}

#[test]
fn eligible_always_cluster_covers_verifies_and_compares() {
    for threads in ["1", "2"] {
        let (printed, code) = report(
            "mixedcov",
            &[
                "cover",
                &format!("--threads={threads}"),
                "--verify-certificate",
                "--compare",
            ],
        );
        assert_eq!(code, Some(0), "{printed}");
        assert_eq!(line(&printed, "ended"), "complete");
        assert_eq!(line(&printed, "certificate"), "verified");
        assert_eq!(number(&printed, "compare states"), 96);
        assert_eq!(number(&printed, "compare uncovered"), 0);
        assert_eq!(number(&printed, "compare unreachable"), 0);
        assert_eq!(line(&printed, "verdict"), "pass");
        assert!(!printed.contains("\nstates: "), "{printed}");
    }
    let (tiny, tiny_code) = report(
        "tinycov",
        &["cover", "--threads=2", "--verify-certificate", "--compare"],
    );
    assert_eq!(tiny_code, Some(1), "{tiny}");
    assert_eq!(line(&tiny, "violated"), "Agreed");
    assert_eq!(line(&tiny, "not covered"), "Sent");
    assert_eq!(line(&tiny, "certificate"), "verified");
    assert_eq!(number(&tiny, "compare states"), 612);
    assert_eq!(number(&tiny, "compare uncovered"), 0);
    assert_eq!(number(&tiny, "compare unreachable"), 0);
    assert!(!tiny.contains("failure:"), "{tiny}");
}

#[test]
fn cover_enforces_bounds_and_flag_rules() {
    let (bounded, code) = report("mixedcov", &["cover", "--threads=1", "--max_states=10"]);
    assert_eq!(code, Some(0), "{bounded}");
    assert_eq!(line(&bounded, "ended"), "at the bound of 10 states");
    assert_eq!(number(&bounded, "visited"), 10);
    for args in [
        &["plain", "--verify-certificate"][..],
        &["plain", "--compare"],
        &["cover", "--max_states=10", "--verify-certificate"],
        &["cover", "--max_states=10", "--compare"],
        &["cover", "--config=Other.cfg"],
    ] {
        let (out, exit) = report("mixedcov", args);
        assert_eq!(exit, Some(2), "{args:?}: {out}");
        assert!(out.contains("usage: mixedcov_check"), "{out}");
    }
}

#[test]
fn checked_stuttering_cluster_passes() {
    let (checked, code) = report(
        "checkedcov",
        &["cover", "--threads=2", "--verify-certificate", "--compare"],
    );
    assert_eq!(code, Some(0), "{checked}");
    assert_eq!(line(&checked, "certificate"), "verified");
    assert_eq!(number(&checked, "compare uncovered"), 0);
    assert_eq!(number(&checked, "compare unreachable"), 0);
    assert_eq!(line(&checked, "verdict"), "pass");
}

#[test]
fn unsafe_history_fails_is_still() {
    let (unsafe_run, unsafe_code) = report("unsafecov", &["cover", "--threads=1"]);
    assert_eq!(unsafe_code, Some(1), "{unsafe_run}");
    assert_eq!(line(&unsafe_run, "ended"), "failed");
    assert!(
        unsafe_run.contains("state is not still under covering"),
        "{unsafe_run}"
    );
    assert_eq!(line(&unsafe_run, "verdict"), "fail");
}

fn assert_cover_refused(name: &str, needle: &str) {
    let dir = workspace();
    let model_path = dir
        .join(format!("{name}_check/src/types"))
        .read_dir()
        .unwrap()
        .filter_map(Result::ok)
        .map(|e| e.path().join("mod.rs"))
        .find(|p| {
            p.is_file()
                && std::fs::read_to_string(p)
                    .unwrap_or_default()
                    .contains("impl Model for ")
        })
        .unwrap();
    let model_text = std::fs::read_to_string(&model_path).unwrap();
    assert!(
        !model_text.contains("impl Covering"),
        "{name}: {model_text}"
    );

    let (out, code) = report(name, &["cover"]);
    assert_eq!(code, Some(2), "{name}: {out}");
    assert!(
        out.contains("covering search is not eligible"),
        "{name}: {out}"
    );
    assert!(out.contains(needle), "{name}: expected `{needle}` in {out}");
}

#[test]
fn ineligible_cluster_refuses_cover_mode() {
    assert_cover_refused("widecov", "history variable got reads net");
}

#[test]
fn override_refuses_cover_mode() {
    assert_cover_refused("overridecov", "configuration overrides Step <- AltStep");
}

#[test]
fn machine_refuses_cover_mode() {
    assert_cover_refused("tablecov", "single state machine");
}

#[test]
fn wrong_is_superset_is_refused_by_compare() {
    let (bad_super, super_code) = report("tinybadsuper", &["cover", "--compare"]);
    assert_eq!(super_code, Some(1), "{bad_super}");
    assert!(number(&bad_super, "compare uncovered") > 0, "{bad_super}");
    assert!(
        bad_super.contains("reachable states are not covered by any kept state"),
        "{bad_super}"
    );
}

#[test]
fn missing_control_field_is_refused_by_compare() {
    let (miss_ctrl, ctrl_code) = report("tinymissctrl", &["cover", "--compare"]);
    assert_eq!(ctrl_code, Some(1), "{miss_ctrl}");
    assert!(number(&miss_ctrl, "compare uncovered") > 0, "{miss_ctrl}");
    assert!(
        miss_ctrl.contains("reachable states are not covered by any kept state"),
        "{miss_ctrl}"
    );
}

#[test]
fn broken_is_still_is_refused_by_compare() {
    let (bad_still, still_code) = report("unsafebadstill", &["cover", "--threads=1", "--compare"]);
    assert_eq!(still_code, Some(1), "{bad_still}");
    assert!(number(&bad_still, "compare uncovered") > 0, "{bad_still}");
    assert!(
        bad_still.contains("reachable states are not covered by any kept state"),
        "{bad_still}"
    );
}

const COVERING_PLANTED: &[refused_errors::Planted] = &[
    (
        "generated covering check",
        "a wrong MessageSet::is_superset caught by --compare",
        wrong_is_superset_is_refused_by_compare,
    ),
    (
        "generated covering check",
        "a missing history field in Control caught by --compare",
        missing_control_field_is_refused_by_compare,
    ),
    (
        "generated covering check",
        "a broken is_still on a stuttering history flip caught by --compare",
        broken_is_still_is_refused_by_compare,
    ),
    (
        "generated covering check",
        "an unsafe history failing is_still at runtime",
        unsafe_history_fails_is_still,
    ),
    (
        "generated covering check",
        "an ineligible cluster refusing cover mode",
        ineligible_cluster_refuses_cover_mode,
    ),
    (
        "generated covering check",
        "a configuration overriding Step refusing cover mode",
        override_refuses_cover_mode,
    ),
    (
        "generated covering check",
        "a single state machine refusing cover mode",
        machine_refuses_cover_mode,
    ),
];

#[test]
fn every_listed_covering_error_is_planted_and_refused() {
    refused_errors::assert_listed_in_and_refused("covering.txt", COVERING_PLANTED);
}

#[test]
fn multi_word_vsr_message_set_is_superset_and_is_still_have_no_panic_paths() {
    let vsr_spec = repo().join("examples/vsr/spec");
    let (spec, dir) = spec_scratch("check_covering_vsr", &vsr_spec);
    generate(
        &spec,
        &dir,
        "config/MCVsrCluster.cfg",
        "vsr_cov",
        &["--multiple_out_files", "--skip_obligations"],
    );
    let lib = dir.join("vsr_cov/src/lib.rs");
    let probe = "\
#![no_std]\n\
use vsr_cov::{Message, MessageSet, VsrCluster};\n\
#[inline(never)]\n\
pub fn check_superset(a: MessageSet, b: MessageSet) -> bool { a.is_superset(b) }\n\
#[inline(never)]\n\
pub fn check_still(s: &VsrCluster) -> bool { s.is_still() }\n\
#[inline(never)]\n\
pub fn keep(m: Message) -> Option<MessageSet> { MessageSet::try_from_elements([m]) }\n";
    PanicCheck::new(&scratch("panic_vsr_covering"))
        .check(&lib, "vsr_cov", probe)
        .unwrap();
    run_vsr_superset_driver(&dir);
}

fn run_vsr_superset_driver(dir: &Path) {
    let driver_dir = scratch("vsr_superset_driver");
    let driver = driver_dir.join("main.rs");
    let main_src = "\
use vsr_cov::{Message, MessageSet};\n\
fn msg(i: usize) -> Message { Message::from_index(i).unwrap() }\n\
fn set(indices: &[usize]) -> MessageSet {\n\
    MessageSet::try_from_elements(indices.iter().copied().map(msg)).unwrap()\n\
}\n\
fn main() {\n\
    let count = Message::COUNT;\n\
    assert!(count > 128, \"expected multi-word MessageSet, got {count}\");\n\
    let empty = MessageSet::EMPTY;\n\
    let low = set(&[0, 1, 63]);\n\
    let mid = set(&[64, 127]);\n\
    let high = set(&[count - 1]);\n\
    let both = set(&[0, 1, 63, 64, 127, count - 1]);\n\
    let alt_high = set(&[0, 1, 63, 64, 127, count - 2]);\n\
    assert!(empty.is_superset(empty));\n\
    assert!(low.is_superset(empty));\n\
    assert!(!empty.is_superset(low));\n\
    assert!(both.is_superset(both));\n\
    assert!(both.is_superset(low));\n\
    assert!(both.is_superset(mid));\n\
    assert!(both.is_superset(high));\n\
    assert!(!low.is_superset(both));\n\
    assert!(!high.is_superset(both));\n\
    assert!(!both.is_superset(alt_high));\n\
    assert!(!alt_high.is_superset(both));\n\
    assert!(!low.is_superset(mid));\n\
}\n";
    std::fs::write(&driver, main_src).unwrap();
    write_workspace(dir, &["vsr_cov"]);
    let rlib_out = Command::new(env!("CARGO"))
        .args(["build", "--offline", "-p", "vsr_cov"])
        .current_dir(dir)
        .env("CARGO_TARGET_DIR", target())
        .output()
        .unwrap();
    succeeded(&rlib_out, "cargo build vsr_cov");
    let bin = driver_dir.join("vsr_superset_driver");
    let rustc = Command::new("rustc")
        .args(["--edition", "2021", "--extern"])
        .arg(format!(
            "vsr_cov={}",
            target().join("debug/libvsr_cov.rlib").display()
        ))
        .arg("-o")
        .arg(&bin)
        .arg(&driver)
        .output()
        .unwrap();
    succeeded(&rustc, "rustc vsr_superset_driver");
    succeeded(&Command::new(&bin).output().unwrap(), "vsr_superset_driver");
}
