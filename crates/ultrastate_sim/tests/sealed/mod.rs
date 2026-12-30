// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! A binary whose allocator aborts on any allocation, free or growth while
//! a run is sealed: the disk allocates when it is built and in no call.

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::io::Write;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use ultrastate_sim::{
    Chooser, Cluster, ClusterConfig, Contents, Digest, Digester, Disk, DiskConfig, DiskFaults, End,
    NetConfig, NetFaults, OpenFlags, PacketFaults, PacketLink, PacketSizes, PlacedFault,
    PlacedNetFault, Shut, Sockets,
};

mod peer_sealed;

thread_local! {
    /// Whether this thread's run is sealed.
    static SEALED: Cell<bool> = const { Cell::new(false) };
}

/// The system's allocator, which aborts while this thread is sealed.
struct Guard;

/// Abort, unless this thread is sealed and not unwinding a panic, whose
/// report allocates.
fn check() {
    if SEALED.try_with(Cell::get).unwrap_or(false) && !std::thread::panicking() {
        let _unreported: std::io::Result<()> =
            std::io::stderr().write_all(b"sealed: the heap was used in a sealed run\n");
        std::process::abort();
    }
}

// SAFETY: every call is the system allocator's, with the caller's
// promises; the check allocates nothing.
unsafe impl GlobalAlloc for Guard {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        check();
        // SAFETY: as the caller promises.
        unsafe { System.alloc(layout) }
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        check();
        // SAFETY: as the caller promises.
        unsafe { System.alloc_zeroed(layout) }
    }

    unsafe fn dealloc(&self, at: *mut u8, layout: Layout) {
        check();
        // SAFETY: as the caller promises.
        unsafe { System.dealloc(at, layout) }
    }

    unsafe fn realloc(&self, at: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        check();
        // SAFETY: as the caller promises.
        unsafe { System.realloc(at, layout, new_size) }
    }
}

#[global_allocator]
static ALLOC: Guard = Guard;

/// Lifts the seal when dropped, also by a panic.
struct Seal;

impl Drop for Seal {
    fn drop(&mut self) {
        SEALED.with(|s| s.set(false));
    }
}

/// `run` with the heap sealed.
fn sealed<R>(run: impl FnOnce() -> R) -> R {
    SEALED.with(|s| s.set(true));
    let _seal = Seal;
    run()
}

const RW: OpenFlags = OpenFlags::NONE.with_read(true).with_write(true);

/// Each fault at a quarter, many-sector writes in every sector.
const FAULTS: DiskFaults = DiskFaults::NONE
    .with_short_write(250_000)
    .with_torn_reported(250_000)
    .with_torn_silent(250_000)
    .with_lost_reported(250_000)
    .with_lost_silent(250_000)
    .with_misdirected_write(250_000)
    .with_read_error(250_000)
    .with_bit_flip(250_000)
    .with_sync_fail(250_000)
    .with_reserve_refused(250_000)
    .with_punch_refused(250_000)
    .with_any_sectors(true);

const PLACED: [PlacedFault; 9] = [
    PlacedFault::Fail,
    PlacedFault::FailAfter,
    PlacedFault::ShortWrite,
    PlacedFault::TornReported,
    PlacedFault::TornSilent,
    PlacedFault::LostReported,
    PlacedFault::LostSilent,
    PlacedFault::MisdirectedWrite,
    PlacedFault::MisdirectedRead,
];

/// 1 for an error, 0 for a success.
fn failed<T, E>(result: &Result<T, E>) -> u64 {
    u64::from(result.is_err())
}

