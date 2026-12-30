// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Routes, `cut_reset`, TCP-safe `cut_silent`, `heal`, and capacity tests.

use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use ultrastate_sim::{Chooser, NetConfig, NetError, Sockets};

const LISTENER: SocketAddr = SocketAddr::new(IpAddr::V4(Ipv4Addr::new(192, 0, 2, 1)), 443);
const ALIAS: SocketAddr = SocketAddr::new(IpAddr::V4(Ipv4Addr::new(198, 51, 100, 1)), 443);

#[test]
fn routes_report_segment_sizes_path_limit_and_refuse_when_full() {
    let mut s = Sockets::new(NetConfig::BASE.with_sockets_max(4).with_max_routes(1));
    let mut c = Chooser::seeded(1);
    s.set_path_limit(1400);
    assert_eq!(s.path_limit(), 1400);
    assert_eq!(s.listen(0, LISTENER, false), Ok(()));
    assert_eq!(s.route(ALIAS, LISTENER, 1280), Ok(()));
    assert_eq!(s.route(LISTENER, LISTENER, 1500), Err(NetError::NoSpace));
    assert_eq!(s.connect(2, ALIAS, 0, &mut c), Err(NetError::WouldBlock));
    assert_eq!(s.route_connects(ALIAS), 1);
    assert_eq!(s.route_connects(LISTENER), 0);
    assert_eq!(s.accept(0, 1), Ok(()));
    assert_eq!(s.connect(3, ALIAS, 0, &mut c), Err(NetError::WouldBlock));
    assert_eq!(s.route_connects(ALIAS), 2);
    let outcome = s.connect(2, ALIAS, 0, &mut c).expect("connected");
    assert_eq!((outcome.segment(), outcome.path_limit()), (1280, 1400));
}

#[test]
fn cut_reset_leaves_unmatched_open_and_non_open_sockets_intact() {
    let mut s = Sockets::new(NetConfig::BASE.with_sockets_max(6).with_max_cuts(2));
    let mut c = Chooser::seeded(2);
    assert_eq!(s.listen(0, LISTENER, false), Ok(()));
    assert_eq!(s.listen(1, ALIAS, false), Ok(()));
    assert_eq!(s.connect(2, LISTENER, 0, &mut c), Err(NetError::WouldBlock));
    assert_eq!(s.accept(0, 3), Ok(()));
    assert_eq!(s.connect(4, ALIAS, 0, &mut c), Err(NetError::WouldBlock));
    assert_eq!(s.accept(1, 5), Ok(()));

    // Cut only LISTENER across all sockets; listener slots and ALIAS pair stay healthy.
    assert_eq!(s.cut_reset(0..6, LISTENER), Ok(()));
    assert_eq!(s.send(2, b"x", 0, &mut c), Err(NetError::ConnectionReset));
    assert_eq!(s.send(4, b"ok", 0, &mut c).expect("alias ok").bytes(), 2);
    let mut buf = [0u8; 4];
    assert_eq!(s.recv(5, &mut buf, 0, &mut c), Ok(2));
    assert_eq!(&buf[..2], b"ok");
    // Listening socket 0 was not reset; after heal it still accepts new clients.
    s.heal();
    assert_eq!(s.close(2), Ok(()));
    assert_eq!(s.connect(2, LISTENER, 0, &mut c), Err(NetError::WouldBlock));
    assert_eq!(s.accept(0, 3), Ok(()));

    // A cut for (2..3, LISTENER) does not cut socket 2 connecting to ALIAS or socket 3 to LISTENER.
    assert_eq!(s.close(2), Ok(()));
    assert_eq!(s.close(4), Ok(()));
    assert_eq!(s.cut_reset(2..3, LISTENER), Ok(()));
    assert_eq!(s.connect(2, ALIAS, 0, &mut c), Err(NetError::WouldBlock));
    assert!(s.is_connecting(2));
    assert_eq!(s.connect(4, LISTENER, 0, &mut c), Err(NetError::WouldBlock));
    assert!(s.is_connecting(4));
}

#[test]
fn cut_reset_resets_open_stream_while_cut_silent_stalls_without_byte_hole() {
    let mut s = Sockets::new(NetConfig::BASE.with_sockets_max(4).with_max_cuts(2));
    let mut c = Chooser::seeded(1);
    assert_eq!(s.listen(0, LISTENER, false), Ok(()));
    assert_eq!(s.connect(2, LISTENER, 0, &mut c), Err(NetError::WouldBlock));
    assert_eq!(s.accept(0, 1), Ok(()));

    // Silent cut stalls send/recv without losing mid-stream bytes.
    assert_eq!(s.send(2, b"ab", 0, &mut c).expect("ab").bytes(), 2);
    assert_eq!(s.cut_silent(2..4, LISTENER), Ok(()));
    assert_eq!(s.send(2, b"cd", 0, &mut c), Err(NetError::WouldBlock));
    let mut buf = [0u8; 8];
    assert_eq!(s.recv(1, &mut buf, 0, &mut c), Err(NetError::WouldBlock));
    // A new connect during silent cut also stalls cleanly without mutating state.
    assert_eq!(s.connect(3, LISTENER, 0, &mut c), Err(NetError::WouldBlock));
    assert!(!s.is_connecting(3));
    s.heal();
    assert_eq!(s.send(2, b"cd", 0, &mut c).expect("cd").bytes(), 2);
    assert_eq!(s.recv(1, &mut buf, 0, &mut c), Ok(4));
    assert_eq!(&buf[..4], b"abcd");

    // Reset cut immediately resets both endpoints of an open connection.
    assert_eq!(s.cut_reset(2..3, LISTENER), Ok(()));
    assert_eq!(s.send(2, b"x", 0, &mut c), Err(NetError::ConnectionReset));
    assert_eq!(
        s.recv(1, &mut buf, 0, &mut c),
        Err(NetError::ConnectionReset)
    );
    // Cut table enforces fixed capacity without allocating.
    assert_eq!(s.cut_silent(0..1, ALIAS), Ok(()));
    assert_eq!(s.cut_silent(1..2, ALIAS), Err(NetError::NoSpace));
}
