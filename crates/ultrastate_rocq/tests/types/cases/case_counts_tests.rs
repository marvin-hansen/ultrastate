// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use crate::utils_tests::counter_cases;

#[test]
fn the_counts_name_each_configuration_and_kind_of_case() {
    let counts = counter_cases().counts();
    let names: Vec<&str> = counts.iter().map(|one| one.configuration()).collect();
    assert_eq!(names, ["config/One.cfg", "config/Two.cfg"]);
    let kinds: Vec<&str> = counts[0].compared().iter().map(|(kind, _)| *kind).collect();
    assert_eq!(
        kinds,
        [
            "InitNode",
            "node equality",
            "Init",
            "assumptions",
            "Step",
            "Next",
            "properties"
        ]
    );
    let count = |at: usize, kind: &str| {
        let found = counts[at]
            .compared()
            .iter()
            .find(|(known, _)| *known == kind);
        found.unwrap().1
    };
    assert_eq!((count(0, "InitNode"), count(1, "InitNode")), (1, 2));
    assert_eq!(count(0, "Step"), 18);
    assert_eq!(counts[0].pairs_left_out(), Some(0));
    assert!(count(1, "Step") <= 50);
    assert_eq!(
        counts[1].pairs_left_out(),
        Some(84 - u128::from(count(1, "Step")))
    );
    assert!(count(0, "Next") > 0);
    assert_eq!(count(0, "properties"), 2 * count(0, "Next"));
    assert_eq!(counts[0].undefined(), 0);
}

#[test]
fn the_counts_print_on_one_line() {
    let first = &counter_cases().counts()[0];
    let count = |kind: &str| first.compared().iter().find(|(k, _)| *k == kind).unwrap().1;
    let line = first.to_string();
    assert!(
        line.starts_with("config/One.cfg: InitNode 1, node equality "),
        "{line}"
    );
    let expected_tail = format!(
        ", Step 18, Next {}, properties {}; pairs left out 0; undefined 0",
        count("Next"),
        count("properties")
    );
    assert!(line.ends_with(&expected_tail), "{line}");
}
