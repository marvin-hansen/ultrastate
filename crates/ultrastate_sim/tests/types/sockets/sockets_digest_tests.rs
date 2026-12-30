// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Canonical history-free digest tests for [`Sockets`].

use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use ultrastate_sim::{Chooser, Digest, Digester, NetConfig, NetError, PlacedNetFault, Sockets};

const A1: SocketAddr = SocketAddr::new(IpAddr::V4(Ipv4Addr::new(192, 0, 2, 1)), 1001);
const A2: SocketAddr = SocketAddr::new(IpAddr::V4(Ipv4Addr::new(192, 0, 2, 2)), 1002);
const A3: SocketAddr = SocketAddr::new(IpAddr::V4(Ipv4Addr::new(192, 0, 2, 3)), 1003);

fn digest_of(s: &Sockets) -> u128 {
    let mut d = Digester::new();
    s.digest(&mut d);
    d.digest()
}

#[test]
fn canonical_digest_ignores_ring_position_counters_and_insertion_order() {
    let cfg = NetConfig::BASE.with_sockets_max(4).with_rx_buf_bytes(32);
    let mut a = Sockets::new(cfg);
    let mut b = Sockets::new(cfg);
    let mut c = Chooser::seeded(1);
    let mut buf = [0u8; 32];

    for s in [&mut a, &mut b] {
        assert_eq!(s.listen(0, A1, false), Ok(()));
        assert_eq!(s.connect(2, A1, 0, &mut c), Err(NetError::WouldBlock));
        assert_eq!(s.accept(0, 1), Ok(()));
    }
    let bare = digest_of(&a);

    // Advance `a`'s ring head and monotonic packet totals.
    let _o1 = a.send(2, b"0123456789", 0, &mut c).expect("send");
    assert_eq!(a.recv(1, &mut buf[..10], 0, &mut c), Ok(10));

    // Insert 3 routes and 3 cuts in distinct non-symmetric orders.
    for (addr, seg) in [(A1, 1200), (A2, 1400), (A3, 1500)] {
        assert_eq!(a.route(addr, A1, seg), Ok(()));
    }
    for (addr, seg) in [(A3, 1500), (A1, 1200), (A2, 1400)] {
        assert_eq!(b.route(addr, A1, seg), Ok(()));
    }
    assert_ne!(digest_of(&a), bare);

    for (range, addr) in [(0..1, A1), (1..2, A2), (2..3, A3)] {
        assert_eq!(a.cut_silent(range, addr), Ok(()));
    }
    for (range, addr) in [(2..3, A3), (0..1, A1), (1..2, A2)] {
        assert_eq!(b.cut_silent(range, addr), Ok(()));
    }

    // Identical unread payload with different ring head and history.
    let _o2 = a.send(2, b"same", 0, &mut c).expect("send a");
    let _o3 = b.send(2, b"same", 0, &mut c).expect("send b");
    assert_eq!(digest_of(&a), digest_of(&b));
    assert_eq!(a.cut_silent(3..4, A1), Ok(()));
    assert_ne!(digest_of(&a), digest_of(&b));

    // Differ by one unread byte -> different digest.
    let _o4 = b.send(2, b"!", 0, &mut c).expect("send diff");
    assert_ne!(digest_of(&a), digest_of(&b));
}

#[test]
fn digest_handles_wrapped_rx_ring_placed_faults_and_packet_marks() {
    let cfg = NetConfig::BASE.with_sockets_max(4).with_rx_buf_bytes(8);
    let mut wrapped = Sockets::new(cfg);
    let mut linear = Sockets::new(cfg);
    let mut flipped = Sockets::new(cfg);
    let mut c = Chooser::seeded(1);
    let mut buf = [0u8; 8];

    for s in [&mut wrapped, &mut linear, &mut flipped] {
        assert_eq!(s.listen(0, A1, false), Ok(()));
        assert_eq!(s.connect(2, A1, 0, &mut c), Err(NetError::WouldBlock));
        assert_eq!(s.accept(0, 1), Ok(()));
    }
    // Wrap `wrapped` across end of 8-byte buffer (head=5, len=6 -> 3 + 3 bytes).
    assert_eq!(
        wrapped.send(2, b"xxxxx", 0, &mut c).expect("pad").bytes(),
        5
    );
    assert_eq!(wrapped.recv(1, &mut buf[..5], 0, &mut c), Ok(5));
    assert_eq!(
        wrapped.send(2, b"123456", 0, &mut c).expect("wrap").bytes(),
        6
    );
    assert_eq!(
        linear.send(2, b"123456", 0, &mut c).expect("lin").bytes(),
        6
    );
    assert_eq!(
        flipped.send(2, b"12345Z", 0, &mut c).expect("flip").bytes(),
        6
    );
    assert_eq!(digest_of(&wrapped), digest_of(&linear));
    assert_ne!(digest_of(&wrapped), digest_of(&flipped));

    // Waiting placed fault changes digest until consumed.
    assert_eq!(linear.place(7, PlacedNetFault::Reset), Ok(()));
    assert_ne!(digest_of(&wrapped), digest_of(&linear));

    // Packet mark `end_sends` flag changes digest; stale marks are omitted.
    let mut m1 = Sockets::new(cfg);
    let mut m2 = Sockets::new(cfg);
    for s in [&mut m1, &mut m2] {
        assert_eq!(s.listen(0, A1, false), Ok(()));
        assert_eq!(s.connect(2, A1, 0, &mut c), Err(NetError::WouldBlock));
        assert_eq!(s.accept(0, 1), Ok(()));
        assert_eq!(
            s.send(2, b"xx", 0, &mut c).expect("advance queued").bytes(),
            2
        );
        assert_eq!(s.recv(1, &mut buf[..2], 0, &mut c), Ok(2));
    }
    m1.end_sends(2, true);
    assert_eq!(m1.send(2, b"ab", 0, &mut c).expect("m1").bytes(), 2);
    m1.end_sends(2, false);
    assert_eq!(m2.send(2, b"ab", 0, &mut c).expect("m2").bytes(), 2);
    assert_ne!(digest_of(&m1), digest_of(&m2));
}
