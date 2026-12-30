// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Operation dispatch, gather slicing, placed-fault forwarding, and short-buffer
//! tests for [`IoQueue`].

use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use ultrastate_sim::{
    Chooser, Disk, DiskConfig, DiskError, IoOp, IoQueue, IoResult, NetConfig, NetError, OpId,
    OpenFlags, PlacedFault, PlacedNetFault, QueueConfig, QueueError, Sockets,
};

const RW: OpenFlags = OpenFlags::NONE
    .with_read(true)
    .with_write(true)
    .with_create(true);

fn addr(port: u16) -> SocketAddr {
    SocketAddr::new(IpAddr::V4(Ipv4Addr::new(10, 0, 0, 1)), port)
}

pub(super) fn world() -> (Disk, Sockets, IoQueue) {
    let disk = Disk::new(
        DiskConfig::BASE
            .with_max_files(4)
            .with_max_dirs(2)
            .with_max_bytes_per_file(1024)
            .with_max_name_len(32)
            .with_handles(4)
            .with_placed_faults(8),
    );
    let sockets = Sockets::new(
        NetConfig::BASE
            .with_sockets_max(6)
            .with_rx_buf_bytes(128)
            .with_placed_faults(8),
    );
    let queue = IoQueue::new(
        QueueConfig::BASE
            .with_max_slots(6)
            .with_payload_arena_bytes(128)
            .with_max_op_bytes(64)
            .with_max_path_bytes(32)
            .with_max_gather_pieces(3),
    );
    (disk, sockets, queue)
}

fn poll_ok(
    q: &mut IoQueue,
    d: &mut Disk,
    s: &mut Sockets,
    rx: &mut [u8],
    c: &mut Chooser,
) -> IoResult {
    let (_id, res) = q.poll(d, s, rx, c).expect("expected pending op");
    res.expect("expected ok op")
}

#[test]
fn op_id_round_trip_and_initial_getters() {
    let id = OpId::new(42);
    assert_eq!(id.raw(), 42);
    let q = IoQueue::new(QueueConfig::BASE);
    assert!(q.is_empty());
    assert_eq!(q.pending(), 0);
    assert_eq!(q.arena_used(), 0);
    assert_eq!(q.delay_rate(), 0);
    assert_eq!(q.reorder_rate(), 0);
}

#[test]
fn disk_file_and_gather_ops_execute_through_queue() {
    let (mut d, mut s, mut q) = world();
    let mut c = Chooser::seeded(7);
    let mut rx = [0u8; 64];

    assert!(q.submit(IoOp::MakeDir { path: b"/d" }).is_ok());
    assert_eq!(
        poll_ok(&mut q, &mut d, &mut s, &mut rx, &mut c),
        IoResult::Unit
    );
    let open = IoOp::Open {
        handle: 0,
        path: b"/d/f",
        flags: RW,
    };
    assert!(q.submit(open).is_ok());
    assert_eq!(
        poll_ok(&mut q, &mut d, &mut s, &mut rx, &mut c),
        IoResult::Unit
    );
    let write = IoOp::Write {
        handle: 0,
        at: 0,
        data: b"ab",
    };
    assert!(q.submit(write).is_ok());
    assert_eq!(
        poll_ok(&mut q, &mut d, &mut s, &mut rx, &mut c),
        IoResult::Bytes(2)
    );
    let empty: [&[u8]; 0] = [];
    let empty_g = IoOp::WriteGather {
        handle: 0,
        at: 2,
        pieces: &empty,
    };
    assert!(q.submit(empty_g).is_ok());
    assert_eq!(
        poll_ok(&mut q, &mut d, &mut s, &mut rx, &mut c),
        IoResult::Bytes(0)
    );
    let pieces: [&[u8]; 3] = [b"c", b"de", b"fgh"];
    let gather = IoOp::WriteGather {
        handle: 0,
        at: 2,
        pieces: &pieces,
    };
    assert!(q.submit(gather).is_ok());
    assert_eq!(
        poll_ok(&mut q, &mut d, &mut s, &mut rx, &mut c),
        IoResult::Bytes(6)
    );
    let read = IoOp::Read {
        handle: 0,
        at: 0,
        len: 8,
    };
    assert!(q.submit(read).is_ok());
    assert_eq!(
        poll_ok(&mut q, &mut d, &mut s, &mut rx, &mut c),
        IoResult::Bytes(8)
    );
    assert_eq!(&rx[..8], b"abcdefgh");
}

