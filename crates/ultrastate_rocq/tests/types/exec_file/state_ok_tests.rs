// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use ultrastate_rocq::Translation;

use crate::utils_tests::{copied_counter, counter_rocq, replace_in, scratch, timers_rocq};

#[test]
fn test_state_x_ok_follows_state_field_order_with_in_for_sets() {
    let exec = Translation::read(&counter_rocq()).unwrap().exec().unwrap();
    let expected = "\
Definition StateXOK (sx : StateX) : Prop :=
  (forall q, Server q -> NodeOK (nodesX sx q)) /\\
  (forall x, In x (netX sx) -> MessageOK x) /\\
  (forall x, In x (fullX sx) -> Server x).";
    assert!(exec.contains(expected), "{exec}");
}

#[test]
fn test_state_x_ok_for_single_machine() {
    let exec = Translation::read(&timers_rocq()).unwrap().exec().unwrap();
    assert!(
        exec.contains("Definition StateXOK (sx : StateX) : Prop := NodeOK (tableX sx)."),
        "{exec}"
    );
}

#[test]
fn test_translation_without_invariant_still_emits_state_x_ok_and_no_lemmas() {
    let with_inv = Translation::read(&counter_rocq()).unwrap().spec().unwrap();
    let rocq = copied_counter(&scratch("state_ok_no_inv"));
    replace_in(&rocq.join("proof.txt"), "invariant Inv\n", "");
    std::fs::remove_dir_all(rocq.join("hand")).unwrap();
    let translation = Translation::read(&rocq).unwrap();
    let files = translation.files().unwrap();
    let names: Vec<&str> = files.iter().map(|f| f.path().to_str().unwrap()).collect();
    assert_eq!(names, ["Spec.v", "Exec.v"]);
    assert_eq!(files[0].text(), with_inv);
    assert!(
        files[1]
            .text()
            .contains("Definition StateXOK (sx : StateX) : Prop :="),
        "{}",
        files[1].text()
    );
}

#[test]
fn test_missing_type_ok_conjunct_is_refused() {
    let rocq = copied_counter(&scratch("state_ok_missing"));
    let module = rocq.parent().unwrap().join("spec/CounterCluster.tla");
    replace_in(&module, "          /\\ full \\subseteq Server\n", "");
    let error = Translation::read(&rocq).unwrap_err().to_string();
    assert!(error.contains("full"), "{error}");
    assert!(error.contains("TypeOK"), "{error}");
}
