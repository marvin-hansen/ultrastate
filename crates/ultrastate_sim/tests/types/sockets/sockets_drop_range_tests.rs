// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Tests for [`Sockets::drop_range`], peer-range cuts, and freed-slot UDP
//! delivery guards.

use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use ultrastate_sim::{Chooser, Digest, Digester, NetConfig, NetError, Sockets};

fn addr(port: u16) -> SocketAddr {
    SocketAddr::new(IpAddr::V4(Ipv4Addr::new(10, 0, 0, 1)), port)
}

#[test]
fn drop_range_resets_slot_marks_and_clamps_end() {
    let mut sockets = Sockets::new(NetConfig::BASE.with_sockets_max(6).with_rx_buf_bytes(128));
    let mut chooser = Chooser::seeded(7);
    sockets.listen(1, addr(9000), false).unwrap();
    assert_eq!(
        sockets.connect(5, addr(9000), 0, &mut chooser),
        Err(NetError::WouldBlock)
    );
    sockets.accept(1, 2).unwrap();
    sockets.end_sends(2, true);
    assert_eq!(sockets.send(2, b"hi", 0, &mut chooser).unwrap().bytes(), 2);
    assert_eq!(
        sockets.send(5, b"queued", 0, &mut chooser).unwrap().bytes(),
        6
    );
    sockets.drop_range(1..99);
    let mut rx = [0u8; 8];
    assert_eq!(
        sockets.recv(5, &mut rx, 0, &mut chooser),
        Err(NetError::BrokenPipe)
    );
    assert_eq!(sockets.packet_marks_ahead(2), (false, false, 0));
    assert!(sockets.close(5).is_ok());

    let fresh = Sockets::new(NetConfig::BASE.with_sockets_max(6).with_rx_buf_bytes(128));
    let digest = |s: &Sockets| {
        let mut d = Digester::new();
        s.digest(&mut d);
        d.digest()
    };
    assert_eq!(digest(&sockets), digest(&fresh));
}

#[test]
fn udp_send_drops_when_target_slot_is_freed() {
    let mut sockets = Sockets::new(NetConfig::BASE.with_sockets_max(4).with_rx_buf_bytes(128));
    let mut chooser = Chooser::seeded(3);
    sockets.bind_udp(0, addr(8000)).unwrap();
    sockets.connect_udp(1, addr(8000)).unwrap();
    sockets.drop_range(0..1);
    let digest = |s: &Sockets| {
        let mut d = Digester::new();
        s.digest(&mut d);
        d.digest()
    };
    let before = digest(&sockets);
    assert_eq!(sockets.udp_send(1, b"late", 0, &mut chooser).unwrap(), 4);
    assert_eq!(digest(&sockets), before);
}

#[test]
fn peer_range_cuts_block_acceptor_to_initiator_and_clear_for_range() {
    let mut sockets = Sockets::new(
        NetConfig::BASE
            .with_sockets_max(4)
            .with_rx_buf_bytes(128)
            .with_max_cuts(2),
    );
    let mut chooser = Chooser::seeded(5);
    sockets.listen(0, addr(7000), false).unwrap();
    assert_eq!(
        sockets.connect(2, addr(7000), 0, &mut chooser),
        Err(NetError::WouldBlock)
    );
    sockets.accept(0, 1).unwrap();
    sockets.cut_silent_between(0..2, addr(7001), 2..4).unwrap();
    assert_eq!(
        sockets.send(1, b"blocked", 0, &mut chooser),
        Err(NetError::WouldBlock)
    );
    // Reverse direction (2 -> 1) continues flowing.
    assert_eq!(sockets.send(2, b"ok", 0, &mut chooser).unwrap().bytes(), 2);
    let mut rx = [0u8; 8];
    assert_eq!(sockets.recv(1, &mut rx, 0, &mut chooser).unwrap(), 2);
    assert_eq!(&rx[..2], b"ok");
    sockets.clear_cuts_for(0..2);
    assert_eq!(
        sockets.send(1, b"free", 0, &mut chooser).unwrap().bytes(),
        4
    );
    assert_eq!(sockets.recv(2, &mut rx, 0, &mut chooser).unwrap(), 4);
    assert_eq!(&rx[..4], b"free");

    sockets.cut_reset_between(0..2, addr(7001), 2..4).unwrap();
    assert_eq!(
        sockets.send(1, b"x", 0, &mut chooser),
        Err(NetError::ConnectionReset)
    );
}

#[test]
fn cut_reset_between_ignores_non_open_and_unmatched_and_clear_for_range_is_exact() {
    let mut sockets = Sockets::new(
        NetConfig::BASE
            .with_sockets_max(8)
            .with_rx_buf_bytes(64)
            .with_max_cuts(4),
    );
    let mut chooser = Chooser::seeded(9);
    let target = addr(7100);
    // Unmatched open stream (0 <-> 1) and a UdpBound socket at `target`.
    sockets.listen(0, addr(7101), false).unwrap();
    let _c = sockets.connect(2, addr(7101), 0, &mut chooser);
    sockets.accept(0, 1).unwrap();
    sockets.bind_udp(3, target).unwrap();
    sockets.cut_reset_between(1..4, target, 6..8).unwrap();
    // Neither stream 1 nor UdpBound socket 3 should have been reset.
    assert_eq!(sockets.send(1, b"ok", 0, &mut chooser).unwrap().bytes(), 2);
    assert_eq!(sockets.udp_send(3, b"u", 0, &mut chooser).unwrap(), 1);
    sockets.heal();

    // Test exact matching in `clear_for_range`: src/dst boundaries and skipping non-matches.
    let target2 = addr(7102);
    sockets.cut_silent_between(0..1, target2, 4..5).unwrap();
    sockets.cut_silent_between(0..2, target2, 6..7).unwrap();
    sockets.cut_silent_between(2..3, target2, 4..6).unwrap();
    sockets.clear_cuts_for(0..2);
    // Only 0..2 removed; 0..1 (matches start, not end) and 2..3 (peer 4..6) remain.
    sockets.bind_udp(4, target2).unwrap();
    sockets.connect_udp(0, target2).unwrap();
    sockets.connect_udp(2, target2).unwrap();
    assert_eq!(sockets.udp_send(0, b"d", 0, &mut chooser).unwrap(), 1);
    let mut rx = [0u8; 4];
    assert_eq!(sockets.udp_recv(4, &mut rx, 0), Err(NetError::WouldBlock));
    assert_eq!(sockets.udp_send(2, b"d", 0, &mut chooser).unwrap(), 1);
    assert_eq!(sockets.udp_recv(4, &mut rx, 0), Err(NetError::WouldBlock));
    // Now clear by matching peer_range (4..6), leaving 0..1 untouched.
    sockets.clear_cuts_for(4..6);
    assert_eq!(sockets.udp_send(2, b"ok", 0, &mut chooser).unwrap(), 2);
    assert_eq!(sockets.udp_recv(4, &mut rx, 0), Ok(2));
    assert_eq!(sockets.udp_send(0, b"d", 0, &mut chooser).unwrap(), 1);
    assert_eq!(sockets.udp_recv(4, &mut rx, 0), Err(NetError::WouldBlock));
}
