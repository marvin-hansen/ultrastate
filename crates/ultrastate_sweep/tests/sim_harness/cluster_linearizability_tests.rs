// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Seeded 3-node quorum atomic register (ABD-style) sending encoded RPC
//! datagrams both ways over `Cluster::sockets_mut()`, checked with
//! `LinearizabilityTester` across drifted/jumping clocks, asymmetric
//! `cut_silent`/`heal`, minority `power_loss`/`restart`, and two writers with
//! overlapping concurrent operations.

use ultrastate_sim::{
    Chooser, Cluster, ClusterConfig, DiskConfig, NetConfig, NetFaults, OpenFlags,
};
use ultrastate_sweep::{ConsistencyTester, LinearizabilityTester, SequentialSpec};

const RW: OpenFlags = OpenFlags::NONE
    .with_read(true)
    .with_write(true)
    .with_create(true);
const RO: OpenFlags = OpenFlags::NONE.with_read(true);
const DIR: OpenFlags = OpenFlags::NONE.with_read(true).with_directory(true);
type Entry = (u64, u32, u64);

#[derive(Clone, Debug, PartialEq, Eq)]
struct RegisterSpec(u64);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum RegOp {
    Read,
    Write(u64),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum RegRet {
    ReadOk(u64),
    WriteOk,
}

impl SequentialSpec for RegisterSpec {
    type Op = RegOp;
    type Ret = RegRet;

