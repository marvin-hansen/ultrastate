// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Tests for [`Cluster`] and [`ClusterConfig`].

use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use ultrastate_sim::{
    Chooser, Cluster, ClusterConfig, Contents, Digest, Digester, DiskConfig, DiskError, DiskFaults,
    NetConfig, NetError, OpenFlags, Script,
};

fn cfg() -> ClusterConfig {
    ClusterConfig::BASE
        .with_machines(3)
        .with_max_processes(4)
        .with_sockets_per_process(3)
        .with_base_port(12_000)
        .with_disk_config(
            DiskConfig::BASE
                .with_max_files(2)
                .with_max_dirs(1)
                .with_max_bytes_per_file(512)
                .with_max_name_len(32)
                .with_write_log_entries(4)
                .with_write_log_bytes(1024)
                .with_handles(2),
        )
        .with_net_config(NetConfig::BASE.with_rx_buf_bytes(256).with_max_cuts(2))
}

#[test]
fn config_getters_and_exact_port_boundary() {
    let c = cfg();
    assert_eq!(c.machines(), 3);
    assert_eq!(c.max_processes(), 4);
    assert_eq!(c.sockets_per_process(), 3);
    assert_eq!(c.base_port(), 12_000);
    assert_eq!(ClusterConfig::default(), ClusterConfig::BASE);

    let max_port = ClusterConfig::BASE
        .with_machines(2)
        .with_max_processes(2)
        .with_base_port(u16::MAX - 1);
    let cluster = Cluster::new(max_port);
    assert_eq!(cluster.machine_count(), 2);
    assert_eq!(cluster.process_capacity(), 2);
    assert_eq!(cluster.machine(1).unwrap().addr().port(), u16::MAX);
    let cluster2 = Cluster::new(c);
    assert_eq!(cluster2.machine_count(), 3);
    assert_eq!(cluster2.process_capacity(), 4);
}

#[test]
fn asymmetric_silent_cut_blocks_both_initiator_and_acceptor_directions() {
    let mut cluster = Cluster::new(cfg());
    let mut chooser = Chooser::seeded(11);
    let a_addr = cluster.machine(0).unwrap().addr();
    let b_addr = cluster.machine(1).unwrap().addr();
    let (a_rx, a_tx) = (
        cluster.machine(0).unwrap().sock(0).unwrap(),
        cluster.machine(0).unwrap().sock(1).unwrap(),
    );
    let (b_rx, b_tx) = (
        cluster.machine(1).unwrap().sock(0).unwrap(),
        cluster.machine(1).unwrap().sock(1).unwrap(),
    );
    cluster.sockets_mut().bind_udp(a_rx, a_addr).unwrap();
    cluster.sockets_mut().bind_udp(b_rx, b_addr).unwrap();
    cluster.sockets_mut().connect_udp(a_tx, b_addr).unwrap();
    cluster.sockets_mut().connect_udp(b_tx, a_addr).unwrap();
    cluster.cut_silent(0, 1).unwrap();
    assert_eq!(
        cluster
            .sockets_mut()
            .udp_send(a_tx, b"drop", 0, &mut chooser)
            .unwrap(),
        4
    );
    let mut rx = [0u8; 16];
    assert_eq!(
        cluster.sockets_mut().udp_recv(b_rx, &mut rx, 0),
        Err(NetError::WouldBlock)
    );
    assert_eq!(
        cluster
            .sockets_mut()
            .udp_send(b_tx, b"ok", 0, &mut chooser)
            .unwrap(),
        2
    );
    assert_eq!(cluster.sockets_mut().udp_recv(a_rx, &mut rx, 0).unwrap(), 2);
    assert_eq!(&rx[..2], b"ok");
}

