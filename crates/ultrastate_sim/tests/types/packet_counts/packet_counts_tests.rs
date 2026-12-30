// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Defaults and live getters for [`PacketCounts`].

use ultrastate_sim::{End, PacketCounts, PacketFaults, PacketLink, PacketSizes};

#[test]
fn default_is_zero_and_live_counts_track_sent_and_received() {
    let z = PacketCounts::default();
    assert_eq!(
        (
            z.sent(),
            z.duplicated(),
            z.lost(),
            z.overrun(),
            z.received(),
            z.held_back(),
            z.delayed(),
            z.places(),
        ),
        (0, 0, 0, 0, 0, 0, 0, [0; 4])
    );

    let mut link = PacketLink::new(1, PacketFaults::NONE, PacketSizes::new(4, 16));
    assert_eq!(link.send(End::A, b"1"), Ok(()));
    assert_eq!(link.send(End::A, b"2"), Ok(()));
    link.turn(10);
    link.turn(100_010);
    let mut buf = [0u8; 16];
    assert_eq!(link.recv(End::B, &mut buf), Some(1));
    assert_eq!(link.recv(End::B, &mut buf), Some(1));
    let c = link.counts();
    assert_eq!((c.sent(), c.received(), c.places()), (2, 2, [4, 0, 0, 0]));
}
