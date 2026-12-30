// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! A simulated disk, packet link, sockets, and the chooser that answers every
//! random decision of a simulation or an exploration. For tests alone: the
//! crate has no dependencies, names no I/O interface, and is not published.
//!
//! Every random decision goes through a [`Chooser`]: one drawn from a seed,
//! or one whose answers come from a [`Script`], so that an explorer can try
//! every answer to every decision and a list of answers replays as an
//! ordinary test. A [`Digester`] folds what decides a world's future into
//! 128 bits, and a part that leaves out its history implements [`Digest`].
//!
//! A [`Disk`] holds files and directories, with what is written apart from
//! what is durable, direct-transfer alignment enforcement, data-only sync, and
//! faults drawn at a rate or placed on an operation. Its [`Contents`] compare
//! two disks by what they hold.
//!
//! [`PacketLink`] carries whole packets between two ends with loss,
//! duplication, delay, and reordering. [`Sockets`] provides plain-call IP/Unix
//! stream sockets and UDP datagrams, routes, reset and TCP-safe silent cuts,
//! packet-boundary marks, placed faults, and two-phase hooks for external
//! zero-copy receive engines.
//!
//! [`Clock`], [`Machine`], and [`Cluster`] combine independent disks, drifted
//! and jumpable local clocks, shared sockets, asymmetric partitions, and
//! duplicate-process slots for multi-machine runs. [`ScriptedPeer`] steps
//! passively on raw bytes against [`Sockets`] or [`PacketLink`], and
//! [`IoQueue`] adds an opt-in split start-and-poll queue with canonical
//! digests and crash-in-flight settlement.
//!
//! The design follows TigerBeetle's deterministic simulation testing
//! (<https://github.com/tigerbeetle/tigerbeetle>): one seed decides every
//! random choice, so a run replays exactly, and simulated storage injects
//! the faults of real disks.

#![deny(unsafe_code)]

mod errors;
mod traits;
mod types;

pub use errors::{DiskError, NetError, PacketError, QueueError};
pub use traits::{Digest, Gather};
pub use types::{
    Asked, Branch, Chooser, Clock, Cluster, ClusterConfig, ConnectOutcome, Contents, Decision,
    Digester, Disk, DiskConfig, DiskFaultCounters, DiskFaults, End, Fault, IoOp, IoQueue, IoResult,
    Kind, Machine, NetAddr, NetConfig, NetFaultCounters, NetFaults, OpId, OpenFlags, PacketCounts,
    PacketFaults, PacketLink, PacketSizes, PeerAction, PeerStep, PlacedFault, PlacedNetFault, Prng,
    QueueConfig, RecvState, Script, ScriptedPeer, SendOutcome, Shut, Sockets, Status,
};
