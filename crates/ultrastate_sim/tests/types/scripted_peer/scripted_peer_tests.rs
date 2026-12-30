// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Tests for [`ScriptedPeer`], [`PeerAction`], and [`PeerStep`].

use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use ultrastate_sim::{
    Chooser, Digest, Digester, End, NetConfig, NetError, PacketError, PacketFaults, PacketLink,
    PacketSizes, PeerAction, PeerStep, Script, ScriptedPeer, Sockets,
};

fn addr(port: u16) -> SocketAddr {
    SocketAddr::new(IpAddr::V4(Ipv4Addr::new(10, 0, 0, 1)), port)
}

fn open_pair(sockets: &mut Sockets, chooser: &mut Chooser) -> (u32, u32) {
    sockets.listen(0, addr(9100), false).unwrap();
    assert_eq!(
        sockets.connect(1, addr(9100), 0, chooser),
        Err(NetError::WouldBlock)
    );
    sockets.accept(0, 2).unwrap();
    (1, 2)
}

fn peer_digest(p: &ScriptedPeer) -> u128 {
    let mut d = Digester::new();
    p.digest(&mut d);
    d.digest()
}

#[test]
fn capacity_payload_record_rx_reset_and_digest() {
    let mut peer = ScriptedPeer::with_capacity(2, 4, 4);
    assert!(peer.push_action(PeerAction::Stall));
    assert!(peer.push_action(PeerAction::Flood { byte: 1, count: 5 }));
    assert!(!peer.push_action(PeerAction::Stall));
    assert!(!peer.set_payload(b"12345"));
    assert!(peer.set_payload(b"abcd"));
    assert_eq!(peer.remaining_actions(), 2);
    assert!(!peer.is_done());
    assert_eq!(peer.record_rx(b"xy"), 2);
    assert_eq!(peer.last_received(), b"xy");
    assert_eq!(peer.record_rx(b"abcdef"), 4);
    assert_eq!(peer.last_received(), b"abcd");

    let diff_scratch = ScriptedPeer::with_capacity(2, 4, 8);
    assert_ne!(peer_digest(&peer), peer_digest(&diff_scratch));
    let before = peer_digest(&peer);
    let mut sockets = Sockets::new(NetConfig::BASE.with_sockets_max(4));
    let mut chooser = Chooser::seeded(1);
    let (client, server) = open_pair(&mut sockets, &mut chooser);
    assert_eq!(
        peer.step_sockets(&mut sockets, server, &mut chooser),
        Ok(PeerStep::Stalled)
    );
    assert_eq!(peer.cursor(), 1);
    assert_eq!(peer.remaining_actions(), 1);
    assert_ne!(before, peer_digest(&peer));
    let after_stall = peer_digest(&peer);
    assert_eq!(
        peer.step_sockets(&mut sockets, server, &mut chooser),
        Ok(PeerStep::Sent(4))
    );
    assert_ne!(after_stall, peer_digest(&peer));
    assert_eq!(
        sockets
            .recv(client, &mut [0u8; 8], 0, &mut chooser)
            .unwrap(),
        4
    );

    let mut closed = ScriptedPeer::new(&[PeerAction::Close], b"", 4);
    assert_eq!(
        closed.step_sockets(&mut sockets, server, &mut chooser),
        Ok(PeerStep::Closed)
    );
    assert!(closed.is_done());
    assert!(closed.is_closed());
    let closed_d = peer_digest(&closed);
    closed.reset();
    assert!(!closed.is_closed());
    assert_ne!(closed_d, peer_digest(&closed));

    peer.reset();
    assert_eq!(peer.cursor(), 0);
    assert_eq!(peer.remaining_actions(), 2);
    assert!(peer.last_received().is_empty());
    let mut p_copy = ScriptedPeer::new(
        &[PeerAction::Stall, PeerAction::Flood { byte: 1, count: 5 }],
        b"abcd",
        4,
    );
    assert_eq!(peer_digest(&peer), peer_digest(&p_copy));
    assert_eq!(p_copy.record_rx(b"z"), 1);
    assert_ne!(peer_digest(&peer), peer_digest(&p_copy));
    assert!(p_copy.set_payload(b"abce"));
    let p_diff_act = ScriptedPeer::new(
        &[PeerAction::Close, PeerAction::Flood { byte: 1, count: 5 }],
        b"abcd",
        4,
    );
    assert_ne!(peer_digest(&peer), peer_digest(&p_diff_act));
    assert_ne!(peer_digest(&peer), peer_digest(&p_copy));
}

