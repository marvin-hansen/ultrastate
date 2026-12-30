// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Defaults, builders, and getters for [`PacketFaults`].

use ultrastate_sim::PacketFaults;

#[test]
fn none_and_each_rate_is_set_and_read() {
    assert_eq!(PacketFaults::NONE, PacketFaults::default());
    let f = PacketFaults::NONE
        .with_loss(11)
        .with_duplicate(22)
        .with_reorder(33)
        .with_delay(44, 555);
    assert_eq!(f.loss(), 11);
    assert_eq!(f.duplicate(), 22);
    assert_eq!(f.reorder(), 33);
    assert_eq!(f.delay(), 44);
    assert_eq!(f.delay_max_ns(), 555);
}
