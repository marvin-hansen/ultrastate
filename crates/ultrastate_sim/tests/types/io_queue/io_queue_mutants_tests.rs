// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Targeted mutant-killing tests for [`IoQueue`] edge conditions, gather slot
//! indexing, canonical tie-breaking, and fault-gated polling.

use super::io_queue_tests::world;
use ultrastate_sim::{
    Asked, Chooser, Digest, Digester, Fault, IoOp, IoQueue, IoResult, OpenFlags, QueueConfig,
    Script,
};

const RW: OpenFlags = OpenFlags::NONE
    .with_read(true)
    .with_write(true)
    .with_create(true);

fn digest_of(q: &IoQueue) -> u128 {
    let mut d = Digester::new();
    q.digest(&mut d);
    d.digest()
}

fn digest_ids_of(q: &IoQueue) -> u128 {
    let mut d = Digester::new();
    q.digest_with_op_ids(&mut d);
    d.digest()
}

#[test]
fn is_empty_exact_arena_fit_and_zero_rate_with_fault_budget() {
    let (mut d, mut s, mut q) = world();
    let mut rx = [0u8; 16];
    d.open(0, b"/m", RW, 0).unwrap();

    let w1 = q
        .submit(IoOp::Write {
            handle: 0,
            at: 0,
            data: &[1u8; 64],
        })
        .unwrap();
    assert!(!q.is_empty());
    // Remaining arena capacity is exactly 64 bytes (128 - 64).
    let w2 = q
        .submit(IoOp::Write {
            handle: 0,
            at: 64,
            data: &[2u8; 64],
        })
        .unwrap();
    assert_eq!(q.arena_used(), 128);
    assert_ne!(w1, w2);

    // Fault budget = 1 ensures Fault::DELAY / Fault::REORDER would be asked if
    // either zero-rate guard mutated `>` to `>=`.
    let mut c = Chooser::scripted(Script::new(&[0], 1));
    assert!(q.poll(&mut d, &mut s, &mut rx, &mut c).is_some());
    assert!(c.script().unwrap().asked().iter().all(|dec| {
        dec.asked() != Asked::Fault(Fault::DELAY) && dec.asked() != Asked::Fault(Fault::REORDER)
    }));
}

#[test]
fn reorder_rate_selects_non_first_among_three_ready_ops() {
    let (mut d, mut s, mut q) = world();
    let mut rx = [0u8; 16];
    d.open(0, b"/r3", RW, 0).unwrap();
    let mut ids = Vec::new();
    for i in 0..3u64 {
        ids.push(
            q.submit(IoOp::Write {
                handle: 0,
                at: i,
                data: &[i as u8],
            })
            .unwrap(),
        );
    }
    let mut picked = Vec::new();
    for pick in [0u16, 1u16] {
        let mut qx = q.clone();
        qx.set_reorder_rate(1_000_000);
        // Reorder fires (1), Pick(2) = `pick` -> canonical index `1 + pick`.
        let mut c = Chooser::scripted(Script::new(&[1, pick], 1));
        picked.push(qx.poll(&mut d, &mut s, &mut rx, &mut c).unwrap().0);
        assert_eq!(c.script().unwrap().asked()[1].answers(), 2);
    }
    // Without reorder (0), index 0 runs; pick=0 runs index 1, pick=1 runs index 2.
    let mut q0 = q.clone();
    q0.set_reorder_rate(500_000);
    let mut c0 = Chooser::scripted(Script::new(&[0], 1));
    let idx0 = q0.poll(&mut d, &mut s, &mut rx, &mut c0).unwrap().0;
    assert_ne!(picked[0], idx0);
    assert_ne!(picked[1], idx0);
    assert_ne!(picked[0], picked[1]);
    assert!(ids.contains(&idx0) && ids.contains(&picked[0]) && ids.contains(&picked[1]));
}

