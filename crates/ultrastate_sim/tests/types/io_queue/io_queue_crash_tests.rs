// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Out-of-order completion and crash settlement tests for [`IoQueue`].

use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use ultrastate_sim::{
    Chooser, Disk, DiskConfig, DiskError, IoOp, IoQueue, NetConfig, NetError, OpenFlags,
    QueueConfig, Script, Sockets,
};

const RW: OpenFlags = OpenFlags::NONE
    .with_read(true)
    .with_write(true)
    .with_create(true);
const RO: OpenFlags = OpenFlags::NONE.with_read(true);
const DIR: OpenFlags = OpenFlags::NONE.with_read(true).with_directory(true);

fn addr(port: u16) -> SocketAddr {
    SocketAddr::new(IpAddr::V4(Ipv4Addr::new(10, 0, 0, 2)), port)
}

fn setup() -> (Disk, Sockets, IoQueue) {
    let disk = Disk::new(
        DiskConfig::BASE
            .with_max_files(4)
            .with_max_dirs(2)
            .with_max_bytes_per_file(1024)
            .with_max_name_len(32)
            .with_write_log_entries(8)
            .with_write_log_bytes(1024)
            .with_handles(4),
    );
    let sockets = Sockets::new(NetConfig::BASE.with_sockets_max(4).with_rx_buf_bytes(128));
    let queue = IoQueue::new(
        QueueConfig::BASE
            .with_max_slots(8)
            .with_payload_arena_bytes(256)
            .with_max_op_bytes(64)
            .with_max_path_bytes(32),
    );
    (disk, sockets, queue)
}

fn seed_synced_file(d: &mut Disk, path: &[u8], data: &[u8]) {
    let mut c = Chooser::seeded(1);
    d.open(0, path, RW, 0).unwrap();
    if !data.is_empty() {
        let _w = d.write(0, 0, data, 0, &mut c).unwrap();
    }
    d.sync(0, 0, &mut c).unwrap();
    d.open(1, b"/", DIR, 0).unwrap();
    d.sync(1, 0, &mut c).unwrap();
}

#[test]
fn concurrent_writes_complete_in_chosen_order() {
    let (mut d, mut s, mut q) = setup();
    d.open(0, b"/f", RW, 0).unwrap();
    let id1 = q
        .submit(IoOp::Write {
            handle: 0,
            at: 0,
            data: b"AAAA",
        })
        .unwrap();
    let id2 = q
        .submit(IoOp::Write {
            handle: 0,
            at: 0,
            data: b"BBBB",
        })
        .unwrap();
    let mut c = Chooser::scripted(Script::new(&[1], 0));
    let mut rx = [0u8; 8];
    let (first_done, res1) = q.poll(&mut d, &mut s, &mut rx, &mut c).unwrap();
    assert!(res1.is_ok());
    let (second_done, res2) = q.poll(&mut d, &mut s, &mut rx, &mut c).unwrap();
    assert!(res2.is_ok());
    // With canonical order fixed, pick=1 selects the opposite of pick=0.
    let (mut d0, mut s0, mut q0) = setup();
    d0.open(0, b"/f", RW, 0).unwrap();
    let _a = q0.submit(IoOp::Write {
        handle: 0,
        at: 0,
        data: b"AAAA",
    });
    let _b = q0.submit(IoOp::Write {
        handle: 0,
        at: 0,
        data: b"BBBB",
    });
    let mut c0 = Chooser::scripted(Script::new(&[0], 0));
    let (zero_first, _) = q0.poll(&mut d0, &mut s0, &mut rx, &mut c0).unwrap();
    assert_ne!(first_done, zero_first);
    assert_ne!(first_done, second_done);
    assert!(first_done == id1 || first_done == id2);
}

