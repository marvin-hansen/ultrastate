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

#[test]
fn test_choose_let_filter_image_and_index_safety() {
    let case = Case::cell("same_expr_forms")
        .adding(
            "ChooseBad == (CHOOSE x \\in 0..nodes[0].term : x = 0) = 0\n\
             LetSafe == \\A p \\in Server : LET t == nodes[p].term IN t = 0 /\\ t <= Max\n\
             LetBadVal == LET t == nodes[0].term IN t = 0 /\\ t <= Max\n\
             LetBadBody == \\A p \\in Server : LET t == nodes[p].term IN t = 0 /\\ t = nodes[0].term\n\
             FilterBadBase == \\E x \\in {p \\in 0..nodes[0].term : TRUE} : x = 0\n\
             FilterBadCond == \\E x \\in {p \\in Server : nodes[0].term = 0} : x = 0\n\
             ImageSafe == \\A q \\in Server : nodes[q].term = 0 /\\ \\E x \\in {p : p \\in Server} : x = 0\n\
             ImageBadDom == \\E x \\in {p : p \\in 0..nodes[0].term} : x = 0\n\
             ImageBadBody == \\E x \\in {nodes[0].term : p \\in Server} : x = 0\n\
             NonVarIdxBad == \\A p \\in Server : nodes[p].count[nodes[0].term] = 0",
        )
        .property("ChooseBad")
        .property("LetSafe")
        .property("LetBadVal")
        .property("LetBadBody")
        .property("FilterBadBase")
        .property("FilterBadCond")
        .property("ImageSafe")
        .property("ImageBadDom")
        .property("ImageBadBody")
        .property("NonVarIdxBad");
    let exec = case.exec();
    for safe in ["LetSafe", "ImageSafe"] {
        assert!(
            exec.contains(&format!("Theorem {safe}_same :")),
            "{safe}\n{exec}"
        );
    }
    for unsafe_prop in [
        "ChooseBad",
        "LetBadVal",
        "LetBadBody",
        "FilterBadBase",
        "FilterBadCond",
        "ImageBadDom",
        "ImageBadBody",
        "NonVarIdxBad",
    ] {
        assert!(
            !exec.contains(&format!("Theorem {unsafe_prop}_same :")),
            "{unsafe_prop}\n{exec}"
        );
    }
}

#[test]
fn test_sequence_of_filter_and_image_sets_safety() {
    let case = Case::cell("same_seq_filter_image")
        .with(
            "EXTENDS Integers, FiniteSets",
            "EXTENDS Integers, FiniteSets, Sequences",
        )
        .adding(
            "SeqSafe == \\A p \\in Server : Len([x \\in 1..Max |-> nodes[p].term]) = 0\n\
             SeqBadBound == Len([x \\in 1..nodes[0].term |-> 0]) = 0\n\
             SeqBadBody == Len([x \\in 1..Max |-> nodes[0].term]) = 0\n\
             FilterSubBadBase == Cardinality({p \\in (Server \\cap (0..nodes[0].term)) : TRUE}) = 0\n\
             FilterSubBadCond == Cardinality({p \\in Server : nodes[0].term = 0}) = 0\n\
             ImageSubSafe == \\A q \\in Server : nodes[q].term = 0 /\\ (Cardinality(Server \\cap {p : p \\in Server}) = 0)\n\
             ImageSubBadDom == Cardinality(Server \\cap {p : p \\in 0..nodes[0].term}) = 0\n\
             ImageSubBadBody == Cardinality(Server \\cap {nodes[0].term : p \\in Server}) = 0",
        )
        .property("SeqSafe")
        .property("SeqBadBound")
        .property("SeqBadBody")
        .property("FilterSubBadBase")
        .property("FilterSubBadCond")
        .property("ImageSubSafe")
        .property("ImageSubBadDom")
        .property("ImageSubBadBody");
    let exec = case.exec();
    for safe in ["SeqSafe", "ImageSubSafe"] {
        assert!(
            exec.contains(&format!("Theorem {safe}_same :")),
            "{safe}\n{exec}"
        );
    }
    for unsafe_prop in [
        "SeqBadBound",
        "SeqBadBody",
        "FilterSubBadBase",
        "FilterSubBadCond",
        "ImageSubBadDom",
        "ImageSubBadBody",
    ] {
        assert!(
            !exec.contains(&format!("Theorem {unsafe_prop}_same :")),
            "{unsafe_prop}\n{exec}"
        );
    }
}

