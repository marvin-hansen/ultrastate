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
fn test_a_string_written_twice_is_one_constructor() {
    let case = cell("declare_twice").with(
        r#"Role == {"idle", "busy"}"#,
        r#"Role == {"idle", "busy", "idle"}"#,
    );
    assert!(case.spec().contains("Inductive Role := Idle | Busy.\n"));
}

#[test]
fn test_a_message_that_holds_a_subset_uses_a_table() {
    let case = cell("declare_message_set")
        .with(
            r#"\cup [tag : {"Pong"}, to : Server, from : Server]"#,
            r#"\cup [tag : {"Pong"}, to : Server, from : SUBSET Server]"#,
        )
        .with("from |-> e.to]", "from |-> {e.to}]")
        .with("{e.from}]", "e.from]");
    let spec = case.spec();
    assert!(
        spec.contains("From UltraState Require Export Tables.\n"),
        "{spec}"
    );
    assert!(
        spec.contains("| Pong (to : Z) (from : list bool).\n"),
        "{spec}"
    );
    assert!(spec.contains("tabulate 0 (N - 1)"), "{spec}");
    assert!(spec.contains("is_table 0 (N - 1) a2"), "{spec}");
    assert!(spec.contains("look false 0 e_from"), "{spec}");
}

#[test]
fn test_a_message_that_holds_a_function_uses_a_table() {
    let case = cell("declare_message_fun")
        .with(
            r#"\cup [tag : {"Pong"}, to : Server, from : Server]"#,
            r#"\cup [tag : {"Pong"}, to : Server, from : [Server -> Term]]"#,
        )
        .with("from |-> e.to]", "from |-> [x \\in Server |-> e.to]]")
        .with("{e.from}]", "{e.from[0]}]");
    let spec = case.spec();
    assert!(
        spec.contains("From UltraState Require Export Tables.\n"),
        "{spec}"
    );
    assert!(
        spec.contains("| Pong (to : Z) (from : list Z).\n"),
        "{spec}"
    );
    assert!(spec.contains("tabulate 0 (N - 1)"), "{spec}");
    assert!(spec.contains("is_table 0 (N - 1) a2"), "{spec}");
    assert!(
        spec.contains("forall x, In x a2 -> 0 <= x <= Max"),
        "{spec}"
    );
    assert!(spec.contains("look 0 0 e_from 0"), "{spec}");
}

#[test]
fn test_a_message_with_a_nested_or_non_range_table_is_refused() {
    for (name, field_ty) in [
        ("declare_msg_nested_fun", "[Server -> [Server -> Term]]"),
        ("declare_msg_nested_set", "[Server -> SUBSET Server]"),
        ("declare_msg_prod_set", "(SUBSET Server) \\X Server"),
        ("declare_msg_nat_fun", "[Nat -> Term]"),
    ] {
        let case = cell(name).with(
            r#"\cup [tag : {"Pong"}, to : Server, from : Server]"#,
            &format!(r#"\cup [tag : {{"Pong"}}, to : Server, from : {field_ty}]"#),
        );
        let what = case.refused_at(r#"\cup [tag : {"Pong"}"#);
        assert_eq!(
            what,
            "a message with a field that holds a function or a set inside another value, or on no range"
        );
    }
}

#[test]
fn test_a_local_event_may_hold_two_sets() {
    let case = cell("declare_event_sets").with(
        "q : SUBSET Server, d : Term]",
        "q : SUBSET Server, d : Term, s : SUBSET Server]",
    );
    let spec = case.spec();
    assert!(
        spec.contains("| Pick (q : Z -> bool) (d : Z) (s : Z -> bool)\n"),
        "{spec}"
    );
    let domain = "  | Pick a1 a2 a3 => SubsetOf (members N) a1 /\\ 0 <= a2 <= Max /\\ SubsetOf (members N) a3\n";
    assert!(spec.contains(domain), "{spec}");
}
