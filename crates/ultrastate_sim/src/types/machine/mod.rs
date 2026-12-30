// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! One simulated machine owning a [`Disk`], a [`Clock`], and a socket range.

mod digest;

use crate::{Chooser, Clock, Contents, Disk, DiskConfig, DiskError, Sockets};
use core::ops::Range;
use std::net::SocketAddr;

/// One simulated machine (or process slot inside a [`Cluster`](crate::Cluster))
/// owning an independent [`Disk`], [`Clock`], and slice of socket slots inside
/// a shared [`Sockets`] pool.
#[derive(Clone)]
pub struct Machine {
    node_id: u32,
    addr: SocketAddr,
    sock_start: u32,
    sock_end: u32,
    disk: Disk,
    clock: Clock,
    alive: bool,
}

impl Machine {
    /// Creates a live machine for `node_id` listening at `addr`, owning socket
    /// slots `socks`, a fresh disk sized by `disk_config`, and `clock`.
    #[must_use]
    pub fn new(
        node_id: u32,
        addr: SocketAddr,
        socks: Range<u32>,
        disk_config: DiskConfig,
        clock: Clock,
    ) -> Self {
        Self {
            node_id,
            addr,
            sock_start: socks.start,
            sock_end: socks.end,
            disk: Disk::new(disk_config),
            clock,
            alive: true,
        }
    }

    /// Logical node ID this process serves.
    #[must_use]
    pub const fn node_id(&self) -> u32 {
        self.node_id
    }

    /// Network address associated with this machine or process slot.
    #[must_use]
    pub const fn addr(&self) -> SocketAddr {
        self.addr
    }

    /// Range of socket slots owned inside the shared [`Sockets`] pool.
    #[must_use]
    pub const fn socks(&self) -> Range<u32> {
        self.sock_start..self.sock_end
    }

    /// Maps a machine-local socket index to its global slot inside [`Sockets`].
    #[must_use]
    pub fn sock(&self, local_idx: u32) -> Option<u32> {
        let slot = self.sock_start.checked_add(local_idx)?;
        (slot < self.sock_end).then_some(slot)
    }

    /// The machine's disk.
    #[must_use]
    pub const fn disk(&self) -> &Disk {
        &self.disk
    }

    /// The machine's disk, mutably.
    pub const fn disk_mut(&mut self) -> &mut Disk {
        &mut self.disk
    }

    /// The machine's local clock.
    #[must_use]
    pub const fn clock(&self) -> &Clock {
        &self.clock
    }

    /// The machine's local clock, mutably.
    pub const fn clock_mut(&mut self) -> &mut Clock {
        &mut self.clock
    }

    /// Whether this process is currently running.
    #[must_use]
    pub const fn is_alive(&self) -> bool {
        self.alive
    }

    /// Sets whether this process is running.
    pub const fn set_alive(&mut self, alive: bool) {
        self.alive = alive;
    }

    /// Simulates a process crash: drops volatile socket slots, closes open
    /// handles while preserving written disk state (synced or unsynced), and
    /// marks the process stopped.
    pub fn process_exit(&mut self, sockets: &mut Sockets) {
        sockets.drop_range(self.socks());
        self.disk.process_exit();
        self.alive = false;
    }

    /// Simulates power loss: drops volatile socket slots, settles unsynced disk
    /// state through `chooser`, and marks the process stopped.
    pub fn power_loss(&mut self, sockets: &mut Sockets, chooser: &mut Chooser) {
        sockets.drop_range(self.socks());
        self.disk.power_loss(chooser);
        self.alive = false;
    }

    /// Marks a stopped process as running again without altering its disk.
    pub const fn restart(&mut self) {
        self.alive = true;
    }

    /// Drops sockets, wipes the disk in place without allocating, and marks the
    /// machine running with an empty disk.
    pub fn wipe_disk(&mut self, sockets: &mut Sockets) {
        sockets.drop_range(self.socks());
        self.disk.reset();
        self.alive = true;
    }

    /// Drops sockets and replaces the disk in place from `contents` without
    /// allocating.
    ///
    /// # Errors
    ///
    /// Returns [`DiskError`] if `contents` does not fit this machine's disk or
    /// names a missing or non-directory parent. Leaves the disk unchanged on
    /// error.
    pub fn restore_disk(
        &mut self,
        sockets: &mut Sockets,
        contents: &Contents,
    ) -> Result<(), DiskError> {
        self.disk.restore_from_contents(contents)?;
        sockets.drop_range(self.socks());
        self.alive = true;
        Ok(())
    }

    pub(crate) fn rebind_for_duplicate(
        &mut self,
        node_id: u32,
        addr: SocketAddr,
        global_now_ns: u64,
    ) {
        self.node_id = node_id;
        self.addr = addr;
        self.disk.reset();
        self.disk.set_faults(crate::DiskFaults::NONE);
        self.clock = Clock::new();
        self.clock.set_global_now_ns(global_now_ns);
        self.alive = true;
    }
}
