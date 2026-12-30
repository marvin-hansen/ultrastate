// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! UDP datagram tests for [`Sockets`].

use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use ultrastate_sim::{Chooser, NetConfig, NetError, NetFaults, PlacedNetFault, Sockets};

const UDP_ADDR: SocketAddr = SocketAddr::new(IpAddr::V4(Ipv4Addr::new(192, 0, 2, 20)), 5353);

#[test]
fn udp_round_trip_truncation_drop_bit_flip_and_placed_faults() {
    let mut s = Sockets::new(NetConfig::BASE.with_sockets_max(4));
    let mut c = Chooser::seeded(1);
    assert_eq!(s.bind_udp(0, UDP_ADDR), Ok(()));
    assert_eq!(s.connect_udp(1, UDP_ADDR), Ok(()));
    assert!(s.is_udp(0) && s.is_udp(1));

    assert_eq!(s.udp_send(1, b"abcdef", 0, &mut c), Ok(6));
    let mut buf = [0u8; 4];
    assert_eq!(s.udp_recv(0, &mut buf, 0), Ok(4));
    assert_eq!(&buf, b"abcd");
    assert_eq!(s.udp_recv(0, &mut buf, 0), Err(NetError::WouldBlock));

    // Server replies to last-heard sender.
    assert_eq!(s.udp_send(0, b"pong", 0, &mut c), Ok(4));
    assert_eq!(s.udp_recv(1, &mut buf, 0), Ok(4));
    assert_eq!(&buf, b"pong");

    // Placed UdpDrop and BitFlip discard datagram while returning Ok(len).
    assert_eq!(s.place(1, PlacedNetFault::UdpDrop), Ok(()));
    assert_eq!(s.udp_send(1, b"drop", 1, &mut c), Ok(4));
    assert_eq!(s.counters().udp_drop(), 1);
    assert_eq!(s.place(2, PlacedNetFault::BitFlip), Ok(()));
    assert_eq!(s.udp_send(1, b"flip", 2, &mut c), Ok(4));
    assert_eq!(s.counters().bit_flip(), 1);
    assert_eq!(s.udp_recv(0, &mut buf, 0), Err(NetError::WouldBlock));

    // Mismatched placed fault returns Io.
    assert_eq!(s.place(3, PlacedNetFault::Reset), Ok(()));
    assert_eq!(s.udp_send(1, b"x", 3, &mut c), Err(NetError::Io));
    assert_eq!(s.place(4, PlacedNetFault::Fail), Ok(()));
    assert_eq!(s.udp_recv(0, &mut buf, 4), Err(NetError::Io));

    // Rate-based UDP drop and bit flip.
    s.set_faults(NetFaults::NONE.with_udp_drop(1_000_000));
    assert_eq!(s.udp_send(1, b"gone", 0, &mut c), Ok(4));
    assert_eq!(s.counters().udp_drop(), 2);
    s.set_faults(NetFaults::NONE.with_bit_flip(1_000_000));
    assert_eq!(s.udp_send(1, b"bad!", 0, &mut c), Ok(4));
    assert_eq!(s.counters().bit_flip(), 2);
    assert_eq!(s.udp_recv(0, &mut buf, 0), Err(NetError::WouldBlock));

    // Silent cut drops UDP datagrams without resetting, and heal restores them.
    s.set_faults(NetFaults::NONE);
    assert_eq!(s.cut_silent(1..2, UDP_ADDR), Ok(()));
    assert_eq!(s.udp_send(1, b"cut!", 0, &mut c), Ok(4));
    assert_eq!(s.udp_recv(0, &mut buf, 0), Err(NetError::WouldBlock));
    s.heal();
    assert_eq!(s.udp_send(1, b"ok!!", 0, &mut c), Ok(4));
    assert_eq!(s.udp_recv(0, &mut buf, 0), Ok(4));
    assert_eq!(&buf, b"ok!!");
}

#[test]
fn udp_connect_ignores_tcp_and_other_addrs_and_wraps_ring_and_limits() {
    let other = SocketAddr::new(IpAddr::V4(Ipv4Addr::new(192, 0, 2, 99)), 6000);
    let mut s = Sockets::new(NetConfig::BASE.with_sockets_max(4).with_rx_buf_bytes(12));
    let mut c = Chooser::seeded(2);
    assert_eq!(s.listen(0, UDP_ADDR, false), Ok(()));
    assert_eq!(s.bind_udp(1, other), Ok(()));
    assert_eq!(s.connect_udp(2, UDP_ADDR), Ok(()));
    assert_eq!(s.udp_send(2, b"lost", 0, &mut c), Ok(4));
    let mut buf = [0u8; 8];
    assert_eq!(s.udp_recv(0, &mut buf, 0), Err(NetError::WouldBlock));
    assert_eq!(s.udp_recv(1, &mut buf, 0), Err(NetError::WouldBlock));

    // Exact buffer boundary and wrap-around on the last slot (3) so unmoduloed
    // ring offsets panic out of bounds.
    assert_eq!(s.bind_udp(3, UDP_ADDR), Ok(()));
    assert_eq!(s.connect_udp(2, UDP_ADDR), Ok(()));
    assert_eq!(s.udp_send(2, b"1234", 0, &mut c), Ok(4));
    assert_eq!(s.udp_send(2, b"x", 0, &mut c), Ok(1));
    assert_eq!(s.udp_send(2, b"", 0, &mut c), Ok(0));
    assert_eq!(s.udp_recv(3, &mut buf, 0), Ok(4));
    assert_eq!(&buf[..4], b"1234");
    assert_eq!(s.udp_recv(3, &mut buf, 0), Ok(0));

    // Ring wrap-around on both header and payload (head = 8, len = 0 -> write 6+4=10).
    assert_eq!(s.udp_send(2, b"abcdef", 0, &mut c), Ok(6));
    assert_eq!(s.udp_recv(3, &mut buf, 0), Ok(6));
    assert_eq!(&buf[..6], b"abcdef");

    // 65_535-byte datagram delivers; 65_536-byte datagram is dropped silently.
    let mut big = Sockets::new(
        NetConfig::BASE
            .with_sockets_max(2)
            .with_rx_buf_bytes(70_000),
    );
    assert_eq!(big.bind_udp(0, UDP_ADDR), Ok(()));
    assert_eq!(big.connect_udp(1, UDP_ADDR), Ok(()));
    let max_dgram = vec![0x5au8; 65_535];
    let too_big = vec![0x5au8; 65_536];
    assert_eq!(big.udp_send(1, &too_big, 0, &mut c), Ok(65_536));
    assert_eq!(big.udp_recv(0, &mut buf, 0), Err(NetError::WouldBlock));
    assert_eq!(big.udp_send(1, &max_dgram, 0, &mut c), Ok(65_535));
    let mut recv_big = vec![0u8; 65_535];
    assert_eq!(big.udp_recv(0, &mut recv_big, 0), Ok(65_535));
    assert_eq!(recv_big[65_534], 0x5a);
}
