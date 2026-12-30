// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Defaults, builders, getters, and validation for [`NetConfig`].

use ultrastate_sim::{NetConfig, Sockets};

#[test]
fn base_defaults_and_builders() {
    let base = NetConfig::BASE;
    assert_eq!(NetConfig::default(), base);
    assert_eq!(base.sockets_max(), 16);
    assert_eq!(base.rx_buf_bytes(), 64 * 1024);
    assert_eq!(base.max_routes(), 32);
    assert_eq!(base.max_cuts(), 32);
    assert_eq!(base.placed_faults(), 16);
    assert_eq!(base.packet_marks(), 32);

    let custom = base
        .with_sockets_max(3)
        .with_rx_buf_bytes(128)
        .with_max_routes(4)
        .with_max_cuts(5)
        .with_placed_faults(6)
        .with_packet_marks(7);
    assert_eq!(custom.sockets_max(), 3);
    assert_eq!(custom.rx_buf_bytes(), 128);
    assert_eq!(custom.max_routes(), 4);
    assert_eq!(custom.max_cuts(), 5);
    assert_eq!(custom.placed_faults(), 6);
    assert_eq!(custom.packet_marks(), 7);
    assert_eq!(Sockets::new(custom).config(), custom);
}

#[test]
#[should_panic(expected = "rx_buf_bytes must be positive")]
fn zero_rx_buf_is_refused() {
    let _s = Sockets::new(NetConfig::BASE.with_rx_buf_bytes(0));
}

#[test]
#[should_panic(expected = "overflow")]
fn overflowing_rx_buf_total_is_refused() {
    let _s = Sockets::new(
        NetConfig::BASE
            .with_sockets_max(2)
            .with_rx_buf_bytes(usize::MAX),
    );
}