/// Every call of the disk, under faults by rate and by place, with power
/// losses, digests and contents: the faults it met, the errors it saw, how
/// often all was durable, and the digests folded.
fn every_call(
    d: &mut Disk,
    out: &mut Contents,
    c: &mut Chooser,
    buf: &mut [u8],
) -> (u64, u64, u64, u128) {
    let (mut errors, mut digests, mut durable) = (0, 0, 0);
    let op = Cell::new(0);
    let next = || {
        op.set(op.get() + 1);
        op.get()
    };
    for round in 0..200u64 {
        let fault = PLACED[(round % 9) as usize];
        d.place(op.get() + 1 + round % 13, fault);
        let at = (round * 977) % 6000;
        errors += failed(&d.make_dir(b"/d", next()));
        errors += failed(&d.open(0, b"/d/f", RW.with_create(true), next()));
        errors += failed(&d.open(
            1,
            b"/g",
            RW.with_create(true).with_durable(round % 4 == 0),
            next(),
        ));
        errors += failed(&d.write(0, at, &buf[..1500], next(), c));
        let pieces: [&[u8]; 2] = [&buf[..700], &buf[..100]];
        errors += failed(&d.write_gather(1, at / 2, &pieces, next(), c));
        errors += failed(&d.read(0, at / 3, buf, next(), c));
        errors += failed(&d.read(1, 0, buf, next(), c));
        errors += failed(&d.sync(0, next(), c));
        errors += failed(&d.reserve(1, at, 900, round % 2 == 0, next(), c));
        errors += failed(&d.punch(0, at, 600, next(), c));
        errors += failed(&d.status(b"/d/f", next()));
        errors += failed(&d.rename(b"/g", b"/d/h", next()));
        errors += failed(&d.rename(b"/d/h", b"/g", next()));
        errors += failed(&d.open(
            2,
            b"/d",
            OpenFlags::NONE.with_read(true).with_directory(true),
            next(),
        ));
        errors += failed(&d.sync(2, next(), c));
        errors += failed(&d.flip_bit(b"/g", at % 50, (round % 8) as u8));
        errors += failed(&d.close(2, next()));
        if round % 7 == 3 {
            errors += failed(&d.remove(b"/d/f", next()));
        }
        let mut digester = Digester::new();
        d.digest(&mut digester);
        digests ^= digester.digest();
        assert!(d.contents_into(out).is_ok());
        durable += u64::from(d.is_durable());
        match round % 10 {
            4 => d.process_exit(),
            9 => d.power_loss(c),
            _ => {}
        }
        errors += failed(&d.close(0, next()));
        errors += failed(&d.close(1, next()));
    }
    let n = d.counters();
    let met = n.short_write()
        + n.torn_reported()
        + n.torn_silent()
        + n.lost_reported()
        + n.lost_silent()
        + n.misdirected_write()
        + n.misdirected_read()
        + n.read_error()
        + n.bit_flip()
        + n.sync_fail()
        + n.reserve_refused()
        + n.punch_refused()
        + n.placed_fail()
        + n.placed_fail_after();
    (met, errors, durable, digests)
}

#[test]
fn a_sealed_run() {
    let config = DiskConfig::BASE
        .with_max_files(4)
        .with_max_dirs(2)
        .with_max_bytes_per_file(8192)
        .with_max_name_len(32)
        .with_write_log_entries(4)
        .with_write_log_bytes(4096)
        .with_dir_log_entries(2)
        .with_read_error_sectors(4)
        .with_handles(4)
        .with_placed_faults(16)
        .with_check_digests(true);
    let mut d = Disk::new(config);
    d.set_faults(FAULTS);
    let mut out = Contents::new(config);
    let mut c = Chooser::seeded(7);
    let mut buf = vec![0x5a; 2000];
    let (met, errors, durable, digests) = sealed(|| every_call(&mut d, &mut out, &mut c, &mut buf));
    assert!(met > 200 && errors > 200, "{met} {errors}");
    assert!(durable < 200 && digests != 0);
    let n = d.counters();
    assert!(n.misdirected_read() > 0 && n.placed_fail_after() > 0 && n.bit_flip() > 0);
    assert!(d.forced_writes() > 0 && d.forced_dir_changes() > 0);
    assert!(out.len() <= 6);
}

#[repr(align(4096))]
struct AlignedPage([u8; 4096]);

