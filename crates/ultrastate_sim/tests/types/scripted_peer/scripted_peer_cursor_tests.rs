// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Cursor progression, closed-peer guard, and boundary tests for
//! [`ScriptedPeer`].

use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use ultrastate_sim::{
    Chooser, End, NetConfig, PacketFaults, PacketLink, PacketSizes, PeerAction, PeerStep,
    ScriptedPeer, Sockets,
};

fn addr(port: u16) -> SocketAddr {
    SocketAddr::new(IpAddr::V4(Ipv4Addr::new(10, 0, 0, 1)), port)
}

#[test]
fn cursor_advances_for_every_socket_and_link_action_and_closed_guard() {
    let mut sockets = Sockets::new(NetConfig::BASE.with_sockets_max(4).with_rx_buf_bytes(64));
    let mut c = Chooser::seeded(17);
    sockets.listen(0, addr(9700), false).unwrap();
    let _w = sockets.connect(1, addr(9700), 0, &mut c);
    sockets.accept(0, 2).unwrap();

    let mut peer = ScriptedPeer::new(
        &[
            PeerAction::Stall,
            PeerAction::FlipBit { offset: 2, bit: 0 },
            PeerAction::ReplayLast,
            PeerAction::RecvThenClose,
            PeerAction::Stall,
        ],
        b"",
        2,
    );
    assert_eq!(
        peer.step_sockets(&mut sockets, 2, &mut c),
        Ok(PeerStep::Stalled)
    );
    assert_eq!(peer.cursor(), 1);
    assert!(!peer.is_done());

    // offset == last_len == scratch_bytes == 2 must not flip or index out of bounds.
    let _s1 = sockets.send(1, b"ab", 0, &mut c).unwrap();
    assert_eq!(
        peer.step_sockets(&mut sockets, 2, &mut c),
        Ok(PeerStep::Sent(2))
    );
    assert_eq!(peer.cursor(), 2);
    let mut rx = [0u8; 8];
    assert_eq!(sockets.recv(1, &mut rx, 0, &mut c), Ok(2));
    assert_eq!(&rx[..2], b"ab");

    assert_eq!(
        peer.step_sockets(&mut sockets, 2, &mut c),
        Ok(PeerStep::Sent(2))
    );
    assert_eq!(peer.cursor(), 3);
    assert_eq!(sockets.recv(1, &mut rx, 0, &mut c), Ok(2));

    let _s2 = sockets.send(1, b"cd", 0, &mut c).unwrap();
    assert_eq!(
        peer.step_sockets(&mut sockets, 2, &mut c),
        Ok(PeerStep::Closed)
    );
    assert_eq!(peer.cursor(), 4);
    assert_eq!(peer.remaining_actions(), 1);
    assert!(peer.is_closed());
    assert!(peer.is_done());
    assert_eq!(
        peer.step_sockets(&mut sockets, 2, &mut c),
        Ok(PeerStep::Done)
    );
}

#[test]
fn link_send_bytes_nonzero_offset_and_recv_then_close_cursor() {
    let mut link = PacketLink::new(
        19,
        PacketFaults::NONE,
        PacketSizes::new(8, 16).with_latency_ns(0),
    );
    let mut peer = ScriptedPeer::new(
        &[
            PeerAction::SendBytes { offset: 1, len: 2 },
            PeerAction::RecvThenClose,
            PeerAction::Stall,
        ],
        b"WXYZ",
        8,
    );
    assert_eq!(peer.step_link(&mut link, End::B), Ok(PeerStep::Sent(2)));
    assert_eq!(peer.cursor(), 1);
    link.turn(1);
    let mut rx = [0u8; 8];
    assert_eq!(link.recv(End::A, &mut rx), Some(2));
    assert_eq!(&rx[..2], b"XY");

    link.send(End::A, b"ok").unwrap();
    link.turn(2);
    assert_eq!(peer.step_link(&mut link, End::B), Ok(PeerStep::Closed));
    assert_eq!(peer.cursor(), 2);
    assert!(peer.is_done());
    assert_eq!(peer.step_link(&mut link, End::B), Ok(PeerStep::Done));
    // Exhausted cursor without close also reports is_done() and Done.
    let mut fin = ScriptedPeer::new(&[PeerAction::Stall], b"", 4);
    assert_eq!(fin.step_link(&mut link, End::B), Ok(PeerStep::Stalled));
    assert!(fin.is_done());
    assert_eq!(fin.step_link(&mut link, End::B), Ok(PeerStep::Done));

    let mut sockets = Sockets::new(NetConfig::BASE.with_sockets_max(4).with_rx_buf_bytes(16));
    let mut c = Chooser::seeded(23);
    sockets.bind_udp(0, addr(9701)).unwrap();
    let mut closer = ScriptedPeer::new(&[PeerAction::Close], b"", 4);
    assert_eq!(
        closer.step_sockets(&mut sockets, 0, &mut c),
        Ok(PeerStep::Closed)
    );
    assert_eq!(closer.cursor(), 1);
}
