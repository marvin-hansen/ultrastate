// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use crate::utils_tests::Example;

fn lemmas(paths: &[String], attempt: &str) -> usize {
    paths
        .iter()
        .filter(|path| path.starts_with(attempt))
        .count()
}

#[test]
fn test_a_lemma_per_conjunct_and_kind() {
    let paths = Example::new("lemma_count").paths();
    let inv_count = paths.iter().filter(|path| path.starts_with("inv/")).count();
    // 7 conjuncts, 3 event kinds in Counter (Tick, Tell, Full), 2 properties (HeardOfFull, FullIsFull).
    assert_eq!(inv_count, 7);
    assert_eq!(lemmas(&paths, "attempt1/"), 30);
    assert_eq!(lemmas(&paths, "attempt2/"), 21);
}

#[test]
fn test_the_attempts_differ_in_what_they_assume() {
    let example = Example::new("lemma_attempts");
    let first = example.text("attempt1/L_Inv_2_Tick.v");
    let second = example.text("attempt2/L_Inv_2_Tick.v");
    assert!(
        first.contains("TypeOK_nodes st -> TypeOK_net st"),
        "{first}"
    );
    assert!(first.contains("Inv_2 st ->"), "{first}");
    assert!(!first.contains("Invariant"), "{first}");
    assert!(second.contains("Invariant st ->"), "{second}");
    for text in [&first, &second] {
        assert!(text.contains("-> Inv_2 st'."), "{text}");
    }
}

#[test]
fn test_a_file_by_hand_replaces_the_attempts() {
    let example = Example::new("lemma_by_hand").file("hand/L_Inv_2_Tick.v", "");
    let paths = example.paths();
    let inv_count = paths.iter().filter(|path| path.starts_with("inv/")).count();
    assert!(!paths.iter().any(|path| path.ends_with("L_Inv_2_Tick.v")));
    assert_eq!(lemmas(&paths, "attempt2/"), inv_count * 3 - 1);
    assert!(example.text("Safety.v").contains("L_Inv_2_Tick"));
}

#[test]
fn test_a_file_by_hand_that_proves_no_lemma_is_refused() {
    let refusal = Example::new("lemma_unknown")
        .file("hand/L_Gone_1_Tick.v", "")
        .refusal();
    assert!(
        refusal.contains("hand/L_Gone_1_Tick.v, the name of no lemma"),
        "{refusal}"
    );
}

#[test]
fn test_another_file_in_hand_is_refused() {
    let refusal = Example::new("lemma_other")
        .file("hand/notes.txt", "")
        .refusal();
    assert!(
        refusal.contains("notes.txt, which is no file of a lemma"),
        "{refusal}"
    );
}
