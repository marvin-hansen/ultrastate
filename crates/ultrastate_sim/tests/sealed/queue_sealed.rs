// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Zero-allocation sealed run for [`IoQueue`].

use super::{sealed, Chooser, Digester, Disk, DiskConfig, NetConfig, OpenFlags, Sockets};
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use ultrastate_sim::{Digest, IoOp, IoQueue, QueueConfig, QueueError};

fn setup_sealed() -> (Disk, Sockets, IoQueue) {
    let addr = SocketAddr::new(IpAddr::V4(Ipv4Addr::new(10, 0, 0, 3)), 9600);
    let disk = Disk::new(
        DiskConfig::BASE
            .with_max_files(2)
            .with_max_dirs(1)
            .with_max_bytes_per_file(512)
            .with_max_name_len(32)
            .with_handles(2),
    );
    let mut sockets = Sockets::new(NetConfig::BASE.with_sockets_max(4).with_rx_buf_bytes(128));
    let queue = IoQueue::new(
        QueueConfig::BASE
            .with_max_slots(4)
            .with_payload_arena_bytes(64)
            .with_max_op_bytes(32)
            .with_max_path_bytes(16)
            .with_max_gather_pieces(2),
    );
    assert!(sockets.bind_udp(0, addr).is_ok());
    assert!(sockets.connect_udp(1, addr).is_ok());
    (disk, sockets, queue)
}

fn run_sealed_queue_ops(
    queue: &mut IoQueue,
    disk: &mut Disk,
    sockets: &mut Sockets,
    chooser: &mut Chooser,
    rx: &mut [u8],
) -> u128 {
    let rw = OpenFlags::NONE
        .with_read(true)
        .with_write(true)
        .with_create(true);
    let pieces: [&[u8]; 2] = [b"ab", b"cd"];
    assert_eq!(
        queue.submit(IoOp::Write {
            handle: 0,
            at: 0,
            data: &[0u8; 33],
        }),
        Err(QueueError::TooLong)
    );
    if let Ok(c) = queue.submit(IoOp::Close { handle: 0 }) {
        assert_eq!(queue.cancel(c), Ok(()));
    }
    if let Ok(o) = queue.submit(IoOp::Open {
        handle: 0,
        path: b"/q",
        flags: rw,
    }) {
        assert_eq!(
            queue.poll(disk, sockets, rx, chooser),
            Some((o, Ok(ultrastate_sim::IoResult::Unit)))
        );
    }
    if let Ok(u) = queue.submit(IoOp::UdpSend {
        sock: 1,
        data: b"msg",
    }) {
        assert!(queue
            .poll(disk, sockets, rx, chooser)
            .is_some_and(|(id, r)| id == u && r.is_ok()));
    }
    queue.set_delay_rate(1_000_000);
    let _wg = queue.submit(IoOp::WriteGather {
        handle: 0,
        at: 0,
        pieces: &pieces,
    });
    assert_eq!(queue.poll(disk, sockets, rx, chooser), None);
    queue.set_delay_rate(0);
    queue.set_reorder_rate(500_000);
    let _sy = queue.submit(IoOp::Sync { handle: 0 });
    let (mut dg1, mut dg2) = (Digester::new(), Digester::new());
    queue.digest(&mut dg1);
    queue.digest_with_op_ids(&mut dg2);
    let _r = queue.submit(IoOp::Close { handle: 1 });
    let _r2 = queue.submit(IoOp::Close { handle: 2 });
    assert_eq!(
        queue.submit(IoOp::Close { handle: 3 }),
        Err(QueueError::Full)
    );
    queue.power_loss(disk, sockets, chooser);
    let _o2 = queue.submit(IoOp::Open {
        handle: 0,
        path: b"/q",
        flags: rw,
    });
    queue.process_exit(disk, sockets, chooser);
    dg1.digest() ^ dg2.digest()
}

#[test]
fn io_queue_sealed_run() {
    let (mut disk, mut sockets, mut queue) = setup_sealed();
    let mut chooser = Chooser::seeded(31);
    let mut rx = [0u8; 64];
    let digest =
        sealed(|| run_sealed_queue_ops(&mut queue, &mut disk, &mut sockets, &mut chooser, &mut rx));
    assert_ne!(digest, 0);
}
