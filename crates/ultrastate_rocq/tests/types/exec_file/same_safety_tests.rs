// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use crate::utils_tests::Case;

#[test]
fn test_bound_helper_call_is_same_safe_and_constant_index_is_omitted() {
    let case = Case::cell("same_bound_helper")
        .adding(
            "Low(p) == nodes[p].term = 0\n\
             AllLow == \\A p \\in Server : Low(p)\n\
             FixedZero == nodes[0].term = 0",
        )
        .property("AllLow")
        .property("FixedZero");
    let exec = case.exec();
    assert!(exec.contains("Theorem AllLow_same :"), "{exec}");
    assert!(exec.contains("Theorem AllLow_explored :"), "{exec}");
    assert!(!exec.contains("Theorem FixedZero_same :"), "{exec}");
    assert!(
        exec.contains("(* FixedZero_same and FixedZero_explored are omitted:"),
        "{exec}"
    );
}

#[test]
fn test_direct_state_index_via_another_nodes_field_is_omitted() {
    let case = Case::cell("same_indirect")
        .adding("Indirect == \\A p \\in Server : nodes[nodes[p].term].term = 0")
        .property("Indirect");
    let exec = case.exec();
    assert!(!exec.contains("Theorem Indirect_same :"), "{exec}");
    assert!(
        exec.contains("(* Indirect_same and Indirect_explored are omitted:"),
        "{exec}"
    );
}

#[test]
fn test_wider_domain_quantifier_and_helper_are_omitted() {
    let case = Case::cell("same_wider_domain")
        .adding(
            "Low(p) == nodes[p].term = 0\n\
             Wider == \\E q \\in 0..99 : nodes[q].term = 0\n\
             WiderHelper == \\A p \\in Server : \\E q \\in 0..99 : Low(q)",
        )
        .property("Wider")
        .property("WiderHelper");
    let exec = case.exec();
    assert!(!exec.contains("Theorem Wider_same :"), "{exec}");
    assert!(
        exec.contains("(* Wider_same and Wider_explored are omitted:"),
        "{exec}"
    );
    assert!(!exec.contains("Theorem WiderHelper_same :"), "{exec}");
    assert!(
        exec.contains("(* WiderHelper_same and WiderHelper_explored are omitted:"),
        "{exec}"
    );
}

#[test]
fn test_helper_called_with_constant_index_is_omitted() {
    let case = Case::cell("same_helper_const")
        .adding(
            "Low(p) == nodes[p].term = 0\n\
             ZeroLow == Low(0)",
        )
        .property("ZeroLow");
    let exec = case.exec();
    assert!(!exec.contains("Theorem ZeroLow_same :"), "{exec}");
    assert!(
        exec.contains("(* ZeroLow_same and ZeroLow_explored are omitted:"),
        "{exec}"
    );
}

#[test]
fn test_bare_function_state_variable_is_omitted() {
    let case = Case::cell("same_bare_nodes")
        .adding("SameNodes == nodes = nodes")
        .property("SameNodes");
    let exec = case.exec();
    assert!(!exec.contains("Theorem SameNodes_same :"), "{exec}");
    assert!(
        exec.contains("(* SameNodes_same and SameNodes_explored are omitted:"),
        "{exec}"
    );
}
