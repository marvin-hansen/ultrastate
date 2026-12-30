// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Placed network faults, fault counters, packet marks, and two-phase hooks.

use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use ultrastate_sim::{
    Chooser, NetConfig, NetError, NetFaults, PlacedNetFault, RecvState, Script, Sockets,
};

const ADDR: SocketAddr = SocketAddr::new(IpAddr::V4(Ipv4Addr::new(192, 0, 2, 30)), 9000);

#[test]
fn placed_faults_mismatches_single_byte_and_capacity() {
    let mut s = Sockets::new(NetConfig::BASE.with_sockets_max(4).with_placed_faults(2));
    let mut c = Chooser::seeded(5);
    assert_eq!(s.place(0, PlacedNetFault::Fail), Err(NetError::Invalid));
    assert_eq!(s.listen(0, ADDR, false), Ok(()));
    assert_eq!(s.place(1, PlacedNetFault::ConnectRefused), Ok(()));
    assert_eq!(s.place(2, PlacedNetFault::Fail), Ok(()));
    assert_eq!(s.place(3, PlacedNetFault::Fail), Err(NetError::NoSpace));
    assert_eq!(
        s.connect(2, ADDR, 1, &mut c),
        Err(NetError::ConnectionRefused)
    );
    assert_eq!(s.connect(2, ADDR, 2, &mut c), Err(NetError::Io));
    assert_eq!(s.counters().connect_refused(), 1);
    assert_eq!(s.counters().placed_fail(), 1);

    assert_eq!(s.connect(2, ADDR, 0, &mut c), Err(NetError::WouldBlock));
    assert_eq!(s.accept(0, 1), Ok(()));

    // ShortSend and PartialRecv cut >= 2 bytes and leave 1 byte whole.
    assert_eq!(s.place(10, PlacedNetFault::ShortSend), Ok(()));
    let short = s.send(2, b"abcdef", 10, &mut c).expect("short");
    assert!((1..6).contains(&short.bytes()));
    assert_eq!(s.place(11, PlacedNetFault::ShortSend), Ok(()));
    assert_eq!(s.send(2, b"z", 11, &mut c).expect("one").bytes(), 1);
    assert_eq!(s.counters().short_send(), 1);

    assert_eq!(s.place(12, PlacedNetFault::BitFlip), Ok(()));
    assert_eq!(s.send(2, b"aaaa", 12, &mut c).expect("flip").bytes(), 4);
    assert_eq!(s.counters().bit_flip(), 1);

    let mut buf = [0u8; 16];
    assert_eq!(s.place(13, PlacedNetFault::PartialRecv), Ok(()));
    let r = s.recv(1, &mut buf, 13, &mut c).expect("partial");
    assert!((1..11).contains(&r));
    assert_eq!(s.counters().partial_recv(), 1);

    // Mismatched variant on send fails with Io.
    assert_eq!(s.place(14, PlacedNetFault::UdpDrop), Ok(()));
    assert_eq!(s.send(2, b"x", 14, &mut c), Err(NetError::Io));
}

#[test]
fn two_phase_hooks_and_packet_marks_preserve_armed_order() {
    let mut s = Sockets::new(NetConfig::BASE.with_sockets_max(4));
    let mut c = Chooser::scripted(Script::new(&[], 0));
    assert_eq!(s.listen(0, ADDR, false), Ok(()));
    assert_eq!(s.accept_into_range(0, 1, 1), Ok(None));

    // Range exhaustion resets client with NoFileSlots.
    assert_eq!(s.connect(2, ADDR, 0, &mut c), Err(NetError::WouldBlock));
    assert_eq!(s.accept_into_range(0, 2, 1), Err(NetError::NoFileSlots));
    assert_eq!(s.recv_state(2), RecvState::Reset);
    assert_eq!(s.close(2), Ok(()));

    // Valid accept into range 1..2.
    assert_eq!(s.connect(2, ADDR, 0, &mut c), Err(NetError::WouldBlock));
    assert_eq!(s.accept_into_range(0, 1, 1), Ok(Some(1)));
    assert_eq!(s.recv_state(1), RecvState::Empty);

    s.end_sends(2, true);
    assert_eq!(
        s.send(2, b"abc", 0, &mut c).expect("s1").woken_peer(),
        Some(1)
    );
    assert_eq!(
        s.send(2, b"de", 0, &mut c).expect("s2").woken_peer(),
        Some(1)
    );
    assert_eq!(s.recv_state(1), RecvState::Data(5));
    assert_eq!(s.packet_marks_ahead(1), (true, true, 3));

    #[cfg(not(ultrastate_explore))]
    {
        let mut lens = [0u32; 4];
        assert_eq!(s.last_packets(&mut lens), (2, 2));
        assert_eq!(&lens[..2], &[3, 2]);
    }

    let mut dst = [0u8; 3];
    assert_eq!(s.take_rx(1, &mut dst, &mut c, false), 3);
    assert_eq!(&dst, b"abc");
    assert_eq!(s.packet_marks_ahead(1), (true, true, 2));

    // maybe_reset draws Fault::RESET before draining.
    s.set_faults(NetFaults::NONE.with_reset(1_000_000));
    let mut rc = Chooser::seeded(1);
    assert!(s.maybe_reset(1, &mut rc));
    assert_eq!(s.recv_state(1), RecvState::Reset);
    assert_eq!(s.counters().reset(), 1);
}

