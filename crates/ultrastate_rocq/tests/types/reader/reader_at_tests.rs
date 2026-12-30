// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
use crate::utils_tests::Case;

fn cell(name: &str) -> Case {
    Case::cell(name)
        .adding("Zero == nodes[0].term = 0")
        .property("Zero")
}

#[test]
fn test_an_initial_function_on_another_domain_is_refused() {
    let case = cell("at_init_domain").with(
        r"/\ last = [p \in Server |-> 0]",
        r"/\ last = [p \in 0..7 |-> 0]",
    );
    let what = case.refused_at(r"/\ last = [p \in 0..7 |-> 0]");
    assert_eq!(
        what,
        "a function on another set than TypeOK gives the variable"
    );
}

#[test]
fn test_an_initial_value_of_another_type_is_refused() {
    let case = cell("at_init_type").with(
        r"/\ last = [p \in Server |-> 0]",
        r"/\ last = [p \in Server |-> TRUE]",
    );
    let what = case.refused_at(r"/\ last = [p \in Server |-> TRUE]");
    assert_eq!(
        what,
        "a value of another type than TypeOK gives the variable"
    );
}

#[test]
fn test_an_update_of_another_type_is_refused() {
    let case = cell("at_update_type").with(
        r"/\ last' = [last EXCEPT ![p] = r.node.term]",
        r"/\ last' = [last EXCEPT ![p] = r.node.flag]",
    );
    let what = case.refused_at(r"/\ last' = [last EXCEPT ![p] = r.node.flag]");
    assert_eq!(
        what,
        "a value of another type than TypeOK gives the variable"
    );
}

#[test]
fn test_a_history_of_sets_of_functions_is_refused() {
    let case = cell("at_set_of_functions")
        .with(
            r"/\ grown \in [Server -> SUBSET (Term \X Server)]",
            r"/\ grown \in [Server -> SUBSET [Server -> Term]]",
        )
        .with(r"\cup {<<r.node.term, p>>}", r"\cup {[x \in Server |-> 0]}");
    let what = case.refused_at(r"/\ grown \in [Server -> SUBSET [Server -> Term]]");
    assert_eq!(
        what,
        "a state variable that holds a set of functions or of sets"
    );
}

#[test]
fn test_a_partial_path_except_updates_a_nested_history_variable() {
    let case = cell("at_partial_except")
        .with(
            r"/\ grown \in [Server -> SUBSET (Term \X Server)]",
            r"/\ grown \in [Server -> [0..1 -> SUBSET (Term \X Server)]]",
        )
        .with(
            r"/\ grown = [p \in Server |-> {}]",
            r"/\ grown = [p \in Server |-> [k \in 0..1 |-> {}]]",
        )
        .with(
            r"THEN [grown EXCEPT ![p] = @ \cup {<<r.node.term, p>>}] ELSE grown",
            r"THEN [grown EXCEPT ![p] = [k \in 0..1 |-> grown[p][k] \cup {<<r.node.term, p>>}]] ELSE grown",
        );
    let spec = case.spec();
    assert!(spec.contains("grown st' q q0 x <->"), "{spec}");
    assert!(spec.contains("grown st p q0 x"), "{spec}");
}

#[test]
fn test_at_inside_a_partial_path_except_is_refused() {
    let case = cell("at_partial_except_at")
        .with(
            r"/\ grown \in [Server -> SUBSET (Term \X Server)]",
            r"/\ grown \in [Server -> [0..1 -> SUBSET (Term \X Server)]]",
        )
        .with(
            r"/\ grown = [p \in Server |-> {}]",
            r"/\ grown = [p \in Server |-> [k \in 0..1 |-> {}]]",
        )
        .with(
            r"THEN [grown EXCEPT ![p] = @ \cup {<<r.node.term, p>>}] ELSE grown",
            r"THEN [grown EXCEPT ![p] = [k \in 0..1 |-> @[k] \cup {<<r.node.term, p>>}]] ELSE grown",
        );
    let what = case.refused_at(r"@[k]");
    assert_eq!(what, "a variable that nothing binds here");
}
