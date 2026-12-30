// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Unit tests for `pack_tuple`, `true_control_code`, and `GeneratedCovering`.

use super::pack_tuple;
use crate::GeneratedCovering;

#[test]
fn pack_tuple_handles_empty_single_flat_and_nested_tuples() {
    assert_eq!(pack_tuple(&[], &[]), ("()".to_owned(), "()".to_owned()));
    assert_eq!(
        pack_tuple(&["bool".to_owned()], &["state.a()".to_owned()]),
        ("bool".to_owned(), "state.a()".to_owned())
    );
    let types: Vec<String> = (0..13).map(|i| format!("T{i}")).collect();
    let exprs: Vec<String> = (0..13).map(|i| format!("e{i}")).collect();
    let (ty, expr) = pack_tuple(&types, &exprs);
    assert!(ty.starts_with("(T0, (T1, "), "{ty}");
    assert!(expr.starts_with("(e0, (e1, "), "{expr}");
}

#[test]
fn generated_covering_getters_expose_metadata() {
    let cov = GeneratedCovering::new(
        "net".to_owned(),
        vec!["Safe".to_owned()],
        vec!["NetBound".to_owned()],
        Some("is_still".to_owned()),
    );
    assert_eq!(cov.net_field(), "net");
    assert_eq!(cov.preserved(), ["Safe"]);
    assert_eq!(cov.not_covered(), ["NetBound"]);
    assert_eq!(cov.still_method(), Some("is_still"));
}