#[test]
fn rate_based_stream_faults_inject_and_count() {
    let mut s = Sockets::new(NetConfig::BASE.with_sockets_max(4));
    let mut c = Chooser::seeded(7);
    assert_eq!(s.listen(0, ADDR, false), Ok(()));

    s.set_faults(NetFaults::NONE.with_connect_refused(1_000_000));
    assert_eq!(
        s.connect(2, ADDR, 0, &mut c),
        Err(NetError::ConnectionRefused)
    );
    assert_eq!(s.counters().connect_refused(), 1);

    s.set_faults(NetFaults::NONE);
    assert_eq!(s.connect(2, ADDR, 0, &mut c), Err(NetError::WouldBlock));
    assert_eq!(s.accept(0, 1), Ok(()));

    s.set_faults(NetFaults::NONE.with_short_send(1_000_000));
    let out = s.send(2, b"abcdef", 0, &mut c).expect("short send");
    assert!((1..=6).contains(&out.bytes()));
    assert_eq!(s.counters().short_send(), 1);

    s.set_faults(NetFaults::NONE.with_bit_flip(1_000_000));
    let orig = b"zzzzzz";
    let sent = s.send(2, orig, 0, &mut c).expect("bit flip").bytes();
    assert_eq!(sent, 6);
    assert_eq!(s.counters().bit_flip(), 1);
    let mut got = [0u8; 32];
    s.set_faults(NetFaults::NONE.with_partial_recv(1_000_000));
    let r = s.recv(1, &mut got, 0, &mut c).expect("partial recv");
    assert!((1..=out.bytes() + 6).contains(&r));
    assert_eq!(s.counters().partial_recv(), 1);

    // Drain remaining bytes and verify the bit-flipped segment differs by one bit.
    s.set_faults(NetFaults::NONE);
    let mut total = r;
    if total < out.bytes() + 6 {
        total += s.recv(1, &mut got[total..], 0, &mut c).expect("rest");
    }
    let flipped = &got[out.bytes()..total];
    let diff_bits: u32 = flipped
        .iter()
        .zip(orig.iter())
        .map(|(a, b)| (a ^ b).count_ones())
        .sum();
    assert_eq!(diff_bits, 1);

    s.set_faults(NetFaults::NONE.with_reset(1_000_000));
    assert_eq!(s.send(2, b"x", 0, &mut c), Err(NetError::ConnectionReset));
    assert_eq!(s.counters().reset(), 1);
}