#[test]
fn process_exit_escapes_or_drops_tcp_and_udp_sends_and_drops_disk_ops() {
    for outcome in [0u16, 1u16] {
        let (mut d, mut s, mut q) = setup();
        seed_synced_file(&mut d, b"/f", b"");
        s.listen(0, addr(9500), false).unwrap();
        let _cw = s.connect(1, addr(9500), 0, &mut Chooser::seeded(1));
        s.accept(0, 2).unwrap();
        s.bind_udp(3, addr(9501)).unwrap();
        s.connect_udp(0, addr(9501)).unwrap();
        let _w = q.submit(IoOp::Write {
            handle: 0,
            at: 0,
            data: b"lost",
        });
        let _md = q.submit(IoOp::MakeDir { path: b"/nope" });
        let _tcp = q.submit(IoOp::Send {
            sock: 1,
            data: b"tcp!",
        });
        let _udp = q.submit(IoOp::UdpSend {
            sock: 0,
            data: b"udp!",
        });
        let mut c = Chooser::scripted(Script::new(&[outcome, outcome], 0));
        q.process_exit(&mut d, &mut s, &mut c);
        assert!(q.is_empty());

        let mut rx = [0u8; 8];
        if outcome == 0 {
            assert_eq!(s.recv(2, &mut rx, 0, &mut Chooser::seeded(1)), Ok(4));
            assert_eq!(&rx[..4], b"tcp!");
            assert_eq!(s.udp_recv(3, &mut rx, 0), Ok(4));
            assert_eq!(&rx[..4], b"udp!");
        } else {
            assert_eq!(
                s.recv(2, &mut rx, 0, &mut Chooser::seeded(1)),
                Err(NetError::WouldBlock)
            );
            assert_eq!(s.udp_recv(3, &mut rx, 0), Err(NetError::WouldBlock));
        }
        assert_eq!(d.status(b"/nope", 0), Err(DiskError::NotFound));
        d.open(0, b"/f", RO, 0).unwrap();
        assert_eq!(d.read(0, 0, &mut rx, 0, &mut Chooser::seeded(1)), Ok(0));
    }
}

#[test]
fn power_loss_rule4_race_send_escapes_while_write_is_lost() {
    let (mut d, mut s, mut q) = setup();
    seed_synced_file(&mut d, b"/f", b"");
    s.bind_udp(0, addr(9502)).unwrap();
    s.connect_udp(1, addr(9502)).unwrap();

    let _w = q.submit(IoOp::Write {
        handle: 0,
        at: 0,
        data: b"lost",
    });
    let _u = q.submit(IoOp::UdpSend {
        sock: 1,
        data: b"sent",
    });
    // Phase 1 send escapes (0), Phase 2 write dropped (1).
    let mut c = Chooser::scripted(Script::new(&[0, 1], 0));
    q.power_loss(&mut d, &mut s, &mut c);
    let mut rx = [0u8; 8];
    assert_eq!(s.udp_recv(0, &mut rx, 0), Ok(4));
    assert_eq!(&rx[..4], b"sent");
    d.open(0, b"/f", RO, 0).unwrap();
    assert_eq!(d.read(0, 0, &mut rx, 0, &mut Chooser::seeded(1)), Ok(0));
}

#[test]
fn power_loss_settles_write_order_sync_and_datasync() {
    for is_datasync in [false, true] {
        for sync_ans in [0u16, 1u16] {
            let (mut d, mut s, mut q) = setup();
            seed_synced_file(&mut d, b"/f", b"");
            let _w = q.submit(IoOp::Write {
                handle: 0,
                at: 0,
                data: b"kept",
            });
            let _sy = q.submit(if is_datasync {
                IoOp::Datasync { handle: 0 }
            } else {
                IoOp::Sync { handle: 0 }
            });
            // Write lands (0), sync=sync_ans, disk.power_loss drops unsynced (0).
            let mut c = Chooser::scripted(Script::new(&[0, sync_ans, 0], 0));
            q.power_loss(&mut d, &mut s, &mut c);
            d.open(0, b"/f", RO, 0).unwrap();
            let mut rx = [0u8; 8];
            let got = d.read(0, 0, &mut rx, 0, &mut Chooser::seeded(2)).unwrap();
            assert_eq!(got, if sync_ans == 0 { 4 } else { 0 });
        }
    }
}

