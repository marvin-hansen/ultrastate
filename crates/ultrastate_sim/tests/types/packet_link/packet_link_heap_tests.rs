// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Flight heap ordering, ring wrap-around, and canonical flight-digest tests
//! for [`PacketLink`].

use ultrastate_sim::{
    Chooser, Digest, Digester, End, PacketFaults, PacketLink, PacketSizes, Script,
};

fn digest_of(link: &PacketLink) -> u128 {
    let mut d = Digester::new();
    link.digest(&mut d);
    d.digest()
}

#[test]
fn flight_heap_sifts_descending_delays_and_ring_wraps_cleanly() {
    let sizes = PacketSizes::new(8, 16)
        .with_queue(4)
        .with_latency_ns(100)
        .with_reorder_ns(2_000);
    let faults = PacketFaults::NONE
        .with_delay(500_000, 1_000)
        .with_reorder(500_000);
    // 6 packets at t=0 with due times [3100, 2600, 2100, 1100, 600, 100]:
    // exercises flight_push sift-up across indices 0..=5 and flight_pop sift-down.
    let answers = [1, 1, 1, 1, 2, 1, 0, 1, 1, 1, 0, 1, 2, 0, 0, 0];
    let mut link =
        PacketLink::with_chooser(Chooser::scripted(Script::new(&answers, 7)), faults, sizes);
    assert_eq!(link.next_len(End::B), None);
    for id in 0u8..6 {
        let end = if id < 4 { End::A } else { End::B };
        assert_eq!(link.send(end, &[id; 4]), Ok(()));
    }
    link.turn(0);

    let mut got = Vec::new();
    let mut buf = [0u8; 16];
    let mut now = 0;
    while let Some(due) = link.next_due(now) {
        now = due;
        link.turn(now);
        for end in [End::B, End::A] {
            while let Some(len) = link.recv(end, &mut buf) {
                assert_eq!(len, 4);
                got.push((now, buf[0]));
            }
        }
    }
    assert_eq!(
        got,
        vec![
            (100, 5),
            (600, 4),
            (1_100, 3),
            (2_100, 2),
            (2_600, 1),
            (3_100, 0),
        ]
    );
}

#[test]
fn flight_digest_is_order_independent_and_covers_all_slots_and_rings() {
    let sizes = PacketSizes::new(6, 16).with_queue(3).with_latency_ns(100);
    let faults = PacketFaults::NONE.with_delay(500_000, 1_000);

    // Link A launches due times [1100, 100, 600]; Link B launches [100, 600, 1100].
    // Same logical in-flight packets, different heap layouts and order ids.
    let ans_a = [1, 1, 0, 1, 2];
    let ans_b = [0, 1, 2, 1, 1];
    let mut a = PacketLink::with_chooser(Chooser::scripted(Script::new(&ans_a, 2)), faults, sizes);
    let mut b = PacketLink::with_chooser(Chooser::scripted(Script::new(&ans_b, 2)), faults, sizes);
    for p in [b"p5", b"p1", b"p3"] {
        assert_eq!(a.send(End::A, p), Ok(()));
    }
    for p in [b"p1", b"p3", b"p5"] {
        assert_eq!(b.send(End::A, p), Ok(()));
    }
    a.turn(0);
    b.turn(0);
    let mut c = PacketLink::with_chooser(Chooser::scripted(Script::new(&ans_b, 2)), faults, sizes);
    for p in [b"p1", b"pX", b"p5"] {
        assert_eq!(c.send(End::A, p), Ok(()));
    }
    c.turn(0);
    assert_eq!(digest_of(&a), digest_of(&b));
    assert_ne!(digest_of(&b), digest_of(&c));

    // Advance slot allocation past index 2 and wrap tx[0] ring head.
    let mut r1 = PacketLink::new(3, PacketFaults::NONE, PacketSizes::new(5, 16).with_queue(4));
    let mut r2 = PacketLink::new(3, PacketFaults::NONE, PacketSizes::new(5, 16).with_queue(4));
    let mut r3 = PacketLink::new(3, PacketFaults::NONE, PacketSizes::new(5, 16).with_queue(4));
    let mut buf = [0u8; 16];
    assert_eq!(r1.send(End::A, b"pad"), Ok(()));
    r1.turn(0);
    r1.turn(100_000);
    assert_eq!(r1.recv(End::B, &mut buf), Some(3));
    for (r, third) in [(&mut r1, b"cc"), (&mut r2, b"cC"), (&mut r3, b"cc")] {
        assert_eq!(r.send(End::A, b"aa"), Ok(()));
        assert_eq!(r.send(End::A, b"bb"), Ok(()));
        assert_eq!(r.send(End::A, third), Ok(()));
    }
    assert_eq!(digest_of(&r1), digest_of(&r3));
    assert_ne!(digest_of(&r1), digest_of(&r2));
}

