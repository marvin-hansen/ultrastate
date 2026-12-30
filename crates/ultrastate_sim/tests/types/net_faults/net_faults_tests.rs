// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Defaults, builders, and getters for [`NetFaults`].

use ultrastate_sim::NetFaults;

#[test]
fn none_and_each_rate_is_set_and_read() {
    assert_eq!(NetFaults::NONE, NetFaults::default());
    let f = NetFaults::NONE
        .with_connect_refused(11)
        .with_reset(22)
        .with_short_send(33)
        .with_partial_recv(44)
        .with_bit_flip(55)
        .with_udp_drop(66);
    assert_eq!(
        [
            f.connect_refused(),
            f.reset(),
            f.short_send(),
            f.partial_recv(),
            f.bit_flip(),
            f.udp_drop(),
        ],
        [11, 22, 33, 44, 55, 66]
    );
    assert_eq!(NetFaults::NONE.connect_refused(), 0);
    assert_eq!(NetFaults::NONE.reset(), 0);
    assert_eq!(NetFaults::NONE.short_send(), 0);
    assert_eq!(NetFaults::NONE.partial_recv(), 0);
    assert_eq!(NetFaults::NONE.bit_flip(), 0);
    assert_eq!(NetFaults::NONE.udp_drop(), 0);
}
