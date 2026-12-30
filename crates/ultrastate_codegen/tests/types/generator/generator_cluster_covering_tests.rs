// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Unit tests for `still_method_name` collision handling.

use super::still_method_name;
use crate::RustType;

#[test]
fn still_method_name_avoids_fields_and_claims() {
    assert_eq!(still_method_name(&[], &[]), "is_still");
    let fields = vec![("is_still".to_owned(), RustType::Bool, "isStill".to_owned())];
    assert_eq!(still_method_name(&fields, &[]), "is_still_value");
    let claims = vec!["IsStillValue".to_owned()];
    assert_eq!(still_method_name(&fields, &claims), "is_still_value_value");
}