#[test]
fn packet_link_sealed_run() {
    let faults = PacketFaults::NONE
        .with_loss(100_000)
        .with_duplicate(100_000)
        .with_reorder(100_000)
        .with_delay(100_000, 50_000);
    let mut link = PacketLink::new(17, faults, PacketSizes::new(16, 64));
    let mut buf = [0u8; 64];
    let mut digests = 0u128;
    sealed(|| {
        for i in 0..100u64 {
            let _res = link.send(End::A, &[i as u8; 16]);
            link.turn(i * 10_000);
            while link.recv(End::B, &mut buf).is_some() {}
            let _due = link.next_due(i * 10_000);
            let _counts = link.counts();
            let _trace = link.trace_hash();
            let mut d = Digester::new();
            link.digest(&mut d);
            digests ^= d.digest();
        }
    });
    assert_ne!(digests, 0);
}

#[test]
fn sockets_sealed_run() {
    let addr = SocketAddr::new(IpAddr::V4(Ipv4Addr::new(192, 0, 2, 1)), 7777);
    let alias = SocketAddr::new(IpAddr::V4(Ipv4Addr::new(198, 51, 100, 1)), 7777);
    let mut s = Sockets::new(
        NetConfig::BASE
            .with_sockets_max(6)
            .with_rx_buf_bytes(256)
            .with_max_routes(4)
            .with_max_cuts(4)
            .with_placed_faults(4),
    );
    s.set_faults(
        NetFaults::NONE
            .with_short_send(200_000)
            .with_partial_recv(200_000)
            .with_bit_flip(100_000)
            .with_udp_drop(200_000),
    );
    let mut c = Chooser::seeded(99);
    let mut rx = [0u8; 64];
    let mut lens = [0u32; 8];
    let mut digests = 0u128;
    sealed(|| {
        assert!(s.route(alias, addr, 1280).is_ok());
        assert!(s.listen(0, addr, false).is_ok());
        let _w = s.connect(2, alias, 0, &mut c);
        assert!(s.accept_into_range(0, 1, 1).is_ok());
        assert!(s.place(1, PlacedNetFault::ShortSend).is_ok());
        let _so = s.send(2, b"abcdef", 1, &mut c);
        let _rs = s.recv_state(1);
        let _pm = s.packet_marks_ahead(1);
        let _tr = s.take_rx(1, &mut rx, &mut c, true);
        let _mr = s.maybe_reset(1, &mut c);
        let _lp = s.last_packets(&mut lens);
        let _sh = s.shutdown(2, Shut::Both);
        let _cl = s.close(1);
        let _cl2 = s.close(2);
        assert!(s.bind_udp(3, addr).is_ok());
        assert!(s.connect_udp(4, addr).is_ok());
        let _us = s.udp_send(4, b"ping", 0, &mut c);
        let _ur = s.udp_recv(3, &mut rx, 0);
        assert!(s.cut_silent(4..5, addr).is_ok());
        let _us2 = s.udp_send(4, b"drop", 0, &mut c);
        s.heal();
        assert!(s.cut_reset(4..5, addr).is_ok());
        s.heal();
        let mut dg = Digester::new();
        s.digest(&mut dg);
        digests ^= dg.digest();
        s.drop_process();
    });
    assert_ne!(digests, 0);
}

#[test]
fn disk_extensions_sealed_run() {
    let mut d = Disk::new(
        DiskConfig::BASE
            .with_max_files(2)
            .with_max_dirs(1)
            .with_max_bytes_per_file(8192)
            .with_max_name_len(32)
            .with_handles(2)
            .with_placed_faults(4),
    );
    d.set_faults(
        DiskFaults::NONE
            .with_byte_short_write(250_000)
            .with_short_read(250_000),
    );
    let mut c = Chooser::seeded(99);
    let mut page = AlignedPage([0x42; 4096]);
    let mut rx = [0u8; 64];
    sealed(|| {
        let direct = OpenFlags::NONE
            .with_read(true)
            .with_write(true)
            .with_create(true)
            .with_direct(true);
        assert!(d.open(0, b"/dir", direct, 0).is_ok());
        assert!(d.write(0, 0, &page.0[..512], 0, &mut c).is_ok());
        assert!(d.read(0, 0, &mut page.0[..512], 0, &mut c).is_ok());
        assert!(d.datasync(0, 0, &mut c).is_ok());
        let plain = OpenFlags::NONE
            .with_read(true)
            .with_write(true)
            .with_create(true);
        assert!(d.open(1, b"/plain", plain, 0).is_ok());
        assert!(d.write(1, 0, b"hello world", 0, &mut c).is_ok());
        assert!(d.read(1, 0, &mut rx[..11], 0, &mut c).is_ok());
        assert!(d.datasync(1, 0, &mut c).is_ok());
    });
}

