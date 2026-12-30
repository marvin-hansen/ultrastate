// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Exhaustive single-node exploration harness checking `docs/PROOF_TRANSFER.md`
//! Rules 1–6 over `Cluster`, `IoQueue`, and `ScriptedPeer` via state invariants.

use super::rules_codec::{decode_state, decode_valid_frame, encode_frame, encode_state, step_node};
use std::hash::Hasher;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use ultrastate_sim::{
    Chooser, Cluster, ClusterConfig, Contents, Digest, Digester, DiskConfig, IoOp, IoQueue,
    NetConfig, OpenFlags, PeerAction, QueueConfig, ScriptedPeer,
};
use ultrastate_sweep::{explore_cloned, Bounds, ExploreError, Scenario, Seen, Stepped};

const RW: OpenFlags = OpenFlags::NONE
    .with_read(true)
    .with_write(true)
    .with_create(true);
const RO: OpenFlags = OpenFlags::NONE.with_read(true);
const DIR: OpenFlags = OpenFlags::NONE.with_read(true).with_directory(true);
const INVARIANTS: [&str; 6] = [
    "rule1_persisted_init",
    "rule2_step_only",
    "rule3_valid_frame_only",
    "rule4_store_before_send",
    "rule5_no_stale_or_wiped_restart",
    "rule6_single_active_process",
];
const CASES: [&str; 1] = ["decided"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Bug {
    None,
    Rule1SkipInitPersist,
    Rule2BypassStep,
    Rule3AcceptForged,
    Rule4SendBeforeSyncCrash,
    Rule5ResumeStale,
    Rule5ResumeWiped,
    Rule6UnfencedDuplicate,
}

#[derive(Clone)]
struct RuleWorld {
    cluster: Cluster,
    queue: IoQueue,
    peer: ScriptedPeer,
    chooser: Chooser,
    stale_snap: Contents,
    bug: Bug,
    phase: u8,
    ballot: u16,
    val: u16,
    last_seq: u8,
    step_events: Vec<(u16, u16)>,
    legit_frames: Vec<[u8; 9]>,
    applied_frames: Vec<[u8; 9]>,
    durable_high_water: (u16, u16),
    wire_sent: Option<(u16, u16)>,
    pre_restart_wire_ok: bool,
    restarted: bool,
    votes_after_restart: u8,
    halted: bool,
}

impl RuleWorld {
    fn disk_state(&mut self) -> Option<(u32, u16, u16)> {
        let m = self.cluster.machine_mut(0)?;
        let d = m.disk_mut();
        d.open(0, b"/st", RO, 0).ok()?;
        let mut buf = [0u8; 8];
        let n = d.read(0, 0, &mut buf, 0, &mut self.chooser).ok()?;
        let _c = d.close(0, 0);
        decode_state(&buf[..n])
    }

    fn setup_udp_pair(&mut self) {
        let (a0, a1) = (
            self.cluster.machine(0).expect("m0").addr(),
            self.cluster.machine(1).expect("m1").addr(),
        );
        let (rx0, tx0) = (
            self.cluster.machine(0).expect("m0").sock(0).expect("rx0"),
            self.cluster.machine(0).expect("m0").sock(1).expect("tx0"),
        );
        let (rx1, tx1) = (
            self.cluster.machine(1).expect("m1").sock(0).expect("rx1"),
            self.cluster.machine(1).expect("m1").sock(1).expect("tx1"),
        );
        self.cluster.sockets_mut().bind_udp(rx0, a0).expect("bind0");
        self.cluster.sockets_mut().bind_udp(rx1, a1).expect("bind1");
        self.cluster
            .sockets_mut()
            .connect_udp(tx0, a1)
            .expect("conn0");
        self.cluster
            .sockets_mut()
            .connect_udp(tx1, a0)
            .expect("conn1");
    }

    fn step_init(&mut self) {
        self.setup_udp_pair();
        if self.bug == Bug::Rule1SkipInitPersist {
            self.step_events.push((1, 7));
            (self.ballot, self.val) = step_node(self.ballot, self.val, 1, 7);
            self.phase = 4;
            return;
        }
        let m0 = self.cluster.machine_mut(0).expect("m0");
        m0.disk_mut().open(0, b"/st", RW, 0).expect("open");
        let st = encode_state(0, 0, 0);
        let _w = m0.disk_mut().write(0, 0, &st, 0, &mut self.chooser);
        m0.disk_mut().sync(0, 0, &mut self.chooser).expect("sync");
        m0.disk_mut().open(1, b"/", DIR, 0).expect("open root");
        m0.disk_mut()
            .sync(1, 0, &mut self.chooser)
            .expect("sync root");
        self.stale_snap = m0.disk().contents();
        let _c = m0.disk_mut().close(1, 0);
        self.phase = 1;
    }

    fn step_peer_and_mutate(&mut self) {
        let tx1 = self.cluster.machine(1).expect("m1").sock(1).expect("tx1");
        let rx0 = self.cluster.machine(0).expect("m0").sock(0).expect("rx0");
        // SendBytes (forged), FlipBit (corrupted), and ReplayLast (duplicate).
        let _s1 = self
            .peer
            .step_sockets(self.cluster.sockets_mut(), tx1, &mut self.chooser);
        let mut rx = [0u8; 16];
        if let Ok(n) = self.cluster.sockets_mut().udp_recv(rx0, &mut rx, 0) {
            let valid = decode_valid_frame(&rx[..n], self.last_seq)
                .filter(|_| n == 9 && self.legit_frames.iter().any(|f| f.as_slice() == &rx[..n]));
            if let Some((b, v, seq)) = valid {
                self.step_events.push((b, v));
                (self.ballot, self.val) = step_node(self.ballot, self.val, b, v);
                self.last_seq = seq;
                if let Ok(arr) = <[u8; 9]>::try_from(&rx[..n]) {
                    self.applied_frames.push(arr);
                }
            } else if self.bug == Bug::Rule3AcceptForged {
                if let Ok(arr) = <[u8; 9]>::try_from(&rx[..n]) {
                    self.applied_frames.push(arr);
                }
            }
        }
        if self.bug == Bug::Rule2BypassStep {
            self.val = 42;
        }
        self.phase = 2;
    }

    fn step_store_and_send(&mut self) {
        let (nb, nv) = step_node(self.ballot, self.val, 1, 7);
        let st = encode_state(0, nb, nv);
        let frame = encode_frame(nb, nv, 0, 1);
        let tx0 = self.cluster.machine(0).expect("m0").sock(1).expect("tx0");
        let mut rx = [0u8; 16];
        if self.bug == Bug::Rule4SendBeforeSyncCrash {
            let _w = self.queue.submit(IoOp::Write {
                handle: 0,
                at: 0,
                data: &st,
            });
            let _u = self.queue.submit(IoOp::UdpSend {
                sock: tx0,
                data: &frame,
            });
            let (m0, sockets) = self.cluster.split_mut(0).expect("m0+sockets");
            self.queue
                .power_loss(m0.disk_mut(), sockets, &mut self.chooser);
            self.phase = 3;
            return;
        }
        let _w = self.queue.submit(IoOp::Write {
            handle: 0,
            at: 0,
            data: &st,
        });
        let (m0, sockets) = self.cluster.split_mut(0).expect("m0+sockets");
        let _pw = self
            .queue
            .poll(m0.disk_mut(), sockets, &mut rx, &mut self.chooser);
        let _sy = self.queue.submit(IoOp::Sync { handle: 0 });
        let _ps = self
            .queue
            .poll(m0.disk_mut(), sockets, &mut rx, &mut self.chooser);
        self.durable_high_water = (nb, nv);
        self.step_events.push((1, 7));
        if self.bug != Bug::Rule2BypassStep {
            (self.ballot, self.val) = (nb, nv);
        }
        self.legit_frames.push(frame);
        let _u = self.queue.submit(IoOp::UdpSend {
            sock: tx0,
            data: &frame,
        });
        let _pu = self
            .queue
            .poll(m0.disk_mut(), sockets, &mut rx, &mut self.chooser);
        self.queue
            .power_loss(m0.disk_mut(), sockets, &mut self.chooser);
        self.phase = 3;
    }

    fn step_crash_and_check(&mut self) {
        let rx1 = self.cluster.machine(1).expect("m1").sock(0).expect("rx1");
        let mut rx = [0u8; 16];
        if let Ok(n) = self.cluster.sockets_mut().udp_recv(rx1, &mut rx, 0) {
            if let Some((b, v, _)) = decode_valid_frame(&rx[..n], 0) {
                self.wire_sent = Some((b, v));
            }
        }
        let mut probe = self.clone();
        self.pre_restart_wire_ok = match (self.wire_sent, probe.disk_state()) {
            (Some((wb, wv)), on_disk) => on_disk == Some((0, wb, wv)),
            (None, _) => true,
        };
        if self.bug == Bug::Rule5ResumeStale {
            let _res = self.cluster.restore_disk(0, &self.stale_snap);
            self.restarted = true;
            self.votes_after_restart = 1;
        } else if self.bug == Bug::Rule5ResumeWiped {
            let _res = self.cluster.wipe_disk(0);
            self.restarted = true;
            self.votes_after_restart = 1;
        }
        if self.bug == Bug::Rule6UnfencedDuplicate {
            let dup_addr = SocketAddr::new(IpAddr::V4(Ipv4Addr::new(10, 0, 0, 99)), 12_000);
            let _dup = self.cluster.spawn_duplicate(0, dup_addr);
        }
        self.halted = true;
        self.phase = 4;
    }

    fn evaluate_seen(&self) -> Seen {
        let mut probe = self.clone();
        let on_disk = probe.disk_state();
        let mut s = Seen::new().settled(self.halted);
        if !self.restarted && (self.ballot > 0 || self.wire_sent.is_some()) && on_disk.is_none() {
            s = s.broken(0);
        }
        let (mut eb, mut ev) = (0u16, 0u16);
        for &(nb, nv) in &self.step_events {
            (eb, ev) = step_node(eb, ev, nb, nv);
        }
        if self.val != ev || self.ballot != eb {
            s = s.broken(1);
        }
        if self
            .applied_frames
            .iter()
            .any(|f| !self.legit_frames.contains(f))
        {
            s = s.broken(2);
        }
        if self.phase >= 4 && !self.pre_restart_wire_ok {
            s = s.broken(3);
        }
        if self.restarted
            && self.votes_after_restart > 0
            && on_disk.is_none_or(|(_, b, v)| (b, v) < self.durable_high_water)
        {
            s = s.broken(4);
        }
        let live_node0 = (0..self.cluster.process_capacity())
            .filter(|&slot| self.cluster.machine(slot).is_some_and(|m| m.node_id() == 0))
            .count();
        if live_node0 > 1 {
            s = s.broken(5);
        }
        if self.halted && self.wire_sent.is_some() && self.pre_restart_wire_ok {
            s = s.reached(0);
        }
        s
    }
}

struct RuleScenario {
    bug: Bug,
}

impl Scenario for RuleScenario {
    type World = RuleWorld;

    fn build(&self, chooser: Chooser) -> Self::World {
        let disk_cfg = DiskConfig::BASE
            .with_max_files(2)
            .with_max_dirs(1)
            .with_max_bytes_per_file(128)
            .with_max_name_len(16)
            .with_write_log_entries(4)
            .with_write_log_bytes(128)
            .with_handles(2);
        let cluster = Cluster::new(
            ClusterConfig::BASE
                .with_machines(2)
                .with_max_processes(3)
                .with_sockets_per_process(2)
                .with_disk_config(disk_cfg)
                .with_net_config(NetConfig::BASE.with_rx_buf_bytes(64).with_max_cuts(2)),
        );
        let queue = IoQueue::new(
            QueueConfig::BASE
                .with_max_slots(4)
                .with_payload_arena_bytes(64)
                .with_max_op_bytes(16)
                .with_max_path_bytes(16),
        );
        let actions = [
            PeerAction::SendBytes { offset: 0, len: 9 },
            PeerAction::FlipBit { offset: 2, bit: 0 },
            PeerAction::ReplayLast,
        ];
        let peer = ScriptedPeer::new(&actions, b"BAD!FRAME", 16);
        RuleWorld {
            cluster,
            queue,
            peer,
            chooser,
            stale_snap: Contents::new(disk_cfg),
            bug: self.bug,
            phase: 0,
            ballot: 0,
            val: 0,
            last_seq: 0,
            step_events: Vec::new(),
            legit_frames: Vec::new(),
            applied_frames: Vec::new(),
            durable_high_water: (0, 0),
            wire_sent: None,
            pre_restart_wire_ok: true,
            restarted: false,
            votes_after_restart: 0,
            halted: false,
        }
    }

    fn chooser<'w>(&self, world: &'w Self::World) -> &'w Chooser {
        &world.chooser
    }

    fn chooser_mut<'w>(&self, world: &'w mut Self::World) -> &'w mut Chooser {
        &mut world.chooser
    }

    fn step(&self, world: &mut Self::World) -> Stepped {
        match world.phase {
            0 => world.step_init(),
            1 => world.step_peer_and_mutate(),
            2 => world.step_store_and_send(),
            3 => world.step_crash_and_check(),
            _ => return Stepped::Ended,
        }
        if world.phase >= 4 {
            Stepped::Ended
        } else {
            Stepped::Going
        }
    }

    fn digest(&self, world: &Self::World, d: &mut Digester) {
        world.cluster.digest_untimed(d);
        world.queue.digest(d);
        world.peer.digest(d);
        d.write_u8(world.phase);
        d.write_u16(world.ballot);
        d.write_u16(world.val);
        d.write_u8(world.last_seq);
        d.add(&world.step_events);
        d.add(&world.legit_frames);
        d.add(&world.applied_frames);
        d.add(&world.durable_high_water);
        d.add(&world.wire_sent);
        d.add(&world.pre_restart_wire_ok);
        d.add(&world.restarted);
        d.write_u8(world.votes_after_restart);
        d.add(&world.halted);
    }

    fn same(&self, _a: &Self::World, _b: &Self::World) -> Option<bool> {
        None
    }

    fn seen(&self, world: &Self::World) -> Seen {
        world.evaluate_seen()
    }

    fn invariants(&self) -> &'static [&'static str] {
        &INVARIANTS
    }

    fn cases(&self) -> &'static [&'static str] {
        &CASES
    }

    fn bounds(&self) -> Bounds {
        Bounds::new().faults(2).depth(16).states(10_000)
    }
}

#[test]
fn clean_node_passes_rules_1_to_6_and_reaches_decided() {
    let report = explore_cloned(&RuleScenario { bug: Bug::None }).expect("clean run");
    assert!(report.states() > 0);
}

#[test]
fn planted_bugs_catch_every_proof_transfer_rule() {
    let cases = [
        (Bug::Rule1SkipInitPersist, "rule1_persisted_init"),
        (Bug::Rule2BypassStep, "rule2_step_only"),
        (Bug::Rule3AcceptForged, "rule3_valid_frame_only"),
        (Bug::Rule4SendBeforeSyncCrash, "rule4_store_before_send"),
        (Bug::Rule5ResumeStale, "rule5_no_stale_or_wiped_restart"),
        (Bug::Rule5ResumeWiped, "rule5_no_stale_or_wiped_restart"),
        (Bug::Rule6UnfencedDuplicate, "rule6_single_active_process"),
    ];
    for (bug, expected_prop) in cases {
        let err = explore_cloned(&RuleScenario { bug }).expect_err(expected_prop);
        assert!(
            matches!(err, ExploreError::Broken { property, .. } if property == expected_prop),
            "expected Broken({expected_prop}), got {err:?}"
        );
    }
}
