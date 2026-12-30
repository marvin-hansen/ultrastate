// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Multi-machine simulation world over a shared [`Sockets`] pool.

mod digest;
mod partitions;

use crate::{Chooser, Clock, ClusterConfig, Contents, DiskError, Machine, NetError, Sockets};
use std::net::{IpAddr, Ipv4Addr, SocketAddr};

/// Orchestrates `N` simulated [`Machine`]s (plus optional duplicate processes
/// bound to an existing node ID) over one shared [`Sockets`] pool and a single
/// global causality clock (`global_now_ns`).
///
/// Unlike two-ended [`PacketLink`](crate::PacketLink), `Cluster` models
/// multi-node IP/Unix stream and UDP networking with asymmetric partition cuts.
/// All storage and socket slots are allocated once at construction.
#[derive(Clone)]
pub struct Cluster {
    config: ClusterConfig,
    global_now_ns: u64,
    machines: Box<[Machine]>,
    allocated: Box<[bool]>,
    sockets: Sockets,
}

impl Cluster {
    /// Builds a cluster with `config.machines()` active primary nodes and
    /// `config.max_processes() - config.machines()` spare process slots.
    ///
    /// # Panics
    ///
    /// If `config` fails validation or its disk/network configs are invalid.
    #[must_use]
    pub fn new(config: ClusterConfig) -> Self {
        let net = config.validate();
        let cap = config.max_processes() as usize;
        let spp = config.sockets_per_process();
        let machines = (0..config.max_processes())
            .map(|slot| {
                let start = slot * spp;
                let end = start + spp;
                let last_octet = u8::try_from(1 + (slot % 250)).unwrap_or(1);
                let port = config.base_port().wrapping_add(slot as u16);
                let addr = SocketAddr::new(IpAddr::V4(Ipv4Addr::new(10, 0, 0, last_octet)), port);
                Machine::new(slot, addr, start..end, config.disk_config(), Clock::new())
            })
            .collect();
        let mut allocated = vec![false; cap].into_boxed_slice();
        for slot in allocated.iter_mut().take(config.machines() as usize) {
            *slot = true;
        }
        Self {
            config,
            global_now_ns: 0,
            machines,
            allocated,
            sockets: Sockets::new(net),
        }
    }

    /// Sizing configuration this cluster was built with.
    #[must_use]
    pub const fn config(&self) -> ClusterConfig {
        self.config
    }

    /// Single global monotonic causality clock in nanoseconds.
    #[must_use]
    pub const fn global_now_ns(&self) -> u64 {
        self.global_now_ns
    }

    /// Advances `global_now_ns` by `delta_ns` and updates every allocated
    /// machine's local [`Clock`] to observe the new global time.
    pub fn advance_ns(&mut self, delta_ns: u64) {
        self.global_now_ns = self.global_now_ns.saturating_add(delta_ns);
        for (slot, machine) in self.machines.iter_mut().enumerate() {
            if self.allocated[slot] {
                machine.clock_mut().set_global_now_ns(self.global_now_ns);
            }
        }
    }

    /// Number of primary logical nodes (`0..machine_count`).
    #[must_use]
    pub const fn machine_count(&self) -> u32 {
        self.config.machines()
    }

    /// Total pre-allocated process slots (primary plus duplicate slots).
    #[must_use]
    pub fn process_capacity(&self) -> u32 {
        self.machines.len() as u32
    }

    /// Returns the allocated machine at `slot`, or `None` if invalid or spare.
    #[must_use]
    pub fn machine(&self, slot: u32) -> Option<&Machine> {
        let idx = slot as usize;
        self.allocated
            .get(idx)
            .copied()
            .filter(|&on| on)
            .map(|_| &self.machines[idx])
    }

    /// Returns the allocated machine at `slot` mutably.
    ///
    /// Advance simulated time through [`advance_ns`](Self::advance_ns) rather
    /// than mutating a single machine's `global_now_ns` directly.
    pub fn machine_mut(&mut self, slot: u32) -> Option<&mut Machine> {
        let idx = slot as usize;
        if !self.allocated.get(idx).copied().unwrap_or(false) {
            return None;
        }
        Some(&mut self.machines[idx])
    }

    /// The shared socket pool connecting all machines.
    #[must_use]
    pub const fn sockets(&self) -> &Sockets {
        &self.sockets
    }

    /// The shared socket pool, mutably.
    pub const fn sockets_mut(&mut self) -> &mut Sockets {
        &mut self.sockets
    }

    /// Borrows both the allocated machine at `slot` and the shared [`Sockets`]
    /// pool mutably.
    pub fn split_mut(&mut self, slot: u32) -> Option<(&mut Machine, &mut Sockets)> {
        let idx = slot as usize;
        if !self.allocated.get(idx).copied().unwrap_or(false) {
            return None;
        }
        Some((&mut self.machines[idx], &mut self.sockets))
    }

