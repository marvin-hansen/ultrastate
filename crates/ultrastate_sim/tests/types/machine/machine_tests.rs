// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Tests for [`Machine`].

use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use ultrastate_sim::{
    Chooser, Clock, Contents, Digest, Digester, DiskConfig, DiskError, Machine, NetConfig,
    NetError, OpenFlags, Script, Sockets,
};

fn disk_cfg() -> DiskConfig {
    DiskConfig::BASE
        .with_max_files(3)
        .with_max_dirs(2)
        .with_max_bytes_per_file(1024)
        .with_max_name_len(32)
        .with_write_log_entries(8)
        .with_write_log_bytes(2048)
        .with_handles(3)
        .with_placed_faults(4)
}

fn addr(port: u16) -> SocketAddr {
    SocketAddr::new(IpAddr::V4(Ipv4Addr::new(10, 0, 0, 1)), port)
}

const RW: OpenFlags = OpenFlags::NONE.with_read(true).with_write(true);

fn open_peer_conn(m: &Machine, sockets: &mut Sockets, chooser: &mut Chooser) {
    sockets
        .listen(m.sock(0).unwrap(), addr(9000), false)
        .unwrap();
    assert_eq!(
        sockets.connect(5, addr(9000), 0, chooser),
        Err(NetError::WouldBlock)
    );
    sockets
        .accept(m.sock(0).unwrap(), m.sock(1).unwrap())
        .unwrap();
}

#[test]
fn machine_exit_power_loss_and_wipe_drop_sockets() {
    let mut sockets = Sockets::new(NetConfig::BASE.with_sockets_max(6));
    let mut m = Machine::new(2, addr(9000), 1..4, disk_cfg(), Clock::new());
    assert_eq!(m.node_id(), 2);
    assert_eq!(m.addr(), addr(9000));
    assert_eq!(m.socks(), 1..4);
    assert_eq!(m.sock(0), Some(1));
    assert_eq!(m.sock(2), Some(3));
    assert_eq!(m.sock(3), None);
    assert_eq!(m.sock(u32::MAX), None);
    assert!(m.is_alive());

    let mut chooser = Chooser::seeded(7);
    open_peer_conn(&m, &mut sockets, &mut chooser);
    assert_eq!(
        sockets
            .send(m.sock(1).unwrap(), b"hi", 0, &mut chooser)
            .unwrap()
            .bytes(),
        2
    );
    m.disk_mut()
        .open(0, b"/v", RW.with_create(true), 0)
        .unwrap();
    assert_eq!(
        m.disk_mut().write(0, 0, b"saved", 0, &mut chooser).unwrap(),
        5
    );
    m.disk_mut().sync(0, 0, &mut chooser).unwrap();

    m.process_exit(&mut sockets);
    assert!(!m.is_alive());
    let mut rx = [0u8; 8];
    assert_eq!(sockets.recv(5, &mut rx, 0, &mut chooser).unwrap(), 2);
    assert_eq!(sockets.recv(5, &mut rx, 0, &mut chooser).unwrap(), 0);
    assert_eq!(m.disk().contents().file(b"/v"), Some(&b"saved"[..]));

    m.restart();
    assert!(sockets.close(5).is_ok());
    open_peer_conn(&m, &mut sockets, &mut chooser);
    m.disk_mut()
        .open(0, b"/u", RW.with_create(true), 0)
        .unwrap();
    assert_eq!(
        m.disk_mut().write(0, 0, b"tmp", 0, &mut chooser).unwrap(),
        3
    );
    let mut drop_chooser = Chooser::scripted(Script::new(&[0, 0], 0));
    m.power_loss(&mut sockets, &mut drop_chooser);
    assert!(!m.is_alive());
    assert!(m.disk().is_durable());
    assert_eq!(sockets.recv(5, &mut rx, 0, &mut chooser).unwrap(), 0);

    assert!(sockets.close(5).is_ok());
    open_peer_conn(&m, &mut sockets, &mut chooser);
    m.wipe_disk(&mut sockets);
    assert!(m.is_alive());
    assert!(m.disk().contents().is_empty());
    assert_eq!(sockets.recv(5, &mut rx, 0, &mut chooser).unwrap(), 0);
}

#[test]
fn machine_restore_preserves_state_on_error_and_replaces_on_success() {
    let mut sockets = Sockets::new(NetConfig::BASE.with_sockets_max(6));
    let mut m = Machine::new(2, addr(9000), 1..4, disk_cfg(), Clock::new());
    let mut chooser = Chooser::seeded(7);
    let mut snap = Contents::new(disk_cfg());
    snap.add_file(b"/v", b"saved").unwrap();
    open_peer_conn(&m, &mut sockets, &mut chooser);

    let mut bad = Contents::new(disk_cfg());
    bad.add_file(b"/missing/x", b"1").unwrap();
    assert_eq!(m.restore_disk(&mut sockets, &bad), Err(DiskError::NotFound));
    assert_eq!(
        sockets
            .send(5, b"still-open", 0, &mut chooser)
            .unwrap()
            .bytes(),
        10
    );

    m.restore_disk(&mut sockets, &snap).unwrap();
    assert_eq!(m.disk().contents().file(b"/v"), Some(&b"saved"[..]));
    assert!(m.is_alive());
    assert_eq!(
        sockets.send(5, b"closed", 0, &mut chooser),
        Err(NetError::BrokenPipe)
    );
}

#[test]
fn machine_digest_timed_vs_untimed_and_field_sensitivity() {
    let base = Machine::new(0, addr(1000), 0..2, disk_cfg(), Clock::new());
    let mut ticked = Machine::new(0, addr(1000), 0..2, disk_cfg(), Clock::new());
    ticked.clock_mut().advance_ns(123_456);

    let timed = |m: &Machine| {
        let mut d = Digester::new();
        m.digest(&mut d);
        d.digest()
    };
    let untimed = |m: &Machine| {
        let mut d = Digester::new();
        m.digest_untimed(&mut d);
        d.digest()
    };
    assert_ne!(timed(&base), timed(&ticked));
    assert_eq!(untimed(&base), untimed(&ticked));

    let diff_node = Machine::new(1, addr(1000), 0..2, disk_cfg(), Clock::new());
    let diff_addr = Machine::new(0, addr(1001), 0..2, disk_cfg(), Clock::new());
    let diff_start = Machine::new(0, addr(1000), 1..2, disk_cfg(), Clock::new());
    let diff_end = Machine::new(0, addr(1000), 0..3, disk_cfg(), Clock::new());
    let mut diff_alive = Machine::new(0, addr(1000), 0..2, disk_cfg(), Clock::new());
    diff_alive.set_alive(false);
    let mut diff_disk = Machine::new(0, addr(1000), 0..2, disk_cfg(), Clock::new());
    diff_disk.disk_mut().make_dir(b"/d", 0).unwrap();

    for other in [
        &diff_node,
        &diff_addr,
        &diff_start,
        &diff_end,
        &diff_alive,
        &diff_disk,
    ] {
        assert_ne!(untimed(&base), untimed(other));
    }
}
