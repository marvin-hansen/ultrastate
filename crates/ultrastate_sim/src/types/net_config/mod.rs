// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Pre-allocated capacities for [`Sockets`](crate::Sockets).

/// Fixed capacities allocated once when [`Sockets`](crate::Sockets) is built.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct NetConfig {
    sockets_max: u32,
    rx_buf_bytes: usize,
    max_routes: u32,
    max_cuts: u32,
    placed_faults: u32,
    packet_marks: u32,
}

impl NetConfig {
    /// Default configuration: 16 sockets, 64 KiB receive buffer per socket,
    /// 32 routes, 32 cuts, 16 placed faults, and 32 packet-boundary marks per
    /// socket.
    pub const BASE: Self = Self {
        sockets_max: 16,
        rx_buf_bytes: 64 * 1024,
        max_routes: 32,
        max_cuts: 32,
        placed_faults: 16,
        packet_marks: 32,
    };

    /// Maximum number of socket slots.
    #[must_use]
    pub const fn sockets_max(self) -> u32 {
        self.sockets_max
    }

    /// Receive buffer size per socket, in bytes.
    #[must_use]
    pub const fn rx_buf_bytes(self) -> usize {
        self.rx_buf_bytes
    }

    /// Maximum number of active listener routes.
    #[must_use]
    pub const fn max_routes(self) -> u32 {
        self.max_routes
    }

    /// Maximum number of active partition cuts.
    #[must_use]
    pub const fn max_cuts(self) -> u32 {
        self.max_cuts
    }

    /// Maximum number of waiting placed network faults.
    #[must_use]
    pub const fn placed_faults(self) -> u32 {
        self.placed_faults
    }

    /// Maximum number of queued stream packet-boundary marks per socket.
    #[must_use]
    pub const fn packet_marks(self) -> u32 {
        self.packet_marks
    }

    /// This value with [`sockets_max`](Self::sockets_max) set.
    #[must_use]
    pub const fn with_sockets_max(mut self, n: u32) -> Self {
        self.sockets_max = n;
        self
    }

    /// This value with [`rx_buf_bytes`](Self::rx_buf_bytes) set.
    #[must_use]
    pub const fn with_rx_buf_bytes(mut self, bytes: usize) -> Self {
        self.rx_buf_bytes = bytes;
        self
    }

    /// This value with [`max_routes`](Self::max_routes) set.
    #[must_use]
    pub const fn with_max_routes(mut self, n: u32) -> Self {
        self.max_routes = n;
        self
    }

    /// This value with [`max_cuts`](Self::max_cuts) set.
    #[must_use]
    pub const fn with_max_cuts(mut self, n: u32) -> Self {
        self.max_cuts = n;
        self
    }

    /// This value with [`placed_faults`](Self::placed_faults) set.
    #[must_use]
    pub const fn with_placed_faults(mut self, n: u32) -> Self {
        self.placed_faults = n;
        self
    }

    /// This value with [`packet_marks`](Self::packet_marks) set.
    #[must_use]
    pub const fn with_packet_marks(mut self, n: u32) -> Self {
        self.packet_marks = n;
        self
    }

    /// Checks that the configuration can be built without overflow or empty
    /// receive rings.
    ///
    /// # Panics
    ///
    /// If `rx_buf_bytes` is zero or `sockets_max * rx_buf_bytes` overflows
    /// `usize`.
    pub(crate) fn validate(self) {
        assert!(self.rx_buf_bytes > 0, "rx_buf_bytes must be positive");
        assert!(
            (self.sockets_max as usize)
                .checked_mul(self.rx_buf_bytes)
                .is_some(),
            "sockets_max * rx_buf_bytes overflow"
        );
    }
}

impl Default for NetConfig {
    fn default() -> Self {
        Self::BASE
    }
}
