// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use ultrastate_rocq::Translation;

use crate::utils_tests::{copied_counter, copied_timers, scratch};

#[test]
fn test_still_computed_emits_still_x_and_ok_for_cluster() {
    let rocq = copied_counter(&scratch("still_cluster"));
    std::fs::write(
        rocq.join("core.txt"),
        "# comment\ncrate counter_core\nstill computed\n",
    )
    .unwrap();
    let exec = Translation::read(&rocq).unwrap().exec().unwrap();
    assert!(exec.contains("Definition still_at "), "{exec}");
    assert!(
        exec.contains("Definition stillX (sx : StateX) : bool :="),
        "{exec}"
    );
    assert!(exec.contains("Theorem stillX_ok :"), "{exec}");
}

#[test]
fn test_still_computed_absent_emits_nothing() {
    let rocq = copied_counter(&scratch("still_absent"));
    let exec = Translation::read(&rocq).unwrap().exec().unwrap();
    assert!(!exec.contains("stillX"), "{exec}");
}

#[test]
fn test_still_computed_comment_only_emits_nothing() {
    let rocq = copied_counter(&scratch("still_comment"));
    std::fs::write(rocq.join("core.txt"), "# still computed\n\n").unwrap();
    let exec = Translation::read(&rocq).unwrap().exec().unwrap();
    assert!(!exec.contains("stillX"), "{exec}");
}

#[test]
fn test_still_computed_is_refused_on_single_machine() {
    let rocq = copied_timers(&scratch("still_single"));
    std::fs::write(rocq.join("core.txt"), "still computed\n").unwrap();
    let error = Translation::read(&rocq)
        .unwrap()
        .exec()
        .unwrap_err()
        .to_string();
    assert!(error.contains("single machine"), "{error}");
}