#[test]
fn tcp_silent_cut_acceptor_direction_addr_cuts_and_cut_table_full() {
    let mut cluster = Cluster::new(cfg());
    let mut chooser = Chooser::seeded(11);
    let a_addr = cluster.machine(0).unwrap().addr();
    let b_addr = cluster.machine(1).unwrap().addr();
    let a_listen = cluster.machine(0).unwrap().sock(1).unwrap();
    let a_conn = cluster.machine(0).unwrap().sock(2).unwrap();
    let b_tcp = cluster.machine(1).unwrap().sock(1).unwrap();
    let mut rx = [0u8; 16];
    cluster
        .sockets_mut()
        .listen(a_listen, a_addr, false)
        .unwrap();
    assert_eq!(
        cluster
            .sockets_mut()
            .connect(b_tcp, a_addr, 0, &mut chooser),
        Err(NetError::WouldBlock)
    );
    cluster.sockets_mut().accept(a_listen, a_conn).unwrap();
    cluster.cut_silent(0, 1).unwrap();
    assert_eq!(
        cluster
            .sockets_mut()
            .send(a_conn, b"stall", 0, &mut chooser),
        Err(NetError::WouldBlock)
    );
    assert_eq!(
        cluster
            .sockets_mut()
            .send(b_tcp, b"ok", 0, &mut chooser)
            .unwrap()
            .bytes(),
        2
    );
    assert_eq!(
        cluster
            .sockets_mut()
            .recv(a_conn, &mut rx, 0, &mut chooser)
            .unwrap(),
        2
    );
    cluster.cut_silent_addr(1, a_addr).unwrap();
    assert_eq!(cluster.cut_reset_addr(2, b_addr), Err(NetError::NoSpace));
    cluster.heal();
    cluster.cut_reset(0, 1).unwrap();
    assert_eq!(
        cluster.sockets_mut().send(a_conn, b"x", 0, &mut chooser),
        Err(NetError::ConnectionReset)
    );
    for (from, to) in [(0, 9), (9, 1), (0, 3), (3, 1)] {
        assert_eq!(cluster.cut_silent(from, to), Err(NetError::Invalid));
        assert_eq!(cluster.cut_reset(from, to), Err(NetError::Invalid));
    }
}

#[test]
fn duplicate_processes_reset_state_cuts_and_faults_on_recycle() {
    let mut cluster = Cluster::new(cfg());
    cluster.advance_ns(5_000);
    let dup_addr = SocketAddr::new(IpAddr::V4(Ipv4Addr::new(10, 0, 0, 200)), 19_000);
    assert_eq!(cluster.spawn_duplicate(3, dup_addr), Err(NetError::Invalid));
    let dup = cluster.spawn_duplicate(1, dup_addr).unwrap();
    assert_eq!(dup, 3);
    assert_eq!(cluster.machine(dup).unwrap().clock().global_now_ns(), 5_000);
    assert_eq!(cluster.spawn_duplicate(1, dup_addr), Err(NetError::NoSpace));
    assert_eq!(cluster.active_processes_for_node(1), 2);
    cluster.process_exit(1).unwrap();
    assert_eq!(cluster.active_processes_for_node(1), 1);

    let mut slots = [0u32; 4];
    assert_eq!(cluster.processes_for_node(1, &mut slots), 2);
    assert_eq!(&slots[..2], &[1, 3]);
    let mut small = [0u32; 1];
    assert_eq!(cluster.processes_for_node(1, &mut small), 1);
    assert_eq!(small, [1]);

    // Dirty dup's disk, fault rate, and cuts, then recycle.
    cluster
        .machine_mut(dup)
        .unwrap()
        .disk_mut()
        .set_faults(DiskFaults::NONE.with_sync_fail(1_000_000));
    cluster
        .machine_mut(dup)
        .unwrap()
        .disk_mut()
        .make_dir(b"/d", 0)
        .unwrap();
    cluster.cut_silent(dup, 0).unwrap();
    let fresh_digest = {
        let mut d = Digester::new();
        cluster.sockets().digest(&mut d);
        d.digest()
    };
    assert_eq!(cluster.stop_duplicate(1), Err(NetError::Invalid));
    assert_eq!(cluster.stop_duplicate(9), Err(NetError::Invalid));
    cluster.stop_duplicate(dup).unwrap();
    assert_eq!(cluster.stop_duplicate(dup), Err(NetError::Invalid));
    let after_stop = {
        let mut d = Digester::new();
        cluster.sockets().digest(&mut d);
        d.digest()
    };
    assert_ne!(after_stop, fresh_digest);
    let dup2 = cluster.spawn_duplicate(2, dup_addr).unwrap();
    assert_eq!(
        cluster.machine(dup2).unwrap().disk().faults(),
        DiskFaults::NONE
    );
    assert!(cluster.machine(dup2).unwrap().disk().contents().is_empty());
}