#[test]
fn gather_table_uses_nonzero_slot_indices_accurately() {
    let (mut d, mut s, mut q) = world();
    let mut rx = [0u8; 16];
    let mut c = Chooser::seeded(5);
    d.open(0, b"/g", RW, 0).unwrap();

    // Occupy slots 0 and 1 so WriteGather sits in slots 2 and 3.
    let d0 = q.submit(IoOp::Sync { handle: 0 }).unwrap();
    let d1 = q.submit(IoOp::Sync { handle: 0 }).unwrap();
    let p_a: [&[u8]; 2] = [b"ab", b"cde"];
    let p_b: [&[u8]; 2] = [b"x", b"yz"];
    let g2 = q
        .submit(IoOp::WriteGather {
            handle: 0,
            at: 0,
            pieces: &p_a,
        })
        .unwrap();
    let g3 = q
        .submit(IoOp::WriteGather {
            handle: 0,
            at: 5,
            pieces: &p_b,
        })
        .unwrap();
    let mut q_alt = IoQueue::new(q.config());
    let _ag = q_alt.submit(IoOp::WriteGather {
        handle: 0,
        at: 0,
        pieces: &[b"abc", b"de"],
    });
    assert_ne!(digest_of(&q), digest_of(&q_alt));
    assert_eq!(q.cancel(d0), Ok(()));
    assert_eq!(q.cancel(d1), Ok(()));
    let mut q_same = IoQueue::new(q.config());
    let _sg2 = q_same.submit(IoOp::WriteGather {
        handle: 0,
        at: 0,
        pieces: &p_a,
    });
    let _sg3 = q_same.submit(IoOp::WriteGather {
        handle: 0,
        at: 5,
        pieces: &p_b,
    });
    assert_eq!(digest_of(&q), digest_of(&q_same));

    while q.pending() > 0 {
        let (id, res) = q.poll(&mut d, &mut s, &mut rx, &mut c).unwrap();
        let want = if id == g2 { 5 } else { 3 };
        assert!(id == g2 || id == g3);
        assert_eq!(res, Ok(IoResult::Bytes(want)));
    }
    assert_eq!(d.read(0, 0, &mut rx[..8], 0, &mut c).unwrap(), 8);
    assert_eq!(&rx[..8], b"abcdexyz");
}

#[test]
fn canonical_tie_break_multiplicity_and_digest_with_op_ids_ordering() {
    let op_a = IoOp::Write {
        handle: 0,
        at: 0,
        data: b"aa",
    };
    let op_b = IoOp::Write {
        handle: 0,
        at: 4,
        data: b"bb",
    };
    // Same active_count (3) and same hash set {h_a, h_b}, differing multiplicities.
    let (mut q_aab, mut q_abb, mut q_aba) = (
        IoQueue::new(QueueConfig::BASE),
        IoQueue::new(QueueConfig::BASE),
        IoQueue::new(QueueConfig::BASE),
    );
    for op in [op_a, op_a, op_b] {
        let _id = q_aab.submit(op).unwrap();
    }
    for op in [op_a, op_b, op_b] {
        let _id = q_abb.submit(op).unwrap();
    }
    for op in [op_a, op_b, op_a] {
        let _id = q_aba.submit(op).unwrap();
    }
    assert_ne!(digest_of(&q_aab), digest_of(&q_abb));
    assert_eq!(digest_of(&q_aab), digest_of(&q_aba));
    let mut q_aaa = IoQueue::new(QueueConfig::BASE);
    for op in [op_a, op_a, op_a] {
        let _id = q_aaa.submit(op).unwrap();
    }
    assert_ne!(digest_of(&q_aaa), digest_of(&q_aab));

    // Same next_op_id with different active op lists.
    let (mut id1, mut id2) = (
        IoQueue::new(QueueConfig::BASE),
        IoQueue::new(QueueConfig::BASE),
    );
    let _x1 = id1.submit(op_a).unwrap();
    let _x2 = id1.submit(op_b).unwrap();
    let _y1 = id2.submit(op_a).unwrap();
    let _y2 = id2.submit(IoOp::Sync { handle: 0 }).unwrap();
    assert_ne!(digest_ids_of(&id1), digest_ids_of(&id2));

    // Identical ops in swapped physical slots still poll lower op_id first.
    let (mut d, mut s, mut q_swap) = world();
    let mut rx = [0u8; 8];
    d.open(0, b"/sw", RW, 0).unwrap();
    let t0 = q_swap.submit(IoOp::Close { handle: 9 }).unwrap();
    let t1 = q_swap.submit(IoOp::Close { handle: 8 }).unwrap();
    assert_eq!(q_swap.cancel(t1), Ok(()));
    let low_id = q_swap.submit(op_a).unwrap(); // occupies slot 1
    assert_eq!(q_swap.cancel(t0), Ok(()));
    let high_id = q_swap.submit(op_a).unwrap(); // occupies slot 0
    assert!(low_id < high_id);
    let mut c0 = Chooser::scripted(Script::new(&[0], 0));
    assert_eq!(
        q_swap.poll(&mut d, &mut s, &mut rx, &mut c0).unwrap().0,
        low_id
    );
    assert_eq!(
        q_swap.poll(&mut d, &mut s, &mut rx, &mut c0).unwrap().0,
        high_id
    );
}

