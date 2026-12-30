// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Tests for [`End`].

use ultrastate_sim::End;

#[test]
fn other_switches_between_ends() {
    assert_eq!(End::A.other(), End::B);
    assert_eq!(End::B.other(), End::A);
    assert_eq!(End::A.other().other(), End::A);
}