#[test]
fn sockets_stream_actions_partial_send_and_backpressure() {
    let mut sockets = Sockets::new(NetConfig::BASE.with_sockets_max(4).with_rx_buf_bytes(4));
    sockets.set_faults(ultrastate_sim::NetFaults::NONE.with_short_send(1_000_000));
    let mut chooser = Chooser::scripted(Script::new(&[1, 0], 4));
    let (client, server) = open_pair(&mut sockets, &mut chooser);
    let mut peer = ScriptedPeer::new(
        &[
            PeerAction::SendBytes { offset: 1, len: 3 },
            PeerAction::Flood {
                byte: 0xAA,
                count: 5,
            },
            PeerAction::Flood {
                byte: 0xBB,
                count: 0,
            },
            PeerAction::Close,
        ],
        b"XrawY",
        4,
    );
    // Partial send retains remaining tail.
    assert_eq!(
        peer.step_sockets(&mut sockets, server, &mut chooser),
        Ok(PeerStep::Sent(1))
    );
    assert_eq!(peer.cursor(), 0);
    sockets.set_faults(ultrastate_sim::NetFaults::NONE);
    assert_eq!(
        peer.step_sockets(&mut sockets, server, &mut chooser),
        Ok(PeerStep::Sent(2))
    );
    assert_eq!(peer.cursor(), 1);
    let mut rx = [0u8; 16];
    assert_eq!(sockets.recv(client, &mut rx, 0, &mut chooser).unwrap(), 3);
    assert_eq!(&rx[..3], b"raw");

    // Flood retries across WouldBlock when peer rx buffer fills (4 bytes).
    assert_eq!(
        peer.step_sockets(&mut sockets, server, &mut chooser),
        Ok(PeerStep::Sent(4))
    );
    assert_eq!(
        peer.step_sockets(&mut sockets, server, &mut chooser),
        Ok(PeerStep::Waiting)
    );
    assert_eq!(sockets.recv(client, &mut rx, 0, &mut chooser).unwrap(), 4);
    assert_eq!(
        peer.step_sockets(&mut sockets, server, &mut chooser),
        Ok(PeerStep::Sent(1))
    );
    assert_eq!(
        peer.step_sockets(&mut sockets, server, &mut chooser),
        Ok(PeerStep::Sent(0))
    );
    assert_eq!(
        peer.step_sockets(&mut sockets, server, &mut chooser),
        Ok(PeerStep::Closed)
    );
    assert_eq!(sockets.recv(client, &mut rx, 0, &mut chooser).unwrap(), 1);
    assert_eq!(sockets.recv(client, &mut rx, 0, &mut chooser).unwrap(), 0);
    assert!(peer.is_done());
    assert_eq!(
        peer.step_sockets(&mut sockets, server, &mut chooser),
        Ok(PeerStep::Done)
    );
}

fn flip_bit_test_peer() -> ScriptedPeer {
    ScriptedPeer::new(
        &[
            PeerAction::FlipBit { offset: 9, bit: 7 },
            PeerAction::FlipBit { offset: 1, bit: 2 },
            PeerAction::ReplayLast,
            PeerAction::RecvThenClose,
        ],
        b"",
        8,
    )
}

#[test]
fn sockets_flip_bit_replay_and_waiting() {
    let mut sockets = Sockets::new(NetConfig::BASE.with_sockets_max(4).with_rx_buf_bytes(4));
    let mut chooser = Chooser::seeded(3);
    let (client, server) = open_pair(&mut sockets, &mut chooser);
    let mut peer = flip_bit_test_peer();
    let mut rx = [0u8; 16];
    let _s1 = sockets.send(client, b"hi", 0, &mut chooser).unwrap();
    // Out-of-bounds offset leaves bytes intact; fill peer's rx to test Waiting.
    let _s2 = sockets.send(server, b"1234", 0, &mut chooser).unwrap();
    assert_eq!(
        peer.step_sockets(&mut sockets, server, &mut chooser),
        Ok(PeerStep::Waiting)
    );
    assert_eq!(sockets.recv(client, &mut rx, 0, &mut chooser).unwrap(), 4);
    assert_eq!(
        peer.step_sockets(&mut sockets, server, &mut chooser),
        Ok(PeerStep::Sent(2))
    );
    assert_eq!(sockets.recv(client, &mut rx, 0, &mut chooser).unwrap(), 2);
    assert_eq!(&rx[..2], b"hi");

    let _s3 = sockets.send(client, b"abcd", 0, &mut chooser).unwrap();
    assert_eq!(
        peer.step_sockets(&mut sockets, server, &mut chooser),
        Ok(PeerStep::Sent(4))
    );
    assert_eq!(sockets.recv(client, &mut rx, 0, &mut chooser).unwrap(), 4);
    assert_eq!(&rx[..4], b"afcd");
    assert_eq!(
        peer.step_sockets(&mut sockets, server, &mut chooser),
        Ok(PeerStep::Sent(4))
    );
    assert_eq!(sockets.recv(client, &mut rx, 0, &mut chooser).unwrap(), 4);
    assert_eq!(&rx[..4], b"abcd");
    let _s4 = sockets.send(client, b"bye", 0, &mut chooser).unwrap();
    assert_eq!(
        peer.step_sockets(&mut sockets, server, &mut chooser),
        Ok(PeerStep::Closed)
    );
    assert!(peer.is_closed());
    assert_eq!(peer.last_received(), b"bye");
    assert_eq!(
        peer.step_sockets(&mut sockets, server, &mut chooser),
        Ok(PeerStep::Done)
    );
}

