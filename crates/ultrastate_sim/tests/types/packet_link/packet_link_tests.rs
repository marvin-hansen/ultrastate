// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from longshore's simulator (`longshore_sim`), Apache-2.0;
// see NOTICE.

//! Tests for [`PacketLink`], [`PacketSizes`], [`PacketFaults`],
//! [`PacketCounts`], scripted choosers, and canonical [`Digest`].

use ultrastate_sim::{
    Chooser, Digest, Digester, End, PacketCounts, PacketError, PacketFaults, PacketLink,
    PacketSizes, Script,
};

const MAX: usize = 256;
const LATENCY: u64 = 100_000;
const HOLD: u64 = 1_000_000;

fn fill(into: &mut [u8; MAX], from: End, id: u64) -> usize {
    let len = 9 + (id as usize * 7) % (MAX - 9);
    into[..8].copy_from_slice(&id.to_le_bytes());
    into[8] = u8::from(from == End::B);
    for (at, b) in into[9..len].iter_mut().enumerate() {
        *b = (at as u8).wrapping_mul(13) ^ (id as u8);
    }
    len
}

fn number(got: &[u8], at: End) -> u64 {
    let mut id = [0; 8];
    id.copy_from_slice(&got[..8]);
    let id = u64::from_le_bytes(id);
    let mut same = [0; MAX];
    let len = fill(&mut same, at.other(), id);
    assert_eq!(got, &same[..len], "packet {id} corrupted or misrouted");
    id
}

fn stream(seed: u64, faults: PacketFaults, count: u64) -> (Vec<(u64, u64)>, PacketLink) {
    let mut link = PacketLink::new(seed, faults, PacketSizes::new(64, MAX as u32));
    let mut got = Vec::with_capacity(2 * count as usize);
    let (mut packet, mut into) = ([0; MAX], [0; MAX]);
    let mut now = 0;
    let mut drain = |on: &mut PacketLink, at: u64, seen: &mut Vec<(u64, u64)>| {
        on.turn(at);
        while let Some(len) = on.recv(End::B, &mut into) {
            seen.push((number(&into[..len], End::B), at));
        }
    };
    for id in 0..count {
        let len = fill(&mut packet, End::A, id);
        assert_eq!(link.send(End::A, &packet[..len]), Ok(()));
        drain(&mut link, now, &mut got);
        now += 10_000;
    }
    while let Some(due) = link.next_due(now) {
        now = due;
        drain(&mut link, now, &mut got);
    }
    (got, link)
}

fn digest_of(link: &PacketLink) -> u128 {
    let mut d = Digester::new();
    link.digest(&mut d);
    d.digest()
}

#[test]
fn sizes_faults_and_counts_getters() {
    let sizes = PacketSizes::new(16, 128)
        .with_queue(8)
        .with_latency_ns(50)
        .with_reorder_ns(500);
    assert_eq!(sizes.slots(), 16);
    assert_eq!(sizes.queue(), 8);
    assert_eq!(sizes.packet_max(), 128);
    assert_eq!(sizes.latency_ns(), 50);
    assert_eq!(sizes.reorder_ns(), 500);

    let faults = PacketFaults::NONE
        .with_loss(1)
        .with_duplicate(2)
        .with_reorder(3)
        .with_delay(4, 500);
    assert_eq!(faults.loss(), 1);
    assert_eq!(faults.duplicate(), 2);
    assert_eq!(faults.reorder(), 3);
    assert_eq!(faults.delay(), 4);
    assert_eq!(faults.delay_max_ns(), 500);

    let c = PacketCounts::default();
    assert_eq!(
        (
            c.sent(),
            c.duplicated(),
            c.lost(),
            c.overrun(),
            c.received(),
            c.held_back(),
            c.delayed(),
            c.places(),
        ),
        (0, 0, 0, 0, 0, 0, 0, [0, 0, 0, 0])
    );
}

