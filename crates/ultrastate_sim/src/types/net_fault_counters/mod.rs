// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Diagnostic counters for faults injected by [`Sockets`](crate::Sockets).

use super::count::Count;

/// How many faults of each kind [`Sockets`](crate::Sockets) injected, by rate
/// or by placement. Under `--cfg ultrastate_explore` every count reads 0.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NetFaultCounters {
    pub(crate) connect_refused: Count,
    pub(crate) reset: Count,
    pub(crate) short_send: Count,
    pub(crate) partial_recv: Count,
    pub(crate) bit_flip: Count,
    pub(crate) udp_drop: Count,
    pub(crate) placed_fail: Count,
}

impl NetFaultCounters {
    /// Connects refused.
    #[must_use]
    pub const fn connect_refused(self) -> u64 {
        self.connect_refused.get()
    }

    /// Connections reset.
    #[must_use]
    pub const fn reset(self) -> u64 {
        self.reset.get()
    }

    /// Stream sends shortened.
    #[must_use]
    pub const fn short_send(self) -> u64 {
        self.short_send.get()
    }

    /// Stream receives shortened.
    #[must_use]
    pub const fn partial_recv(self) -> u64 {
        self.partial_recv.get()
    }

    /// Transfers with a bit flipped (or datagrams discarded due to bit flip).
    #[must_use]
    pub const fn bit_flip(self) -> u64 {
        self.bit_flip.get()
    }

    /// UDP datagrams dropped.
    #[must_use]
    pub const fn udp_drop(self) -> u64 {
        self.udp_drop.get()
    }

    /// Operations failed by [`PlacedNetFault::Fail`](crate::PlacedNetFault::Fail)
    /// or a placed fault mismatched to the operation.
    #[must_use]
    pub const fn placed_fail(self) -> u64 {
        self.placed_fail.get()
    }
}