#[test]
fn cluster_advance_clocks_lifecycle_and_untimed_digest() {
    let mut a = Cluster::new(cfg());
    let mut b = Cluster::new(cfg());
    let mut chooser = Chooser::seeded(5);
    a.machine_mut(0).unwrap().clock_mut().set_drift_ppm(100_000);
    b.machine_mut(0).unwrap().clock_mut().set_drift_ppm(100_000);
    b.advance_ns(1_000_000);
    assert_eq!(b.global_now_ns(), 1_000_000);
    assert_eq!(b.machine(0).unwrap().clock().local_mono_ns(), 1_100_000);
    assert_eq!(b.machine(1).unwrap().clock().local_mono_ns(), 1_000_000);

    let timed = |c: &Cluster| {
        let mut d = Digester::new();
        c.digest(&mut d);
        d.digest()
    };
    let untimed = |c: &Cluster| {
        let mut d = Digester::new();
        c.digest_untimed(&mut d);
        d.digest()
    };
    assert_ne!(timed(&a), timed(&b));
    assert_eq!(untimed(&a), untimed(&b));

    let rw = OpenFlags::NONE
        .with_read(true)
        .with_write(true)
        .with_create(true);
    a.machine_mut(0)
        .unwrap()
        .disk_mut()
        .open(0, b"/k", rw, 0)
        .unwrap();
    assert_eq!(
        a.machine_mut(0)
            .unwrap()
            .disk_mut()
            .write(0, 0, b"v1", 0, &mut chooser)
            .unwrap(),
        2
    );
    let snap = a.machine(0).unwrap().disk().contents();
    assert_ne!(untimed(&a), untimed(&b));

    a.process_exit(0).unwrap();
    assert!(!a.machine(0).unwrap().is_alive());
    assert_eq!(
        a.machine(0).unwrap().disk().contents().file(b"/k"),
        Some(&b"v1"[..])
    );
    a.restart(0).unwrap();
    assert!(a.machine(0).unwrap().is_alive());
    let mut drop_chooser = Chooser::scripted(Script::new(&[0], 0));
    a.power_loss(0, &mut drop_chooser).unwrap();
    assert!(a.machine(0).unwrap().disk().is_durable());
    assert!(a.machine(0).unwrap().disk().contents().is_empty());

    let mut bad = Contents::new(cfg().disk_config());
    bad.add_file(b"/missing/x", b"1").unwrap();
    assert_eq!(a.restore_disk(0, &bad), Ok(Err(DiskError::NotFound)));
    a.restore_disk(0, &snap).unwrap().unwrap();
    assert_eq!(
        a.machine(0).unwrap().disk().contents().file(b"/k"),
        Some(&b"v1"[..])
    );
    a.wipe_disk(0).unwrap();
    assert!(a.machine(0).unwrap().disk().contents().is_empty());
    for bad_slot in [3, 9] {
        assert_eq!(a.process_exit(bad_slot), Err(NetError::Invalid));
        assert_eq!(a.power_loss(bad_slot, &mut chooser), Err(NetError::Invalid));
        assert_eq!(a.restart(bad_slot), Err(NetError::Invalid));
        assert_eq!(a.wipe_disk(bad_slot), Err(NetError::Invalid));
        assert_eq!(a.restore_disk(bad_slot, &snap), Err(NetError::Invalid));
    }
}

#[test]
#[should_panic(expected = "machines must be positive")]
fn zero_machines_panics() {
    let _c = Cluster::new(ClusterConfig::BASE.with_machines(0));
}

#[test]
#[should_panic(expected = "max_processes must be at least machines")]
fn fewer_processes_than_machines_panics() {
    let _c = Cluster::new(ClusterConfig::BASE.with_machines(3).with_max_processes(2));
}

#[test]
#[should_panic(expected = "sockets_per_process must be positive")]
fn zero_sockets_per_process_panics() {
    let _c = Cluster::new(ClusterConfig::BASE.with_sockets_per_process(0));
}

#[test]
#[should_panic(expected = "max_processes * sockets_per_process overflow")]
fn socket_count_overflow_panics() {
    let _c = Cluster::new(
        ClusterConfig::BASE
            .with_max_processes(u32::MAX)
            .with_sockets_per_process(2),
    );
}

#[test]
#[should_panic(expected = "base_port + max_processes overflows u16")]
fn port_range_overflow_panics() {
    let _c = Cluster::new(
        ClusterConfig::BASE
            .with_machines(2)
            .with_max_processes(2)
            .with_base_port(u16::MAX),
    );
}