#[test]
fn fault_free_ordered_delivery() {
    let (got, link) = stream(1, PacketFaults::NONE, 100);
    assert_eq!(got.len(), 100);
    for (at, (id, when)) in got.iter().enumerate() {
        assert_eq!(*id, at as u64);
        assert!(*when >= *id * 10_000 + LATENCY);
        assert!(*when < *id * 10_000 + LATENCY + 10_000);
    }
    assert_eq!(link.counts().places(), [64, 0, 0, 0]);
}

#[test]
fn loss_duplicate_reorder_and_delay_work_and_replay() {
    let (got_loss, loss_link) = stream(2, PacketFaults::NONE.with_loss(100_000), 2_000);
    assert!(loss_link.counts().lost() > 0);
    assert_eq!(got_loss.len() as u64 + loss_link.counts().lost(), 2_000);
    assert!(got_loss.windows(2).all(|w| w[0].0 < w[1].0));

    let (got_dup, dup_link) = stream(3, PacketFaults::NONE.with_duplicate(100_000), 2_000);
    assert!(dup_link.counts().duplicated() > 0);
    assert_eq!(got_dup.len() as u64, 2_000 + dup_link.counts().duplicated());
    assert!(got_dup.windows(3).all(|w| w[0].0 != w[2].0));

    let (got_re, re_link) = stream(4, PacketFaults::NONE.with_reorder(100_000), 2_000);
    assert!(re_link.counts().held_back() > 0);
    assert_eq!(got_re.len(), 2_000);
    assert!(got_re.windows(2).any(|w| w[0].0 > w[1].0));
    assert_eq!(PacketSizes::new(64, MAX as u32).reorder_ns(), HOLD);

    let (got_d, d_link) = stream(5, PacketFaults::NONE.with_delay(100_000, 50_000), 2_000);
    assert!(d_link.counts().delayed() > 0);
    assert_eq!(got_d.len(), 2_000);

    let faults = PacketFaults::NONE
        .with_loss(100_000)
        .with_duplicate(100_000)
        .with_reorder(100_000)
        .with_delay(100_000, 50_000);
    let (_, a) = stream(7, faults, 500);
    let (_, b) = stream(7, faults, 500);
    assert_eq!(a.trace_hash(), b.trace_hash());
    assert_eq!(a.counts(), b.counts());
}

#[test]
fn full_queue_oversized_overrun_duplicate_full_and_trace_hash() {
    let mut link = PacketLink::new(
        10,
        PacketFaults::NONE,
        PacketSizes::new(3, 16).with_queue(1),
    );
    assert_eq!(link.send(End::A, &[0; 17]), Err(PacketError::TooLong));
    assert_eq!(link.send(End::A, &[1; 4]), Ok(()));
    assert_eq!(link.send(End::A, &[2; 4]), Err(PacketError::Full));
    link.turn(0);
    assert_eq!(link.send(End::B, &[3; 4]), Ok(()));
    assert_eq!(link.send(End::B, &[4; 4]), Err(PacketError::Full));
    link.turn(LATENCY);
    assert_eq!(link.send(End::A, &[5; 4]), Ok(()));
    link.turn(LATENCY);
    link.turn(2 * LATENCY);
    assert_eq!(link.counts().overrun(), 1);
    let mut buf = [0u8; 16];
    assert_eq!(link.next_len(End::B), Some(4));
    assert_eq!(link.recv(End::B, &mut buf[..3]), None);
    assert_eq!(link.recv(End::B, &mut buf), Some(4));
    assert_eq!(&buf[..4], &[1; 4]);
    assert_eq!(link.recv(End::B, &mut buf), None);

    // Duplicate that finds no free slot is skipped cleanly.
    let always_dup = PacketFaults::NONE.with_duplicate(1_000_000);
    let mut tight = PacketLink::new(10, always_dup, PacketSizes::new(2, 16));
    assert_eq!(tight.send(End::A, &[1; 4]), Ok(()));
    assert_eq!(tight.send(End::A, &[2; 4]), Ok(()));
    tight.turn(0);
    assert_eq!(tight.counts().duplicated(), 0);
    assert_eq!(tight.counts().places(), [0, 0, 2, 0]);
    tight.turn(LATENCY);
    assert_eq!(tight.recv(End::B, &mut buf), Some(4));
    assert_eq!(tight.recv(End::B, &mut buf), Some(4));

    // next_due never lies in the past and handles empty links.
    let mut due_link = PacketLink::new(8, PacketFaults::NONE, PacketSizes::new(4, 16));
    assert_eq!(due_link.next_due(0), None);
    assert_eq!(due_link.send(End::A, &[7; 4]), Ok(()));
    assert_eq!(due_link.next_due(50), Some(50));
    due_link.turn(50);
    assert_eq!(
        due_link.next_due(50 + LATENCY + 99),
        Some(50 + LATENCY + 99)
    );
    // Empty packet round trip.
    assert_eq!(due_link.send(End::B, &[]), Ok(()));
    due_link.turn(60);
    due_link.turn(60 + LATENCY);
    assert_eq!(due_link.recv(End::A, &mut buf[..0]), Some(0));
}

