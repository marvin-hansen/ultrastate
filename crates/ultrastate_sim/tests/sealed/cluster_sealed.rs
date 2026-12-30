// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Zero-allocation sealed run for [`Cluster`], [`Machine`], and [`Clock`].

use super::{sealed, Chooser, Contents, Digester, DiskConfig, NetConfig, OpenFlags};
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use ultrastate_sim::{Cluster, ClusterConfig};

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