    /// Crashes the process at `slot`, preserving written disk state.
    ///
    /// # Errors
    ///
    /// [`NetError::Invalid`] if `slot` is out of range or unallocated.
    pub fn process_exit(&mut self, slot: u32) -> Result<(), NetError> {
        let (machine, sockets) = self.split_mut(slot).ok_or(NetError::Invalid)?;
        machine.process_exit(sockets);
        Ok(())
    }

    /// Cuts power to the machine at `slot`, settling unsynced disk state via
    /// `chooser`.
    ///
    /// # Errors
    ///
    /// [`NetError::Invalid`] if `slot` is out of range or unallocated.
    pub fn power_loss(&mut self, slot: u32, chooser: &mut Chooser) -> Result<(), NetError> {
        let (machine, sockets) = self.split_mut(slot).ok_or(NetError::Invalid)?;
        machine.power_loss(sockets, chooser);
        Ok(())
    }

    /// Restarts the process at `slot` using its existing disk.
    ///
    /// # Errors
    ///
    /// [`NetError::Invalid`] if `slot` is out of range or unallocated.
    pub fn restart(&mut self, slot: u32) -> Result<(), NetError> {
        let machine = self.machine_mut(slot).ok_or(NetError::Invalid)?;
        machine.restart();
        Ok(())
    }

    /// Wipes the disk of `slot` in place without allocating.
    ///
    /// # Errors
    ///
    /// [`NetError::Invalid`] if `slot` is out of range or unallocated.
    pub fn wipe_disk(&mut self, slot: u32) -> Result<(), NetError> {
        let (machine, sockets) = self.split_mut(slot).ok_or(NetError::Invalid)?;
        machine.wipe_disk(sockets);
        Ok(())
    }

    /// Restores the disk of `slot` in place from `contents` without allocating.
    ///
    /// # Errors
    ///
    /// Returns `Err(NetError::Invalid)` if `slot` is out of range or
    /// unallocated, or `Ok(Err(DiskError))` if `contents` fails validation or
    /// restore on that machine's disk.
    pub fn restore_disk(
        &mut self,
        slot: u32,
        contents: &Contents,
    ) -> Result<Result<(), DiskError>, NetError> {
        let (machine, sockets) = self.split_mut(slot).ok_or(NetError::Invalid)?;
        Ok(machine.restore_disk(sockets, contents))
    }

    /// Binds a spare process slot to logical `node_id` at `addr` while any
    /// existing process for `node_id` stays live.
    ///
    /// # Errors
    ///
    /// [`NetError::Invalid`] if `node_id >= machine_count()`;
    /// [`NetError::NoSpace`] if no spare process slot remains.
    pub fn spawn_duplicate(&mut self, node_id: u32, addr: SocketAddr) -> Result<u32, NetError> {
        if node_id >= self.config.machines() {
            return Err(NetError::Invalid);
        }
        let start = self.config.machines() as usize;
        let idx = (start..self.allocated.len())
            .find(|&i| !self.allocated[i])
            .ok_or(NetError::NoSpace)?;
        self.machines[idx].rebind_for_duplicate(node_id, addr, self.global_now_ns);
        self.allocated[idx] = true;
        Ok(idx as u32)
    }

    /// Stops and frees a duplicate process slot (`slot >= machine_count()`).
    ///
    /// # Errors
    ///
    /// [`NetError::Invalid`] if `slot` is a primary slot, out of range, or not
    /// currently allocated.
    pub fn stop_duplicate(&mut self, slot: u32) -> Result<(), NetError> {
        let idx = slot as usize;
        if slot < self.config.machines() || !self.allocated.get(idx).copied().unwrap_or(false) {
            return Err(NetError::Invalid);
        }
        let socks = self.machines[idx].socks();
        self.machines[idx].process_exit(&mut self.sockets);
        self.sockets.clear_cuts_for(socks);
        self.machines[idx].disk_mut().reset();
        self.machines[idx]
            .disk_mut()
            .set_faults(crate::DiskFaults::NONE);
        self.allocated[idx] = false;
        Ok(())
    }

    /// Number of allocated live processes currently bound to `node_id`.
    #[must_use]
    pub fn active_processes_for_node(&self, node_id: u32) -> usize {
        self.machines
            .iter()
            .enumerate()
            .filter(|&(i, m)| self.allocated[i] && m.is_alive() && m.node_id() == node_id)
            .count()
    }

    /// Writes the allocated process slot IDs (alive or stopped) currently bound
    /// to `node_id` into `into`, returning how many were written.
    pub fn processes_for_node(&self, node_id: u32, into: &mut [u32]) -> usize {
        let mut written = 0usize;
        for (i, m) in self.machines.iter().enumerate() {
            if self.allocated[i] && m.node_id() == node_id {
                if let Some(dst) = into.get_mut(written) {
                    *dst = i as u32;
                    written += 1;
                } else {
                    break;
                }
            }
        }
        written
    }
}
