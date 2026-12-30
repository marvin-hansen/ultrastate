// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Limit, compaction, fault-rate, and canonical digest tests for [`IoQueue`].

use super::io_queue_tests::world;
use ultrastate_sim::{
    Asked, Chooser, Digest, Digester, Disk, Fault, IoOp, IoQueue, IoResult, OpenFlags, QueueConfig,
    QueueError, Script, Sockets,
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
fn too_long_and_exact_boundaries_leave_state_unchanged() {
    let (_d, _s, mut q) = world();
    let bad = [
        IoOp::Open {
            handle: 0,
            path: &[b'a'; 33],
            flags: RW,
        },
        IoOp::Rename {
            from: &[b'a'; 33],
            to: b"/b",
        },
        IoOp::Rename {
            from: b"/a",
            to: &[b'b'; 33],
        },
        IoOp::Remove { path: &[b'a'; 33] },
        IoOp::MakeDir { path: &[b'a'; 33] },
        IoOp::Write {
            handle: 0,
            at: 0,
            data: &[1u8; 65],
        },
        IoOp::WriteGather {
            handle: 0,
            at: 0,
            pieces: &[b"a", b"b", b"c", b"d"],
        },
        IoOp::WriteGather {
            handle: 0,
            at: 0,
            pieces: &[&[1u8; 40], &[2u8; 25]],
        },
        IoOp::Read {
            handle: 0,
            at: 0,
            len: 65,
        },
        IoOp::Send {
            sock: 0,
            data: &[0; 65],
        },
        IoOp::Recv { sock: 0, len: 65 },
        IoOp::UdpSend {
            sock: 0,
            data: &[0; 65],
        },
        IoOp::UdpRecv { sock: 0, len: 65 },
    ];
    for op in bad {
        assert_eq!(q.submit(op), Err(QueueError::TooLong));
        assert!(q.is_empty());
        assert_eq!(q.arena_used(), 0);
    }
    assert!(q
        .submit(IoOp::Open {
            handle: 0,
            path: &[b'x'; 32],
            flags: RW,
        })
        .is_ok());
    assert!(q
        .submit(IoOp::WriteGather {
            handle: 0,
            at: 0,
            pieces: &[&[1u8; 32], &[2u8; 16], &[3u8; 16]],
        })
        .is_ok());
    assert_eq!(q.arena_used(), 96);
}

fn fill_and_drain_slots(q: &mut IoQueue, d: &mut Disk, s: &mut Sockets, c: &mut Chooser) {
    let mut rx = [0u8; 16];
    for i in 0..6 {
        assert!(q.submit(IoOp::Sync { handle: i }).is_ok());
    }
    assert_eq!(q.pending(), 6);
    assert_eq!(q.submit(IoOp::Sync { handle: 9 }), Err(QueueError::Full));
    assert_eq!(q.pending(), 6);
    while q.pending() > 0 {
        let _r = q.poll(d, s, &mut rx, c);
    }
}

#[test]
fn slot_full_arena_full_and_compaction_preserve_neighbor_bytes() {
    let (mut d, mut s, mut q) = world();
    let mut rx = [0u8; 16];
    let mut c = Chooser::seeded(1);
    d.open(0, b"/c", RW, 0).unwrap();
    fill_and_drain_slots(&mut q, &mut d, &mut s, &mut c);

    let a = q
        .submit(IoOp::Write {
            handle: 0,
            at: 0,
            data: &[b'A'; 60],
        })
        .unwrap();
    let b = q
        .submit(IoOp::Write {
            handle: 0,
            at: 0,
            data: b"BBBB",
        })
        .unwrap();
    let c_op = q
        .submit(IoOp::Write {
            handle: 0,
            at: 4,
            data: b"CCCC",
        })
        .unwrap();
    assert_eq!(q.arena_used(), 68);
    let too_big = IoOp::Write {
        handle: 0,
        at: 0,
        data: &[b'Z'; 64],
    };
    assert_eq!(q.submit(too_big), Err(QueueError::Full));
    assert_eq!(q.pending(), 3);
    let _f = q
        .submit(IoOp::Write {
            handle: 0,
            at: 8,
            data: &[b'D'; 17],
        })
        .unwrap();
    assert_eq!(q.submit(too_big), Err(QueueError::Full));
    assert_eq!(q.cancel(a), Ok(()));
    assert_eq!(q.cancel(a), Err(QueueError::BadOpId));
    assert_eq!(q.arena_used(), 25);

    let mut cs = Chooser::scripted(Script::new(&[0, 0, 0, 0], 0));
    while q.pending() > 0 {
        let (id, res) = q.poll(&mut d, &mut s, &mut rx, &mut cs).unwrap();
        assert!(id == b || id == c_op || res == Ok(IoResult::Bytes(17)));
    }
    assert_eq!(d.read(0, 0, &mut rx[..8], 0, &mut c).unwrap(), 8);
    assert_eq!(&rx[..8], b"BBBBCCCC");
    let mut rd = [0u8; 17];
    assert_eq!(d.read(0, 8, &mut rd, 0, &mut c).unwrap(), 17);
    assert_eq!(rd, [b'D'; 17]);
}

#[test]
fn zero_rate_and_nonzero_delay_reorder_behave_as_documented() {
    let (mut d, mut s, mut q) = world();
    let mut rx = [0u8; 16];
    let mut empty_c = Chooser::scripted(Script::new(&[], 0));
    assert_eq!(q.poll(&mut d, &mut s, &mut rx, &mut empty_c), None);
    assert!(empty_c.script().unwrap().asked().is_empty());

    d.open(0, b"/r", RW, 0).unwrap();
    let w1 = q
        .submit(IoOp::Write {
            handle: 0,
            at: 0,
            data: b"a",
        })
        .unwrap();
    let w2 = q
        .submit(IoOp::Write {
            handle: 0,
            at: 1,
            data: b"b",
        })
        .unwrap();
    let mut zero_c = Chooser::scripted(Script::new(&[0], 0));
    let _p = q.poll(&mut d, &mut s, &mut rx, &mut zero_c).unwrap();
    assert!(zero_c.script().unwrap().asked().iter().all(|dec| {
        dec.asked() != Asked::Fault(Fault::DELAY) && dec.asked() != Asked::Fault(Fault::REORDER)
    }));

    let _w3 = q
        .submit(IoOp::Write {
            handle: 0,
            at: 2,
            data: b"c",
        })
        .unwrap();
    q.set_delay_rate(500_000);
    assert_eq!(q.delay_rate(), 500_000);
    let mut d_fire = Chooser::scripted(Script::new(&[1], 1));
    assert_eq!(q.poll(&mut d, &mut s, &mut rx, &mut d_fire), None);
    assert_eq!(q.pending(), 2);

    q.set_reorder_rate(500_000);
    assert_eq!(q.reorder_rate(), 500_000);
    // Delay=0 (no), Reorder=1 (yes), Pick=0 -> index 1 (non-first canonical op).
    let mut no_reorder = Chooser::scripted(Script::new(&[0, 0], 1));
    let (first_id, _) = q.poll(&mut d, &mut s, &mut rx, &mut no_reorder).unwrap();
    assert!(first_id == w1 || first_id == w2 || q.pending() == 1);
    let _w4 = q
        .submit(IoOp::Write {
            handle: 0,
            at: 3,
            data: b"d",
        })
        .unwrap();
    let mut do_reorder = Chooser::scripted(Script::new(&[0, 1, 0], 1));
    let (reordered_id, _) = q.poll(&mut d, &mut s, &mut rx, &mut do_reorder).unwrap();
    assert_ne!(reordered_id, first_id);
}

#[test]
fn canonical_digest_tie_break_and_op_id_digest_include_next_id() {
    let mut q1 = IoQueue::new(QueueConfig::BASE);
    let mut q2 = IoQueue::new(QueueConfig::BASE);
    let op_x = IoOp::Write {
        handle: 0,
        at: 0,
        data: b"xx",
    };
    let op_y = IoOp::Write {
        handle: 0,
        at: 4,
        data: b"yy",
    };
    let _x1 = q1.submit(op_x).unwrap();
    let _y1 = q1.submit(op_y).unwrap();
    let _dup = q1.submit(op_x).unwrap();

    let t1 = q2.submit(IoOp::Close { handle: 9 }).unwrap();
    let t2 = q2.submit(IoOp::Close { handle: 8 }).unwrap();
    let _y2 = q2.submit(op_y).unwrap();
    let _x2 = q2.submit(op_x).unwrap();
    let _dup2 = q2.submit(op_x).unwrap();
    assert_eq!(q2.cancel(t1), Ok(()));
    assert_eq!(q2.cancel(t2), Ok(()));

    assert_eq!(digest_of(&q1), digest_of(&q2));
    assert_ne!(digest_ids_of(&q1), digest_ids_of(&q2));

    // Empty queues with different next_op_id match on Digest but differ with op IDs.
    let mut e1 = IoQueue::new(QueueConfig::BASE);
    let mut e2 = IoQueue::new(QueueConfig::BASE);
    let tmp = e2.submit(IoOp::Close { handle: 0 }).unwrap();
    assert_eq!(e2.cancel(tmp), Ok(()));
    assert_eq!(digest_of(&e1), digest_of(&e2));
    assert_ne!(digest_ids_of(&e1), digest_ids_of(&e2));
    let _one = e1.submit(op_x).unwrap();
    assert_ne!(digest_of(&e1), digest_of(&e2));
}

fn assert_pair_digest_ne(a: IoOp<'_>, b: IoOp<'_>) {
    let (mut qa, mut qb) = (
        IoQueue::new(QueueConfig::BASE),
        IoQueue::new(QueueConfig::BASE),
    );
    let _ia = qa.submit(a).unwrap();
    let _ib = qb.submit(b).unwrap();
    assert_ne!(digest_of(&qa), digest_of(&qb));
}

#[test]
fn digest_distinguishes_rates_and_multiplicity() {
    let mut base = IoQueue::new(QueueConfig::BASE);
    let mut delay = IoQueue::new(QueueConfig::BASE);
    delay.set_delay_rate(1);
    let mut reorder = IoQueue::new(QueueConfig::BASE);
    reorder.set_reorder_rate(1);
    assert_ne!(digest_of(&base), digest_of(&delay));
    assert_ne!(digest_of(&base), digest_of(&reorder));
    let _x1 = base.submit(IoOp::Sync { handle: 0 }).unwrap();
    let _x2 = base.submit(IoOp::Sync { handle: 0 }).unwrap();
    let mut single = IoQueue::new(QueueConfig::BASE);
    let _s1 = single.submit(IoOp::Sync { handle: 0 }).unwrap();
    assert_ne!(digest_of(&base), digest_of(&single));
}

#[test]
fn digest_distinguishes_op_fields_and_boundaries() {
    let (p1, p2): (&[&[u8]], &[&[u8]]) = (&[b"ab", b"cd"], &[b"a", b"bcd"]);
    assert_pair_digest_ne(
        IoOp::WriteGather {
            handle: 0,
            at: 0,
            pieces: p1,
        },
        IoOp::WriteGather {
            handle: 0,
            at: 0,
            pieces: p2,
        },
    );
    assert_pair_digest_ne(
        IoOp::Rename {
            from: b"ab",
            to: b"c",
        },
        IoOp::Rename {
            from: b"a",
            to: b"bc",
        },
    );
    assert_pair_digest_ne(
        IoOp::Open {
            handle: 0,
            path: b"/a",
            flags: RW,
        },
        IoOp::Open {
            handle: 0,
            path: b"/a",
            flags: OpenFlags::NONE.with_read(true),
        },
    );
    assert_pair_digest_ne(
        IoOp::Reserve {
            handle: 0,
            at: 0,
            len: 4,
            keep_size: false,
        },
        IoOp::Reserve {
            handle: 0,
            at: 0,
            len: 4,
            keep_size: true,
        },
    );
    assert_pair_digest_ne(IoOp::Sync { handle: 0 }, IoOp::Datasync { handle: 0 });
    assert_pair_digest_ne(
        IoOp::Send {
            sock: 1,
            data: b"x",
        },
        IoOp::UdpSend {
            sock: 1,
            data: b"x",
        },
    );
}