fn exercise_cluster_sealed(
    cluster: &mut Cluster,
    snap: &Contents,
    bad: &Contents,
    chooser: &mut Chooser,
) -> u128 {
    let dup_addr = SocketAddr::new(IpAddr::V4(Ipv4Addr::new(10, 0, 0, 99)), 15_000);
    cluster.advance_ns(5_000);
    if let Some(m) = cluster.machine_mut(0) {
        m.clock_mut().set_global_now_ns(6_000);
        m.clock_mut().set_drift_ppm(50_000);
        m.clock_mut().jump_wall_ns(-1_000);
        let _mono = m.clock().local_mono_ns();
        let _t = m.clock().wall_ns();
        let _u = m.clock().unix_secs();
        let rw = OpenFlags::NONE
            .with_read(true)
            .with_write(true)
            .with_create(true);
        assert!(m.disk_mut().open(0, b"/f", rw, 0).is_ok());
        assert!(m.disk_mut().truncate(0, 0).is_ok());
    }
    assert!(cluster.cut_silent(0, 1).is_ok());
    cluster.heal();
    assert!(cluster.cut_reset(0, 1).is_ok());
    cluster.heal();
    let (a_addr, s0, s1) = (
        cluster.machine(0).map(|m| m.addr()),
        cluster.machine(0).and_then(|m| m.sock(0)),
        cluster.machine(1).and_then(|m| m.sock(0)),
    );
    if let (Some(addr), Some(ls), Some(cs)) = (a_addr, s0, s1) {
        let _l = cluster.sockets_mut().listen(ls, addr, false);
        let _c = cluster.sockets_mut().connect(cs, addr, 0, chooser);
        let _a = cluster.sockets_mut().accept(ls, ls + 1);
        cluster.sockets_mut().end_sends(ls + 1, true);
        let _s = cluster.sockets_mut().send(ls + 1, b"ab", 0, chooser);
    }
    assert!(cluster.process_exit(0).is_ok());
    assert!(cluster.restart(0).is_ok());
    assert!(cluster.power_loss(0, chooser).is_ok());
    assert!(cluster.wipe_disk(0).is_ok());
    assert!(matches!(cluster.restore_disk(0, bad), Ok(Err(_))));
    assert!(cluster.restore_disk(0, snap).is_ok());
    if let Ok(dup) = cluster.spawn_duplicate(0, dup_addr) {
        assert!(cluster.cut_silent(dup, 0).is_ok());
        assert!(cluster.stop_duplicate(dup).is_ok());
    }
    let mut d1 = Digester::new();
    cluster.digest_timed(&mut d1);
    let mut d2 = Digester::new();
    cluster.digest_untimed(&mut d2);
    d1.digest() ^ d2.digest()
}

#[test]
fn cluster_machine_clock_sealed_run() {
    let disk_cfg = DiskConfig::BASE
        .with_max_files(2)
        .with_max_dirs(1)
        .with_max_bytes_per_file(512)
        .with_max_name_len(32)
        .with_handles(2);
    let mut cluster = Cluster::new(
        ClusterConfig::BASE
            .with_machines(2)
            .with_max_processes(3)
            .with_sockets_per_process(2)
            .with_disk_config(disk_cfg)
            .with_net_config(NetConfig::BASE.with_rx_buf_bytes(128).with_max_cuts(4)),
    );
    let snap = {
        let mut s = Contents::new(disk_cfg);
        assert!(s.add_file(b"/k", b"v").is_ok());
        s
    };
    let bad = {
        let mut s = Contents::new(disk_cfg);
        assert!(s.add_file(b"/missing/x", b"v").is_ok());
        s
    };
    let mut chooser = Chooser::seeded(13);
    let digests = sealed(|| exercise_cluster_sealed(&mut cluster, &snap, &bad, &mut chooser));
    assert_ne!(digests, 0);
}