#[test]
fn test_under_indexed_two_dimensional_state_var_is_omitted() {
    let case = Case::cell("same_under_indexed")
        .with(
            "VARIABLES nodes, net, grown, last",
            "VARIABLES nodes, net, grown, last, grid",
        )
        .with("vars == <<nodes, net, grown, last>>", "vars == <<nodes, net, grown, last, grid>>")
        .with(
            "/\\ last \\in [Server -> Term]",
            "/\\ last \\in [Server -> Term]\n          /\\ grid \\in [Server -> [Term -> Term]]",
        )
        .with(
            "/\\ last = [p \\in Server |-> 0]",
            "/\\ last = [p \\in Server |-> 0]\n        /\\ grid = [p \\in Server |-> [t \\in Term |-> 0]]",
        )
        .with(
            "/\\ last' = [last EXCEPT ![p] = r.node.term]",
            "/\\ last' = [last EXCEPT ![p] = r.node.term]\n      /\\ grid' = grid",
        )
        .adding("UnderIndexed == \\A p \\in Server : grid[p] = grid[p]")
        .property("UnderIndexed");
    let exec = case.exec();
    assert!(!exec.contains("Theorem UnderIndexed_same :"), "{exec}");
}

#[test]
fn test_in_filter_and_image_safety() {
    let case = Case::cell("same_in_filter_image")
        .adding(
            "InSafe == \\A p \\in Server : nodes[p].term \\in Term\n\
             InBadElem == nodes[0].term \\in Term\n\
             InBadSet == 0 \\in (0..nodes[0].term)\n\
             FilterSafe == Cardinality({p \\in Server : nodes[p].term = 0}) = 0\n\
             ImageBindSafe == 0 \\in {nodes[p].term : p \\in Server}",
        )
        .property("InSafe")
        .property("InBadElem")
        .property("InBadSet")
        .property("FilterSafe")
        .property("ImageBindSafe");
    let exec = case.exec();
    for safe in ["InSafe", "FilterSafe", "ImageBindSafe"] {
        assert!(
            exec.contains(&format!("Theorem {safe}_same :")),
            "{safe}\n{exec}"
        );
    }
    for unsafe_prop in ["InBadElem", "InBadSet"] {
        assert!(
            !exec.contains(&format!("Theorem {unsafe_prop}_same :")),
            "{unsafe_prop}\n{exec}"
        );
    }
}

#[test]
fn test_match_safety() {
    let case = Case::cell("same_match")
        .with(
            "VARIABLES nodes, net, grown, last",
            "VARIABLES nodes, net, grown, last, last_msg",
        )
        .with(
            "vars == <<nodes, net, grown, last>>",
            "vars == <<nodes, net, grown, last, last_msg>>",
        )
        .with(
            "/\\ last \\in [Server -> Term]",
            "/\\ last \\in [Server -> Term]\n          /\\ last_msg \\in Message",
        )
        .with(
            "/\\ last = [p \\in Server |-> 0]",
            "/\\ last = [p \\in Server |-> 0]\n        /\\ last_msg = [tag |-> \"Ping\", to |-> 0, term |-> 0]",
        )
        .with(
            "/\\ last' = [last EXCEPT ![p] = r.node.term]",
            "/\\ last' = [last EXCEPT ![p] = r.node.term]\n      /\\ last_msg' = last_msg",
        )
        .adding(
            "MatchSafeHelper(m) == CASE m.tag = \"Ping\" -> (\\A p \\in Server : nodes[p].term = 0) [] OTHER -> TRUE\n\
             MatchSafe == MatchSafeHelper(last_msg)\n\
             MatchBadArmHelper(m) == CASE m.tag = \"Ping\" -> nodes[0].term = 0 [] OTHER -> TRUE\n\
             MatchBadArm == MatchBadArmHelper(last_msg)\n\
             MatchBadOtherHelper(m) == CASE m.tag = \"Ping\" -> TRUE [] OTHER -> nodes[0].term = 0\n\
             MatchBadOther == MatchBadOtherHelper(last_msg)",
        )
        .property("MatchSafe")
        .property("MatchBadArm")
        .property("MatchBadOther");
    let exec = case.exec();
    assert!(exec.contains("Theorem MatchSafe_same :"), "{exec}");
    for unsafe_prop in ["MatchBadArm", "MatchBadOther"] {
        assert!(
            !exec.contains(&format!("Theorem {unsafe_prop}_same :")),
            "{unsafe_prop}\n{exec}"
        );
    }
}