#[test]
fn power_loss_reorders_two_pending_writes() {
    let mut finals = Vec::new();
    for pick in [0u16, 1u16] {
        let (mut d, mut s, mut q) = setup();
        seed_synced_file(&mut d, b"/f", b"");
        let _a = q.submit(IoOp::Write {
            handle: 0,
            at: 0,
            data: b"AAAA",
        });
        let _b = q.submit(IoOp::Write {
            handle: 0,
            at: 0,
            data: b"BBBB",
        });
        let _sy = q.submit(IoOp::Sync { handle: 0 });
        // Pick first write, apply (0), apply second write (0), run sync (0).
        let mut c = Chooser::scripted(Script::new(&[pick, 0, 0, 0], 0));
        q.power_loss(&mut d, &mut s, &mut c);
        d.open(0, b"/f", RO, 0).unwrap();
        let mut rx = [0u8; 4];
        assert_eq!(d.read(0, 0, &mut rx, 0, &mut Chooser::seeded(1)), Ok(4));
        finals.push(rx);
    }
    assert_ne!(finals[0], finals[1]);
}

#[test]
fn power_loss_settles_every_non_write_disk_mutation() {
    // Each case verifies answer 0 applies (and persists via keep=1) vs 1 drops.
    let check_dir = |op: IoOp<'_>, want_path: &[u8], ans: u16, want_exists: bool| {
        let (mut d, mut s, mut q) = setup();
        seed_synced_file(&mut d, b"/a", b"abcdef");
        let _m = q.submit(op);
        let mut c = Chooser::scripted(Script::new(&[ans, 1], 0));
        q.power_loss(&mut d, &mut s, &mut c);
        assert_eq!(d.status(want_path, 0).is_ok(), want_exists);
    };
    check_dir(IoOp::MakeDir { path: b"/dir" }, b"/dir", 0, true);
    check_dir(IoOp::MakeDir { path: b"/dir" }, b"/dir", 1, false);
    check_dir(
        IoOp::Rename {
            from: b"/a",
            to: b"/b",
        },
        b"/b",
        0,
        true,
    );
    check_dir(
        IoOp::Rename {
            from: b"/a",
            to: b"/b",
        },
        b"/b",
        1,
        false,
    );
    check_dir(IoOp::Remove { path: b"/a" }, b"/a", 0, false);
    check_dir(IoOp::Remove { path: b"/a" }, b"/a", 1, true);

    assert_file_mutation_outcomes();
}

fn run_file_mutation(op: IoOp<'_>, ans: u16) -> Vec<u8> {
    let (mut d, mut s, mut q) = setup();
    seed_synced_file(&mut d, b"/a", b"abcdef");
    let _m = q.submit(op);
    let _sy = q.submit(IoOp::Sync { handle: 0 });
    let mut c = Chooser::scripted(Script::new(&[ans, 0, 0], 0));
    q.power_loss(&mut d, &mut s, &mut c);
    d.open(0, b"/a", RO, 0).unwrap();
    let mut out = [0u8; 16];
    let n = d.read(0, 0, &mut out, 0, &mut Chooser::seeded(1)).unwrap();
    out[..n].to_vec()
}

fn assert_file_mutation_outcomes() {
    let res_op = IoOp::Reserve {
        handle: 0,
        at: 6,
        len: 2,
        keep_size: false,
    };
    let punch_op = IoOp::Punch {
        handle: 0,
        at: 0,
        len: 2,
    };
    let pieces: [&[u8]; 2] = [b"XY", b"ZW"];
    let gather_op = IoOp::WriteGather {
        handle: 0,
        at: 0,
        pieces: &pieces,
    };
    assert_eq!(run_file_mutation(IoOp::Truncate { handle: 0 }, 0), b"");
    assert_eq!(
        run_file_mutation(IoOp::Truncate { handle: 0 }, 1),
        b"abcdef"
    );
    assert_eq!(run_file_mutation(res_op, 0).len(), 8);
    assert_eq!(run_file_mutation(res_op, 1).len(), 6);
    assert_eq!(run_file_mutation(punch_op, 0), b"\0\0cdef");
    assert_eq!(run_file_mutation(punch_op, 1), b"abcdef");
    assert_eq!(run_file_mutation(gather_op, 0), b"XYZWef");
    assert_eq!(run_file_mutation(gather_op, 1), b"abcdef");
}