#[test]
fn scripted_stream_faults_and_bit_flip_directions() {
    let mut s = Sockets::new(NetConfig::BASE.with_sockets_max(4));
    let mut c = Chooser::seeded(1);
    assert_eq!(s.listen(0, ADDR, false), Ok(()));
    assert_eq!(s.connect(2, ADDR, 0, &mut c), Err(NetError::WouldBlock));
    assert_eq!(s.accept(0, 1), Ok(()));

    // Overwrite an unused placed fault when the table is at capacity (cap = 1).
    let mut one = Sockets::new(NetConfig::BASE.with_sockets_max(4).with_placed_faults(1));
    assert_eq!(one.place(5, PlacedNetFault::Fail), Ok(()));
    assert_eq!(one.place(5, PlacedNetFault::ShortSend), Ok(()));
    assert_eq!(s.place(5, PlacedNetFault::Fail), Ok(()));
    assert_eq!(s.place(5, PlacedNetFault::ShortSend), Ok(()));
    let mut sc = Chooser::scripted(Script::new(&[1], 0));
    assert_eq!(s.send(2, b"abcdef", 5, &mut sc).expect("short").bytes(), 5);

    // Placed BitFlip on 0x00 and 0xff pins bit shift and XOR (n=4 -> idx 2, bit 4=16).
    assert_eq!(s.place(6, PlacedNetFault::BitFlip), Ok(()));
    sc = Chooser::scripted(Script::new(&[2, 2], 0));
    assert_eq!(s.send(2, &[0u8; 4], 6, &mut sc).expect("flip0").bytes(), 4);
    assert_eq!(s.place(7, PlacedNetFault::BitFlip), Ok(()));
    sc = Chooser::scripted(Script::new(&[1, 2], 0));
    assert_eq!(
        s.send(2, &[0xffu8; 4], 7, &mut sc).expect("flipff").bytes(),
        4
    );
    let mut buf = [0u8; 16];
    assert_eq!(s.recv(1, &mut buf[..13], 0, &mut c), Ok(13));
    assert_eq!(&buf[5..9], &[0, 0, 16, 0]);
    assert_eq!(&buf[9..13], &[0xff, 0xff, 0xff, 0xff ^ 16]);

    // Rate-based ShortSend, BitFlip, and PartialRecv formulas.
    s.set_faults(NetFaults::NONE.with_short_send(500_000));
    sc = Chooser::scripted(Script::new(&[1, 2], 1));
    assert_eq!(
        s.send(2, b"abcdef", 0, &mut sc).expect("rate ss").bytes(),
        4
    );
    s.set_faults(NetFaults::NONE.with_bit_flip(500_000));
    sc = Chooser::scripted(Script::new(&[1, 0, 2], 1));
    assert_eq!(
        s.send(2, &[0u8; 3], 0, &mut sc).expect("rate bf").bytes(),
        3
    );
    s.set_faults(NetFaults::NONE.with_partial_recv(500_000));
    sc = Chooser::scripted(Script::new(&[1, 2], 1));
    assert_eq!(s.recv(1, &mut buf[..7], 0, &mut sc), Ok(4));
    assert_eq!(&buf[..4], b"abcd");
    s.set_faults(NetFaults::NONE);
    assert_eq!(s.recv(1, &mut buf[..3], 0, &mut c), Ok(3));
    assert_eq!(&buf[..3], &[16, 0, 0]);

    // Placed PartialRecv on n=6: 0 -> 1, 1 -> 5.
    assert_eq!(s.send(2, b"123456", 0, &mut c).expect("fill").bytes(), 6);
    assert_eq!(s.place(8, PlacedNetFault::PartialRecv), Ok(()));
    sc = Chooser::scripted(Script::new(&[0], 0));
    assert_eq!(s.recv(1, &mut buf[..6], 8, &mut sc), Ok(1));
    assert_eq!(s.place(9, PlacedNetFault::PartialRecv), Ok(()));
    sc = Chooser::scripted(Script::new(&[1], 0));
    assert_eq!(s.recv(1, &mut buf[..5], 9, &mut sc), Ok(4));
}

#[test]
fn recv_state_take_rx_and_reset_pair_edge_cases() {
    let mut s = Sockets::new(NetConfig::BASE.with_sockets_max(4));
    let mut c = Chooser::seeded(4);
    assert_eq!(s.listen(0, ADDR, false), Ok(()));
    assert_eq!(s.connect(2, ADDR, 0, &mut c), Err(NetError::WouldBlock));
    assert_eq!(s.accept(0, 1), Ok(()));

    // EOF via peer_wr_shut alone.
    assert_eq!(s.shutdown(2, ultrastate_sim::Shut::Write), Ok(()));
    assert_eq!(s.recv_state(1), RecvState::Eof);

    // Silent cut hides queued bytes while peer is open, then EOF/Data after peer close.
    assert_eq!(s.send(1, b"abcd", 0, &mut c).expect("to 2").bytes(), 4);
    assert_eq!(s.cut_silent(1..2, ADDR), Ok(()));
    assert_eq!(s.recv_state(2), RecvState::Empty);
    assert_eq!(s.close(1), Ok(()));
    assert_eq!(s.recv_state(2), RecvState::Data(4));

    // take_rx with apply_partial=false skips fault draw even at rate 1_000_000.
    s.set_faults(NetFaults::NONE.with_partial_recv(1_000_000));
    let mut sc = Chooser::scripted(Script::new(&[], 0));
    let mut dst = [0u8; 4];
    assert_eq!(s.take_rx(2, &mut dst, &mut sc, false), 4);
    assert_eq!(&dst, b"abcd");
    assert_eq!(s.recv_state(2), RecvState::Eof);

    // take_rx with apply_partial=true uses 1 + below(n).
    assert_eq!(s.connect(3, ADDR, 0, &mut c), Err(NetError::WouldBlock));
    assert_eq!(s.accept(0, 1), Ok(()));
    assert_eq!(s.send(3, b"wxyz", 0, &mut c).expect("to 1").bytes(), 4);
    s.set_faults(NetFaults::NONE.with_partial_recv(500_000));
    sc = Chooser::scripted(Script::new(&[1, 2], 1));
    assert_eq!(s.take_rx(1, &mut dst, &mut sc, true), 3);
    assert_eq!(&dst[..3], b"wxy");

    // maybe_reset on closed-peer socket does not reset unrelated slot 0.
    s.set_faults(NetFaults::NONE.with_reset(1_000_000));
    assert!(s.maybe_reset(2, &mut c));
    assert_eq!(s.recv_state(2), RecvState::Reset);
    assert_eq!(s.recv_state(1), RecvState::Data(1));
    assert_eq!(s.recv_state(0), RecvState::NotOpen);
    s.set_faults(NetFaults::NONE);
    assert_eq!(s.accept(0, 2), Err(NetError::WouldBlock));
}