#[test]
fn equal_due_fifo_next_due_both_ends_and_parent_index_edges() {
    // 3 packets at identical due time pin next_order += 1 vs *= 1.
    let mut fifo = PacketLink::new(4, PacketFaults::NONE, PacketSizes::new(4, 8));
    for p in [b"p0", b"p1", b"p2"] {
        assert_eq!(fifo.send(End::A, p), Ok(()));
    }
    // Queue on both ends with empty flight to pin tx[0].len() + tx[1].len() vs -.
    let mut both = PacketLink::new(4, PacketFaults::NONE, PacketSizes::new(4, 8));
    assert_eq!(both.send(End::A, b"a"), Ok(()));
    assert_eq!(both.send(End::B, b"b"), Ok(()));
    assert_eq!(both.next_due(50), Some(50));

    fifo.turn(0);
    fifo.turn(100_000);
    let mut buf = [0u8; 8];
    for expected in [b"p0", b"p1", b"p2"] {
        assert_eq!(fifo.recv(End::B, &mut buf), Some(2));
        assert_eq!(&buf[..2], expected);
    }

    // Kills flight_push parent `/` -> `%` with due times [0, 1000, 200, 400, 1200].
    let s1 = PacketSizes::new(8, 16)
        .with_queue(8)
        .with_latency_ns(0)
        .with_reorder_ns(1_000);
    let f1 = PacketFaults::NONE
        .with_delay(500_000, 400)
        .with_reorder(500_000);
    let a1 = [0, 0, 0, 1, 1, 2, 0, 1, 1, 0, 1, 2, 1, 1, 1, 1];
    let mut l1 = PacketLink::with_chooser(Chooser::scripted(Script::new(&a1, 7)), f1, s1);
    for id in 0u8..6 {
        assert_eq!(l1.send(End::A, &[id]), Ok(()));
    }
    l1.turn(0);
    let mut got1 = Vec::new();
    while let Some(len) = l1.recv(End::B, &mut buf) {
        assert_eq!(len, 1);
        got1.push((0, buf[0]));
    }
    let mut now = 0;
    while let Some(due) = l1.next_due(now) {
        now = due;
        l1.turn(now);
        while let Some(len) = l1.recv(End::B, &mut buf) {
            assert_eq!(len, 1);
            got1.push((now, buf[0]));
        }
    }
    assert_eq!(
        got1,
        vec![
            (0, 0),
            (200, 2),
            (400, 3),
            (1_000, 1),
            (1_200, 4),
            (1_400, 5)
        ]
    );
}

#[test]
fn flight_push_parent_subtraction_edge() {
    // Kills flight_push parent `-` -> `/` with [100, 300, 1300, 500, 1100, 1500] + [350, 1550x4].
    let s2 = PacketSizes::new(12, 16)
        .with_queue(12)
        .with_latency_ns(100)
        .with_reorder_ns(1_000);
    let f1 = PacketFaults::NONE
        .with_delay(500_000, 400)
        .with_reorder(500_000);
    let mut buf = [0u8; 8];
    let a2 = [
        0, 0, 1, 2, 0, 1, 2, 1, 1, 1, 0, 0, 1, 1, 1, 1, 1, 2, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
    ];
    let mut l2 = PacketLink::with_chooser(Chooser::scripted(Script::new(&a2, 16)), f1, s2);
    for id in 0u8..6 {
        assert_eq!(l2.send(End::A, &[id]), Ok(()));
    }
    l2.turn(0);
    for id in 6u8..11 {
        assert_eq!(l2.send(End::A, &[id]), Ok(()));
    }
    l2.turn(50);
    let mut got2 = Vec::new();
    let mut now = 50;
    while let Some(due) = l2.next_due(now) {
        now = due;
        l2.turn(now);
        while let Some(len) = l2.recv(End::B, &mut buf) {
            assert_eq!(len, 1);
            got2.push((now, buf[0]));
        }
    }
    assert_eq!(
        got2,
        vec![
            (100, 0),
            (300, 1),
            (350, 6),
            (500, 3),
            (1_100, 4),
            (1_300, 2),
            (1_500, 5),
            (1_550, 7),
            (1_550, 8),
            (1_550, 9),
            (1_550, 10),
        ]
    );
}