#[test]
fn sockets_peer_errors_and_eof() {
    let mut sockets = Sockets::new(NetConfig::BASE.with_sockets_max(4).with_rx_buf_bytes(4));
    let mut chooser = Chooser::seeded(3);
    let (client, server) = open_pair(&mut sockets, &mut chooser);
    assert_eq!(sockets.close(server), Ok(()));
    let mut bad_send = ScriptedPeer::new(&[PeerAction::SendBytes { offset: 2, len: 2 }], b"ab", 4);
    assert_eq!(
        bad_send.step_sockets(&mut sockets, client, &mut chooser),
        Err(NetError::Invalid)
    );
    let mut bad_bit = ScriptedPeer::new(&[PeerAction::FlipBit { offset: 0, bit: 8 }], b"", 4);
    assert_eq!(
        bad_bit.step_sockets(&mut sockets, client, &mut chooser),
        Err(NetError::Invalid)
    );
    let mut eof_peer = ScriptedPeer::new(
        &[
            PeerAction::FlipBit { offset: 0, bit: 0 },
            PeerAction::ReplayLast,
        ],
        b"",
        4,
    );
    assert_eq!(
        eof_peer.step_sockets(&mut sockets, client, &mut chooser),
        Ok(PeerStep::Received(0))
    );
    assert_eq!(eof_peer.cursor(), 1);
    assert_eq!(
        eof_peer.step_sockets(&mut sockets, client, &mut chooser),
        Ok(PeerStep::Received(0))
    );
    assert_eq!(eof_peer.cursor(), 2);
}

#[test]
fn sockets_udp_zero_byte_replay_and_forged_raw_bytes() {
    let mut sockets = Sockets::new(NetConfig::BASE.with_sockets_max(4).with_rx_buf_bytes(64));
    let mut chooser = Chooser::seeded(4);
    sockets.bind_udp(0, addr(9200)).unwrap();
    sockets.connect_udp(1, addr(9200)).unwrap();
    let forged = b"\xDE\xAD\xBE\xEF";
    let mut peer = ScriptedPeer::new(
        &[
            PeerAction::ReplayLast,
            PeerAction::ReplayLast,
            PeerAction::SendBytes { offset: 0, len: 4 },
        ],
        forged,
        16,
    );
    assert_eq!(
        peer.step_sockets(&mut sockets, 0, &mut chooser),
        Ok(PeerStep::Waiting)
    );
    assert_eq!(sockets.udp_send(1, b"", 0, &mut chooser).unwrap(), 0);
    assert_eq!(
        peer.step_sockets(&mut sockets, 0, &mut chooser),
        Ok(PeerStep::Sent(0))
    );
    assert_eq!(
        peer.step_sockets(&mut sockets, 0, &mut chooser),
        Ok(PeerStep::Sent(0))
    );
    assert_eq!(
        peer.step_sockets(&mut sockets, 0, &mut chooser),
        Ok(PeerStep::Sent(4))
    );
    let mut rx = [0u8; 8];
    assert_eq!(sockets.udp_recv(1, &mut rx, 0).unwrap(), 0);
    assert_eq!(sockets.udp_recv(1, &mut rx, 0).unwrap(), 0);
    assert_eq!(sockets.udp_recv(1, &mut rx, 0).unwrap(), 4);
    assert_eq!(&rx[..4], forged);
}

