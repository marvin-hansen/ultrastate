// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Zero-allocation sealed run for [`ScriptedPeer`].

use super::{
    sealed, Chooser, Digester, End, NetConfig, PacketFaults, PacketLink, PacketSizes, Sockets,
};
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use ultrastate_sim::{Digest, PeerAction, PeerStep, ScriptedPeer};

const ACTIONS: [PeerAction; 6] = [
    PeerAction::Stall,
    PeerAction::SendBytes { offset: 0, len: 4 },
    PeerAction::Flood {
        byte: 0x2a,
        count: 5,
    },
    PeerAction::FlipBit { offset: 0, bit: 1 },
    PeerAction::ReplayLast,
    PeerAction::RecvThenClose,
];

fn step_link_all(peer: &mut ScriptedPeer, link: &mut PacketLink) -> u128 {
    let mut dg = Digester::new();
    assert_eq!(peer.step_link(link, End::B), Ok(PeerStep::Stalled));
    assert_eq!(peer.step_link(link, End::B), Ok(PeerStep::Sent(4)));
    assert_eq!(peer.step_link(link, End::B), Ok(PeerStep::Sent(4)));
    assert_eq!(peer.step_link(link, End::B), Ok(PeerStep::Sent(1)));
    assert_eq!(peer.step_link(link, End::B), Ok(PeerStep::Waiting));
    assert!(link.send(End::A, b"abcd").is_ok());
    link.turn(1);
    assert_eq!(peer.step_link(link, End::B), Ok(PeerStep::Sent(4)));
    assert_eq!(peer.step_link(link, End::B), Ok(PeerStep::Sent(4)));
    assert!(link.send(End::A, b"stop").is_ok());
    link.turn(2);
    assert_eq!(peer.step_link(link, End::B), Ok(PeerStep::Closed));
    peer.digest(&mut dg);
    dg.digest()
}

fn step_sockets_all(peer: &mut ScriptedPeer, sockets: &mut Sockets, chooser: &mut Chooser) -> u128 {
    assert_eq!(
        peer.step_sockets(sockets, 2, chooser),
        Ok(PeerStep::Stalled)
    );
    assert_eq!(
        peer.step_sockets(sockets, 2, chooser),
        Ok(PeerStep::Sent(4))
    );
    assert_eq!(
        peer.step_sockets(sockets, 2, chooser),
        Ok(PeerStep::Sent(4))
    );
    assert_eq!(
        peer.step_sockets(sockets, 2, chooser),
        Ok(PeerStep::Sent(1))
    );
    let _tx1 = sockets.send(1, b"ping", 0, chooser);
    assert_eq!(
        peer.step_sockets(sockets, 2, chooser),
        Ok(PeerStep::Sent(4))
    );
    assert_eq!(
        peer.step_sockets(sockets, 2, chooser),
        Ok(PeerStep::Sent(4))
    );
    let _tx2 = sockets.send(1, b"end!", 0, chooser);
    assert_eq!(peer.step_sockets(sockets, 2, chooser), Ok(PeerStep::Closed));
    let mut dg = Digester::new();
    peer.digest(&mut dg);
    dg.digest()
}

#[test]
fn scripted_peer_sealed_run() {
    let addr = SocketAddr::new(IpAddr::V4(Ipv4Addr::new(10, 0, 0, 1)), 9300);
    let mut sockets = Sockets::new(NetConfig::BASE.with_sockets_max(6).with_rx_buf_bytes(64));
    let mut chooser = Chooser::seeded(21);
    let sizes = PacketSizes::new(16, 16).with_latency_ns(0);
    let mut link = PacketLink::new(21, PacketFaults::NONE, sizes);
    let mut peer = ScriptedPeer::new(&ACTIONS, b"raw!", 4);
    let mut dyn_peer = ScriptedPeer::with_capacity(1, 4, 4);
    assert!(sockets.listen(0, addr, false).is_ok());
    let _w = sockets.connect(1, addr, 0, &mut chooser);
    assert!(sockets.accept(0, 2).is_ok());
    assert!(sockets.bind_udp(3, addr).is_ok());
    assert!(sockets.connect_udp(4, addr).is_ok());

    let digest = sealed(|| {
        let mut h = step_link_all(&mut peer, &mut link);
        peer.reset();
        h ^= step_sockets_all(&mut peer, &mut sockets, &mut chooser);
        assert!(dyn_peer.push_action(PeerAction::Close));
        assert!(dyn_peer.set_payload(b"raw!"));
        let _n = dyn_peer.record_rx(b"xy");
        assert!(!dyn_peer.last_received().is_empty());
        assert_eq!(dyn_peer.remaining_actions(), 1);
        assert!(!dyn_peer.is_done());
        assert_eq!(
            dyn_peer.step_sockets(&mut sockets, 3, &mut chooser),
            Ok(PeerStep::Closed)
        );
        let mut dg = Digester::new();
        dyn_peer.digest(&mut dg);
        h ^ dg.digest()
    });
    assert_ne!(digest, 0);
}