    fn invoke(&mut self, op: &Self::Op) -> Self::Ret {
        match *op {
            RegOp::Read => RegRet::ReadOk(self.0),
            RegOp::Write(v) => {
                self.0 = v;
                RegRet::WriteOk
            }
        }
    }
}

fn encode_rpc(tag: u8, from: u32, e: Entry) -> [u8; 25] {
    let mut b = [0u8; 25];
    b[0] = tag;
    b[1..5].copy_from_slice(&from.to_le_bytes());
    b[5..13].copy_from_slice(&e.0.to_le_bytes());
    b[13..17].copy_from_slice(&e.1.to_le_bytes());
    b[17..25].copy_from_slice(&e.2.to_le_bytes());
    b
}

fn decode_rpc(b: &[u8]) -> Option<(u8, u32, Entry)> {
    if b.len() != 25 {
        return None;
    }
    let from = u32::from_le_bytes([b[1], b[2], b[3], b[4]]);
    let ts = u64::from_le_bytes([b[5], b[6], b[7], b[8], b[9], b[10], b[11], b[12]]);
    let w = u32::from_le_bytes([b[13], b[14], b[15], b[16]]);
    let v = u64::from_le_bytes([b[17], b[18], b[19], b[20], b[21], b[22], b[23], b[24]]);
    Some((b[0], from, (ts, w, v)))
}

fn make_cluster() -> Cluster {
    let disk_cfg = DiskConfig::BASE
        .with_max_files(2)
        .with_max_dirs(1)
        .with_max_bytes_per_file(64)
        .with_max_name_len(16)
        .with_write_log_entries(4)
        .with_write_log_bytes(128)
        .with_handles(2);
    let mut cluster = Cluster::new(
        ClusterConfig::BASE
            .with_machines(3)
            .with_max_processes(3)
            .with_sockets_per_process(2)
            .with_disk_config(disk_cfg)
            .with_net_config(NetConfig::BASE.with_rx_buf_bytes(256).with_max_cuts(8)),
    );
    cluster
        .sockets_mut()
        .set_faults(NetFaults::NONE.with_udp_drop(100_000));
    cluster
        .machine_mut(0)
        .expect("m0")
        .clock_mut()
        .set_drift_ppm(10_000);
    cluster
        .machine_mut(1)
        .expect("m1")
        .clock_mut()
        .set_drift_ppm(-20_000);
    cluster
        .machine_mut(1)
        .expect("m1")
        .clock_mut()
        .jump_wall_ns(-5_000_000);
    cluster
        .machine_mut(2)
        .expect("m2")
        .clock_mut()
        .set_drift_ppm(5_000);
    cluster
}

fn bind_udp_mesh(cluster: &mut Cluster) {
    for n in 0..3u32 {
        let addr = cluster.machine(n).expect("m").addr();
        let rx = cluster.machine(n).expect("m").sock(0).expect("rx");
        cluster.sockets_mut().bind_udp(rx, addr).expect("bind");
    }
}

fn persist_entry(cluster: &mut Cluster, node: u32, e: Entry, c: &mut Chooser) {
    let mut buf = [0u8; 20];
    buf[..8].copy_from_slice(&e.0.to_le_bytes());
    buf[8..12].copy_from_slice(&e.1.to_le_bytes());
    buf[12..20].copy_from_slice(&e.2.to_le_bytes());
    let d = cluster.machine_mut(node).expect("node").disk_mut();
    d.open(0, b"/reg", RW, 0).expect("open");
    let _w = d.write(0, 0, &buf, 0, c).expect("write");
    d.sync(0, 0, c).expect("sync");
    d.open(1, b"/", DIR, 0).expect("root");
    d.sync(1, 0, c).expect("sync root");
    d.close(1, 0).expect("close root");
    d.close(0, 0).expect("close");
}

fn load_entry(cluster: &mut Cluster, node: u32, c: &mut Chooser) -> Entry {
    let d = cluster.machine_mut(node).expect("node").disk_mut();
    if d.open(0, b"/reg", RO, 0).is_err() {
        return (0, 0, 0);
    }
    let mut buf = [0u8; 20];
    let n = d.read(0, 0, &mut buf, 0, c).unwrap_or(0);
    let _cl = d.close(0, 0);
    if n < 20 {
        return (0, 0, 0);
    }
    (
        u64::from_le_bytes([
            buf[0], buf[1], buf[2], buf[3], buf[4], buf[5], buf[6], buf[7],
        ]),
        u32::from_le_bytes([buf[8], buf[9], buf[10], buf[11]]),
        u64::from_le_bytes([
            buf[12], buf[13], buf[14], buf[15], buf[16], buf[17], buf[18], buf[19],
        ]),
    )
}

/// Sends a two-way UDP RPC (`tag = 1` read, `tag = 2` write) over
/// `Cluster::sockets_mut()` so both forward and reverse silent cuts apply.
fn rpc_peer(
    cluster: &mut Cluster,
    coord: u32,
    peer: u32,
    tag: u8,
    payload: Entry,
    c: &mut Chooser,
) -> Option<Entry> {
    if peer == coord {
        if tag == 2 && payload > load_entry(cluster, coord, c) {
            persist_entry(cluster, coord, payload, c);
        }
        return Some(load_entry(cluster, coord, c));
    }
    let (c_addr, c_rx, c_tx) = {
        let m = cluster.machine(coord).expect("coord");
        (m.addr(), m.sock(0).expect("crx"), m.sock(1).expect("ctx"))
    };
    let (p_addr, p_rx, p_tx) = {
        let m = cluster.machine(peer).expect("peer");
        (m.addr(), m.sock(0).expect("prx"), m.sock(1).expect("ptx"))
    };
    let req = encode_rpc(tag, coord, payload);
    cluster.sockets_mut().connect_udp(c_tx, p_addr).expect("tx");
    let _s = cluster.sockets_mut().udp_send(c_tx, &req, 0, c);
    let mut buf = [0u8; 32];
    let n = cluster.sockets_mut().udp_recv(p_rx, &mut buf, 0).ok()?;
    let (rtag, from, entry) = decode_rpc(&buf[..n])?;
    if rtag == 2 && entry > load_entry(cluster, peer, c) {
        persist_entry(cluster, peer, entry, c);
    }
    let local = load_entry(cluster, peer, c);
    let _from = from;
    let ack = encode_rpc(rtag + 10, peer, local);
    cluster.sockets_mut().connect_udp(p_tx, c_addr).expect("rx");
    let _a = cluster.sockets_mut().udp_send(p_tx, &ack, 0, c);
    let m = cluster.sockets_mut().udp_recv(c_rx, &mut buf, 0).ok()?;
    let (_, _, replied) = decode_rpc(&buf[..m])?;
    Some(replied)
}

fn read_phase(cluster: &mut Cluster, coord: u32, c: &mut Chooser) -> Option<(Vec<u32>, Entry)> {
    let mut peers = Vec::new();
    let mut best = (0, 0, 0);
    for peer in 0..3u32 {
        if let Some(e) = rpc_peer(cluster, coord, peer, 1, (0, 0, 0), c) {
            peers.push(peer);
            if e > best {
                best = e;
            }
        }
    }
    (peers.len() >= 2).then_some((peers, best))
}

fn write_phase(cluster: &mut Cluster, coord: u32, e: Entry, c: &mut Chooser) -> usize {
    let mut acks = 0usize;
    for peer in 0..3u32 {
        if rpc_peer(cluster, coord, peer, 2, e, c).is_some() {
            acks += 1;
        }
    }
    acks
}

fn apply_fault_step(cluster: &mut Cluster, step: u64, c: &mut Chooser) {
    cluster.advance_ns(1_000_000);
    let (m0, m1) = (
        cluster.machine(0).expect("m0"),
        cluster.machine(1).expect("m1"),
    );
    assert_ne!(m0.clock().local_mono_ns(), m1.clock().local_mono_ns());
    assert!(m1.clock().wall_ns() < m0.clock().wall_ns());
    assert!(m1.clock().unix_secs() <= m0.clock().unix_secs());
    match step {
        2 => {
            cluster.cut_silent(0, 2).expect("cut 0->2");
            cluster.cut_silent(1, 2).expect("cut 1->2");
        }
        4 => {
            cluster.power_loss(2, c).expect("power_loss");
            cluster.restart(2).expect("restart");
            let addr = cluster.machine(2).expect("m2").addr();
            let rx = cluster.machine(2).expect("m2").sock(0).expect("rx2");
            cluster.sockets_mut().bind_udp(rx, addr).expect("rebind");
        }
        6 => cluster.heal(),
        8 => cluster.cut_silent(1, 0).expect("cut 1->0"),
        10 => cluster.heal(),
        _ => {}
    }
}

fn run_quorum_schedule(seed: u64, stale_bug: bool) -> (bool, usize) {
    let mut cluster = make_cluster();
    bind_udp_mesh(&mut cluster);
    let mut c = Chooser::seeded(seed);
    let mut tester = LinearizabilityTester::new(RegisterSpec(0));
    let mut ops_done = 0usize;

    for step in 0..12u64 {
        apply_fault_step(&mut cluster, step, &mut c);
        let (w_tid, r_tid) = ((step * 2) as u32, (step * 2 + 1) as u32);
        if stale_bug && step == 5 {
            let stale_val = load_entry(&mut cluster, 2, &mut c).2;
            assert!(tester.on_invoke(r_tid, RegOp::Read).is_ok());
            assert!(tester.on_return(r_tid, RegRet::ReadOk(stale_val)).is_ok());
            ops_done += 1;
        } else if step % 3 == 0 {
            let coord = ((step / 3) % 2) as u32;
            if let Some((peers, cur)) = read_phase(&mut cluster, coord, &mut c) {
                let entry = (cur.0 + 1, coord, step + 1);
                assert!(tester.on_invoke(w_tid, RegOp::Write(entry.2)).is_ok());
                let _first_ack = rpc_peer(&mut cluster, coord, peers[0], 2, entry, &mut c);
                let reader = 1 - coord;
                if let Some((_, best)) = read_phase(&mut cluster, reader, &mut c) {
                    assert!(tester.on_invoke(r_tid, RegOp::Read).is_ok());
                    if write_phase(&mut cluster, reader, best, &mut c) >= 2 {
                        assert!(tester.on_return(r_tid, RegRet::ReadOk(best.2)).is_ok());
                        ops_done += 1;
                    }
                }
                if write_phase(&mut cluster, coord, entry, &mut c) >= 2 {
                    assert!(tester.on_return(w_tid, RegRet::WriteOk).is_ok());
                    ops_done += 1;
                }
            }
        } else if let Some((_, best)) = read_phase(&mut cluster, (step % 2) as u32, &mut c) {
            assert!(tester.on_invoke(r_tid, RegOp::Read).is_ok());
            if write_phase(&mut cluster, (step % 2) as u32, best, &mut c) >= 2 {
                assert!(tester.on_return(r_tid, RegRet::ReadOk(best.2)).is_ok());
                ops_done += 1;
            }
        }
    }
    (tester.is_consistent(), ops_done)
}

#[test]
fn quorum_register_is_linearizable_across_seeds() {
    for seed in [1u64, 7, 19, 42] {
        let (ok, ops) = run_quorum_schedule(seed, false);
        assert!(ok, "seed {seed} was not linearizable");
        assert!(ops >= 4, "seed {seed} ran only {ops} ops");
    }
}

#[test]
fn unquorumed_stale_read_fails_linearizability() {
    let (ok, _ops) = run_quorum_schedule(7, true);
    assert!(!ok, "stale read must fail linearizability");
}