#[test]
fn trace_tells_which_packet_was_lost() {
    let mut first_lost = None;
    let mut second_lost = None;
    for seed in 0..400 {
        let mut link = PacketLink::new(
            seed,
            PacketFaults::NONE.with_loss(500_000),
            PacketSizes::new(4, 64),
        );
        assert_eq!(link.send(End::A, &[1; 20]), Ok(()));
        assert_eq!(link.send(End::A, &[2; 20]), Ok(()));
        link.turn(0);
        link.turn(LATENCY);
        let mut got = [0u8; 2];
        let mut buf = [0u8; 64];
        while let Some(len) = link.recv(End::B, &mut buf) {
            assert_eq!(len, 20);
            got[usize::from(buf[0] - 1)] = 1;
        }
        if got == [1, 0] {
            first_lost = Some(link.trace_hash());
        } else if got == [0, 1] {
            second_lost = Some(link.trace_hash());
        }
    }
    assert!(first_lost.is_some() && second_lost.is_some());
    assert_ne!(first_lost, second_lost);
}

#[test]
fn zero_rate_faults_ask_nothing_of_scripted_chooser() {
    let mut link = PacketLink::with_chooser(
        Chooser::scripted(Script::new(&[], 0)),
        PacketFaults::NONE,
        PacketSizes::new(4, 32),
    );
    assert_eq!(link.send(End::A, b"hello"), Ok(()));
    link.turn(0);
    link.turn(LATENCY);
    assert_eq!(link.chooser().script().map(|s| s.asked().len()), Some(0));
    let _c = link.chooser_mut();
    let mut buf = [0u8; 32];
    assert_eq!(link.recv(End::B, &mut buf), Some(5));
    assert_eq!(&buf[..5], b"hello");
}

