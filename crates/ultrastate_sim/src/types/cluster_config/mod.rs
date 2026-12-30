// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Fixed capacities for [`Cluster`](crate::Cluster).

use crate::{DiskConfig, NetConfig};

/// Pre-allocated sizing for a [`Cluster`](crate::Cluster).
///
/// The cluster reserves `max_processes` machine slots (`machines` primary
/// nodes plus `max_processes - machines` spare process slots), each owning
/// `sockets_per_process` slots inside one shared [`Sockets`](crate::Sockets)
/// pool.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ClusterConfig {
    machines: u32,
    max_processes: u32,
    sockets_per_process: u32,
    disk_config: DiskConfig,
    net_config: NetConfig,
    base_port: u16,
}

impl ClusterConfig {
    /// Default configuration: 3 machines, 6 max process slots, 4 sockets per
    /// process, base disk and network configs, and base port `10_000`.
    pub const BASE: Self = Self {
        machines: 3,
        max_processes: 6,
        sockets_per_process: 4,
        disk_config: DiskConfig::BASE,
        net_config: NetConfig::BASE,
        base_port: 10_000,
    };

    /// Number of primary logical machines (`0..machines`).
    #[must_use]
    pub const fn machines(self) -> u32 {
        self.machines
    }

    /// Total pre-allocated process slots (primary plus duplicate slots).
    #[must_use]
    pub const fn max_processes(self) -> u32 {
        self.max_processes
    }

    /// Number of socket slots reserved for each process slot.
    #[must_use]
    pub const fn sockets_per_process(self) -> u32 {
        self.sockets_per_process
    }

    /// Disk configuration used for every machine slot.
    #[must_use]
    pub const fn disk_config(self) -> DiskConfig {
        self.disk_config
    }

    /// Network configuration used for the shared socket pool.
    ///
    /// [`Cluster::new`](crate::Cluster::new) raises `sockets_max` to at least
    /// `max_processes * sockets_per_process` so every process slot receives its
    /// dedicated socket range.
    #[must_use]
    pub const fn net_config(self) -> NetConfig {
        self.net_config
    }

    /// Starting UDP/TCP port assigned to primary node `0` (`base_port + id`).
    #[must_use]
    pub const fn base_port(self) -> u16 {
        self.base_port
    }

    /// This config with [`machines`](Self::machines) set.
    #[must_use]
    pub const fn with_machines(mut self, n: u32) -> Self {
        self.machines = n;
        self
    }

    /// This config with [`max_processes`](Self::max_processes) set.
    #[must_use]
    pub const fn with_max_processes(mut self, n: u32) -> Self {
        self.max_processes = n;
        self
    }

    /// This config with [`sockets_per_process`](Self::sockets_per_process) set.
    #[must_use]
    pub const fn with_sockets_per_process(mut self, n: u32) -> Self {
        self.sockets_per_process = n;
        self
    }

    /// This config with [`disk_config`](Self::disk_config) set.
    #[must_use]
    pub const fn with_disk_config(mut self, cfg: DiskConfig) -> Self {
        self.disk_config = cfg;
        self
    }

    /// This config with [`net_config`](Self::net_config) set.
    #[must_use]
    pub const fn with_net_config(mut self, cfg: NetConfig) -> Self {
        self.net_config = cfg;
        self
    }

    /// This config with [`base_port`](Self::base_port) set.
    #[must_use]
    pub const fn with_base_port(mut self, port: u16) -> Self {
        self.base_port = port;
        self
    }

    /// Validates sizes and returns the effective [`NetConfig`] with enough
    /// socket slots for all processes.
    ///
    /// # Panics
    ///
    /// If `machines == 0`, `max_processes < machines`,
    /// `sockets_per_process == 0`, or socket/port ranges overflow.
    pub(crate) fn validate(self) -> NetConfig {
        assert!(self.machines > 0, "machines must be positive");
        assert!(
            self.max_processes >= self.machines,
            "max_processes must be at least machines"
        );
        assert!(
            self.sockets_per_process > 0,
            "sockets_per_process must be positive"
        );
        let needed = self.max_processes.checked_mul(self.sockets_per_process);
        assert!(
            needed.is_some(),
            "max_processes * sockets_per_process overflow"
        );
        let needed = needed.unwrap_or(0);
        assert!(
            u32::from(self.base_port)
                .checked_add(self.max_processes)
                .is_some_and(|end| end <= u32::from(u16::MAX) + 1),
            "base_port + max_processes overflows u16"
        );
        let net = self
            .net_config
            .with_sockets_max(self.net_config.sockets_max().max(needed));
        net.validate();
        net
    }
}

impl Default for ClusterConfig {
    fn default() -> Self {
        Self::BASE
    }
}