#[test]
fn disk_sync_metadata_and_namespace_ops_execute() {
    let (mut d, mut s, mut q) = world();
    let mut c = Chooser::seeded(9);
    let mut rx = [0u8; 64];
    d.make_dir(b"/d", 0).unwrap();
    d.open(0, b"/d/f", RW, 0).unwrap();
    let _w = d.write(0, 0, b"abcd", 0, &mut c).unwrap();

    let ops = [
        IoOp::Reserve {
            handle: 0,
            at: 4,
            len: 4,
            keep_size: false,
        },
        IoOp::Punch {
            handle: 0,
            at: 0,
            len: 2,
        },
        IoOp::Datasync { handle: 0 },
        IoOp::Truncate { handle: 0 },
        IoOp::Sync { handle: 0 },
        IoOp::Close { handle: 0 },
        IoOp::Rename {
            from: b"/d/f",
            to: b"/d/g",
        },
        IoOp::Remove { path: b"/d/g" },
    ];
    for op in ops {
        assert!(q.submit(op).is_ok());
        assert_eq!(
            poll_ok(&mut q, &mut d, &mut s, &mut rx, &mut c),
            IoResult::Unit
        );
    }
    assert_eq!(d.status(b"/d/g", 0), Err(DiskError::NotFound));
    assert!(q.is_empty());
    assert_eq!(q.arena_used(), 0);
}

#[test]
fn net_ops_and_placed_faults_on_disk_and_sockets() {
    let (mut d, mut s, mut q) = world();
    let mut c = Chooser::seeded(11);
    let mut rx = [0u8; 64];
    s.listen(0, addr(9400), false).unwrap();
    let _w = s.connect(1, addr(9400), 0, &mut c);
    s.accept(0, 2).unwrap();
    s.bind_udp(3, addr(9401)).unwrap();
    s.connect_udp(4, addr(9401)).unwrap();

    let _t = q.submit(IoOp::Send {
        sock: 1,
        data: b"tcp!",
    });
    assert!(matches!(
        poll_ok(&mut q, &mut d, &mut s, &mut rx, &mut c),
        IoResult::Sent(out) if out.bytes() == 4
    ));
    let _r = q.submit(IoOp::Recv { sock: 2, len: 4 });
    assert_eq!(
        poll_ok(&mut q, &mut d, &mut s, &mut rx, &mut c),
        IoResult::Bytes(4)
    );
    assert_eq!(&rx[..4], b"tcp!");
    let _u = q.submit(IoOp::UdpSend {
        sock: 4,
        data: b"udp",
    });
    assert_eq!(
        poll_ok(&mut q, &mut d, &mut s, &mut rx, &mut c),
        IoResult::Bytes(3)
    );
    let _ur = q.submit(IoOp::UdpRecv { sock: 3, len: 3 });
    assert_eq!(
        poll_ok(&mut q, &mut d, &mut s, &mut rx, &mut c),
        IoResult::Bytes(3)
    );
    assert_eq!(&rx[..3], b"udp");

    let nf = q
        .submit(IoOp::Send {
            sock: 1,
            data: b"x",
        })
        .unwrap();
    s.place(nf.raw(), PlacedNetFault::Fail).unwrap();
    assert_eq!(
        q.poll(&mut d, &mut s, &mut rx, &mut c),
        Some((nf, Err(QueueError::Net(NetError::Io))))
    );
    let _cl = q.submit(IoOp::CloseSock { sock: 1 });
    assert_eq!(
        poll_ok(&mut q, &mut d, &mut s, &mut rx, &mut c),
        IoResult::Unit
    );
    d.open(0, b"/p", RW, 0).unwrap();
    let df = q
        .submit(IoOp::Write {
            handle: 0,
            at: 0,
            data: b"x",
        })
        .unwrap();
    d.place(df.raw(), PlacedFault::Fail);
    assert_eq!(
        q.poll(&mut d, &mut s, &mut rx, &mut c),
        Some((df, Err(QueueError::Disk(DiskError::Io))))
    );
}

#[test]
fn short_rx_buf_consumes_slot_and_returns_too_long() {
    let (mut d, mut s, mut q) = world();
    let mut c = Chooser::seeded(12);
    let mut rx = [0u8; 4];
    d.open(0, b"/p", RW, 0).unwrap();
    let _w = d.write(0, 0, b"123456", 0, &mut c).unwrap();
    s.listen(0, addr(9405), false).unwrap();
    let _cw = s.connect(1, addr(9405), 0, &mut c);
    s.accept(0, 2).unwrap();
    s.bind_udp(3, addr(9406)).unwrap();
    s.connect_udp(4, addr(9406)).unwrap();

    for op in [
        IoOp::Read {
            handle: 0,
            at: 0,
            len: 5,
        },
        IoOp::Recv { sock: 2, len: 5 },
        IoOp::UdpRecv { sock: 3, len: 5 },
    ] {
        let id = q.submit(op).unwrap();
        assert_eq!(
            q.poll(&mut d, &mut s, &mut rx, &mut c),
            Some((id, Err(QueueError::TooLong)))
        );
        assert!(q.is_empty());
    }
}
