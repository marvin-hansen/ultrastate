// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Defaults, builders, and getters for [`PacketSizes`].

use ultrastate_sim::PacketSizes;

#[test]
fn defaults_and_builders_are_read_back() {
    let base = PacketSizes::new(10, 64);
    assert_eq!(base.slots(), 10);
    assert_eq!(base.queue(), 10);
    assert_eq!(base.packet_max(), 64);
    assert_eq!(base.latency_ns(), 100_000);
    assert_eq!(base.reorder_ns(), 1_000_000);

    let custom = base.with_queue(3).with_latency_ns(77).with_reorder_ns(888);
    assert_eq!(custom.queue(), 3);
    assert_eq!(custom.latency_ns(), 77);
    assert_eq!(custom.reorder_ns(), 888);
}