#[test]
fn canonical_digest_ignores_free_stack_sequence_and_trace_history() {
    let sizes = PacketSizes::new(4, 32);
    let mut a = PacketLink::new(42, PacketFaults::NONE, sizes);
    let mut b = PacketLink::new(42, PacketFaults::NONE, sizes);
    let mut buf = [0u8; 32];

    // Advance `a` through extra send/recv cycles so its free stack, next_order,
    // next_number, counts, and trace hash all differ from `b`.
    for i in 0..3u8 {
        assert_eq!(a.send(End::A, &[i; 5]), Ok(()));
        a.turn(0);
        a.turn(LATENCY);
        assert_eq!(a.recv(End::B, &mut buf), Some(5));
    }

    // Now put the exact same logical queued, in-flight, and delivered packets
    // in both links.
    assert_eq!(a.send(End::A, b"deliv"), Ok(()));
    assert_eq!(b.send(End::A, b"deliv"), Ok(()));
    a.turn(0);
    b.turn(0);
    a.turn(LATENCY);
    b.turn(LATENCY);
    assert_eq!(a.send(End::B, b"fly1"), Ok(()));
    assert_eq!(b.send(End::B, b"fly1"), Ok(()));
    a.turn(10);
    b.turn(10);
    assert_eq!(a.send(End::A, b"fly2"), Ok(()));
    assert_eq!(b.send(End::A, b"fly2"), Ok(()));
    a.turn(20);
    b.turn(20);
    assert_eq!(a.send(End::A, b"txq"), Ok(()));
    assert_eq!(b.send(End::A, b"txq"), Ok(()));

    assert_ne!(a.trace_hash(), b.trace_hash());
    assert_ne!(a.counts().sent(), b.counts().sent());
    assert_eq!(digest_of(&a), digest_of(&b));

    // Changing one unread byte changes the digest.
    let mut c = PacketLink::new(42, PacketFaults::NONE, sizes);
    assert_eq!(c.send(End::A, b"deliW"), Ok(()));
    c.turn(0);
    c.turn(LATENCY);
    assert_eq!(c.send(End::B, b"fly1"), Ok(()));
    c.turn(10);
    assert_eq!(c.send(End::A, b"fly2"), Ok(()));
    c.turn(20);
    assert_eq!(c.send(End::A, b"txq"), Ok(()));
    assert_ne!(digest_of(&b), digest_of(&c));
}

#[test]
fn boundary_packet_size_counts_places_and_next_due_arithmetic() {
    let sizes = PacketSizes::new(10, 8).with_queue(4).with_latency_ns(500);
    let mut link = PacketLink::new(11, PacketFaults::NONE, sizes);
    let mut buf = [0u8; 8];

    // Exact packet_max length is accepted (kills `>` -> `>=`).
    assert_eq!(link.send(End::A, &[1u8; 8]), Ok(()));
    assert_eq!(link.send(End::A, &[2u8; 8]), Ok(()));
    assert_eq!(link.send(End::B, &[3u8; 8]), Ok(()));
    assert_eq!(link.counts().places(), [7, 3, 0, 0]);
    link.turn(1_000);
    assert_eq!(link.next_due(1_000), Some(1_500));
    assert_eq!(link.counts().places(), [7, 0, 3, 0]);

    // Queue 2 more on A and 1 more on B while 3 remain in flight.
    assert_eq!(link.send(End::A, b"aa"), Ok(()));
    assert_eq!(link.send(End::A, b"bb"), Ok(()));
    assert_eq!(link.send(End::B, b"cc"), Ok(()));
    assert_eq!(link.counts().places(), [4, 3, 3, 0]);

    // Turn past the first wave so delivered counts both ends (2 + 1 = 3).
    link.turn(1_500);
    assert_eq!(link.counts().places(), [4, 0, 3, 3]);
    assert_eq!(link.recv(End::B, &mut buf), Some(8));
    assert_eq!(link.recv(End::B, &mut buf), Some(8));
    assert_eq!(link.recv(End::A, &mut buf), Some(8));
    assert_eq!(link.counts().received(), 3);
    assert_eq!(link.counts().places(), [7, 0, 3, 0]);
    assert_eq!(link.next_due(1_500), Some(2_000));
    // Multiple launches check next_order += 1 vs *= 1 via FIFO delivery.
    link.turn(2_000);
    assert_eq!(link.recv(End::B, &mut buf), Some(2));
    assert_eq!(&buf[..2], b"aa");
    assert_eq!(link.recv(End::B, &mut buf), Some(2));
    assert_eq!(&buf[..2], b"bb");
    assert_eq!(link.recv(End::A, &mut buf), Some(2));
    assert_eq!(&buf[..2], b"cc");
    assert_eq!(link.counts().received(), 6);
}