#[test]
fn digest_with_op_ids_is_order_independent_for_same_pairs() {
    let op_a = IoOp::Write {
        handle: 0,
        at: 0,
        data: b"11",
    };
    let op_b = IoOp::Write {
        handle: 0,
        at: 1,
        data: b"22",
    };
    let op_c = IoOp::Sync { handle: 0 };
    // Build two queues with identical (op_id, op) sets in different physical slots.
    let mut q1 = IoQueue::new(QueueConfig::BASE);
    let _a1 = q1.submit(op_a).unwrap();
    let _b1 = q1.submit(op_b).unwrap();
    let _c1 = q1.submit(op_c).unwrap();
    let mut q2 = IoQueue::new(QueueConfig::BASE);
    let _a2 = q2.submit(op_a).unwrap();
    let _b2 = q2.submit(op_b).unwrap();
    let _c2 = q2.submit(op_c).unwrap();
    assert_eq!(digest_ids_of(&q1), digest_ids_of(&q2));
    // Swapping two ops under the same op_ids must change digest_with_op_ids.
    let mut q3 = IoQueue::new(QueueConfig::BASE);
    let _b3 = q3.submit(op_b).unwrap();
    let _a3 = q3.submit(op_a).unwrap();
    let _c3 = q3.submit(op_c).unwrap();
    assert_ne!(digest_ids_of(&q1), digest_ids_of(&q3));

    // Pigeonhole: among {A,B}, {A,C}, {B,C}, two share the maximum hash and
    // differ on the lower hash; `<` -> `>` drops non-max hashes and collides.
    let make_pair = |x: IoOp<'_>, y: IoOp<'_>| {
        let mut q = IoQueue::new(QueueConfig::BASE);
        let _i1 = q.submit(x).unwrap();
        let _i2 = q.submit(y).unwrap();
        digest_of(&q)
    };
    let (dab, dac, dbc) = (
        make_pair(op_a, op_b),
        make_pair(op_a, op_c),
        make_pair(op_b, op_c),
    );
    assert!(dab != dac && dab != dbc && dac != dbc);
}

#[test]
fn power_loss_single_mutation_consumes_no_pick_draw_from_seeded_chooser() {
    let (mut d, mut s, mut q) = world();
    d.open(0, b"/p1", RW, 0).unwrap();
    d.open(
        1,
        b"/",
        OpenFlags::NONE.with_read(true).with_directory(true),
        0,
    )
    .unwrap();
    d.sync(1, 0, &mut Chooser::seeded(1)).unwrap();
    let _w = q
        .submit(IoOp::Write {
            handle: 0,
            at: 0,
            data: b"x",
        })
        .unwrap();
    let mut c = Chooser::seeded(7);
    q.power_loss(&mut d, &mut s, &mut c);
    // Only Odds(2) for the single write should have been drawn (no Pick(1)).
    let mut expected = Chooser::seeded(7);
    let _odds: u64 = expected.below(ultrastate_sim::Kind::Odds, 2);
    assert_eq!(c, expected);
}