#[test]
fn link_all_actions_zero_byte_replay_and_backpressure() {
    let sizes = PacketSizes::new(16, 16).with_latency_ns(0);
    let mut link = PacketLink::new(9, PacketFaults::NONE, sizes);
    let mut peer = ScriptedPeer::new(
        &[
            PeerAction::Stall,
            PeerAction::ReplayLast,
            PeerAction::FlipBit { offset: 0, bit: 0 },
            PeerAction::FlipBit { offset: 5, bit: 0 },
            PeerAction::SendBytes { offset: 0, len: 3 },
            PeerAction::Flood {
                byte: 0x55,
                count: 5,
            },
            PeerAction::Flood {
                byte: 0x11,
                count: 0,
            },
            PeerAction::RecvThenClose,
        ],
        b"XYZ",
        3,
    );
    assert_eq!(peer.step_link(&mut link, End::B), Ok(PeerStep::Stalled));
    assert_eq!(peer.step_link(&mut link, End::B), Ok(PeerStep::Waiting));
    link.send(End::A, b"").unwrap();
    link.turn(1);
    assert_eq!(peer.step_link(&mut link, End::B), Ok(PeerStep::Sent(0)));
    assert_eq!(peer.step_link(&mut link, End::B), Ok(PeerStep::Waiting));
    link.send(End::A, b"ab").unwrap();
    link.turn(2);
    assert_eq!(peer.step_link(&mut link, End::B), Ok(PeerStep::Sent(2)));
    link.send(End::A, b"zz").unwrap();
    link.turn(3);
    assert_eq!(peer.step_link(&mut link, End::B), Ok(PeerStep::Sent(2)));
    assert_eq!(peer.step_link(&mut link, End::B), Ok(PeerStep::Sent(3)));
    assert_eq!(peer.step_link(&mut link, End::B), Ok(PeerStep::Sent(3)));
    assert_eq!(peer.step_link(&mut link, End::B), Ok(PeerStep::Sent(2)));
    assert_eq!(peer.step_link(&mut link, End::B), Ok(PeerStep::Sent(0)));
    link.send(End::A, b"end").unwrap();
    link.turn(4);
    assert_eq!(peer.step_link(&mut link, End::B), Ok(PeerStep::Closed));
    assert_eq!(peer.last_received(), b"end");
    assert_eq!(peer.step_link(&mut link, End::B), Ok(PeerStep::Done));
    link.turn(5);

    let mut rx = [0u8; 8];
    let expected: [&[u8]; 6] = [b"", b"`b", b"zz", b"XYZ", &[0x55; 3], &[0x55; 2]];
    for want in expected {
        let n = link.recv(End::A, &mut rx).unwrap();
        assert_eq!(&rx[..n], want);
    }
    assert_eq!(link.recv(End::A, &mut rx), None);

    let mut bad = ScriptedPeer::new(&[PeerAction::SendBytes { offset: 1, len: 2 }], b"a", 4);
    assert_eq!(bad.step_link(&mut link, End::B), Err(PacketError::TooLong));
    let mut bad_bit = ScriptedPeer::new(&[PeerAction::FlipBit { offset: 0, bit: 8 }], b"", 4);
    assert_eq!(
        bad_bit.step_link(&mut link, End::B),
        Err(PacketError::TooLong)
    );
    let mut closer = ScriptedPeer::new(&[PeerAction::Close], b"", 4);
    assert_eq!(closer.step_link(&mut link, End::B), Ok(PeerStep::Closed));
    assert!(closer.is_closed());
    assert_eq!(closer.cursor(), 1);
    assert_eq!(closer.step_link(&mut link, End::B), Ok(PeerStep::Done));
}

#[test]
fn link_flip_bit_preserves_frame_on_full_queue() {
    let sizes = PacketSizes::new(2, 16).with_latency_ns(0).with_queue(1);
    let mut link = PacketLink::new(5, PacketFaults::NONE, sizes);
    link.send(End::A, b"hi").unwrap();
    link.turn(1);
    // Fill B's tx slot so FlipBit cannot send yet.
    link.send(End::B, b"busy").unwrap();
    let mut peer = ScriptedPeer::new(&[PeerAction::FlipBit { offset: 0, bit: 0 }], b"", 4);
    assert_eq!(peer.step_link(&mut link, End::B), Err(PacketError::Full));
    link.turn(2);
    let mut rx = [0u8; 8];
    assert_eq!(link.recv(End::A, &mut rx), Some(4));
    assert_eq!(peer.step_link(&mut link, End::B), Ok(PeerStep::Sent(2)));
    link.turn(3);
    assert_eq!(link.recv(End::A, &mut rx), Some(2));
    assert_eq!(&rx[..2], b"ii");
}

#[test]
#[should_panic(expected = "scratch_bytes must be positive")]
fn new_zero_scratch_panics() {
    let _p = ScriptedPeer::new(&[], &[], 0);
}

#[test]
#[should_panic(expected = "scratch_bytes must be positive")]
fn with_capacity_zero_scratch_panics() {
    let _p = ScriptedPeer::with_capacity(1, 1, 0);
}
