// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use ultrastate_rocq::Translation;

use crate::utils_tests::{counter_rocq, timers_rocq};

#[test]
fn test_counter_emits_next_same_and_skips_unbound_index_property() {
    let exec = Translation::read(&counter_rocq()).unwrap().exec().unwrap();
    assert!(exec.contains("Lemma Same_refl :"), "{exec}");
    assert!(exec.contains("Lemma Same_sym :"), "{exec}");
    assert!(exec.contains("Lemma Same_trans :"), "{exec}");
    assert!(exec.contains("Theorem Next_same :"), "{exec}");
    assert!(
        exec.contains("Definition ReachableX (sx : StateX) : Prop :="),
        "{exec}"
    );
    assert!(exec.contains("Lemma reachable_exec :"), "{exec}");
    assert!(exec.contains("Theorem FullIsFull_same :"), "{exec}");
    assert!(exec.contains("Theorem FullIsFull_explored :"), "{exec}");
    assert!(!exec.contains("Theorem HeardOfFull_same :"), "{exec}");
    assert!(!exec.contains("Theorem HeardOfFull_explored :"), "{exec}");
    assert!(
        exec.contains("(* HeardOfFull_same and HeardOfFull_explored are omitted:"),
        "{exec}"
    );
}

#[test]
fn test_single_machine_emits_same_and_explored_for_all_properties() {
    let exec = Translation::read(&timers_rocq()).unwrap().exec().unwrap();
    assert!(exec.contains("Theorem Next_same :"), "{exec}");
    assert!(exec.contains("Theorem FirstIsEarliest_same :"), "{exec}");
    assert!(
        exec.contains("Theorem FirstIsEarliest_explored :"),
        "{exec}"
    );
    assert!(exec.contains("Theorem NoneEarlier_same :"), "{exec}");
    assert!(exec.contains("Theorem NoneEarlier_explored :"), "{exec}");
}
