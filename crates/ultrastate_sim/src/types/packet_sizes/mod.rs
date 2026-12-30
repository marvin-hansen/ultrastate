// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from longshore's simulator (`longshore_sim`), Apache-2.0;
// see NOTICE.

//! Capacities and base timings for a packet link.

/// What a [`PacketLink`](crate::PacketLink) is built for: how many packets
/// it holds, how long one can be, and its base times.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct PacketSizes {
    slots: u32,
    queue: u32,
    packet_max: u32,
    latency_ns: u64,
    reorder_ns: u64,
}

impl PacketSizes {
    /// `slots` packets in the link at once, both directions together, each of
    /// up to `packet_max` bytes. Each end's transmit and receive queues hold
    /// `slots` packets, latency is 100 microseconds, and a reordered packet is
    /// held back 1 millisecond.
    #[must_use]
    pub const fn new(slots: u32, packet_max: u32) -> Self {
        Self {
            slots,
            queue: slots,
            packet_max,
            latency_ns: 100_000,
            reorder_ns: 1_000_000,
        }
    }

    /// Packets held in the link at once, both directions together.
    #[must_use]
    pub const fn slots(self) -> u32 {
        self.slots
    }

    /// Packets each end's transmit and receive queue holds.
    #[must_use]
    pub const fn queue(self) -> u32 {
        self.queue
    }

    /// Longest packet accepted, in bytes.
    #[must_use]
    pub const fn packet_max(self) -> u32 {
        self.packet_max
    }

    /// Time from the turn that sends a packet to its arrival.
    #[must_use]
    pub const fn latency_ns(self) -> u64 {
        self.latency_ns
    }

    /// How long a reordered packet is held back.
    #[must_use]
    pub const fn reorder_ns(self) -> u64 {
        self.reorder_ns
    }

    /// This value with [`queue`](Self::queue) set.
    #[must_use]
    pub const fn with_queue(mut self, packets: u32) -> Self {
        self.queue = packets;
        self
    }

    /// This value with [`latency_ns`](Self::latency_ns) set.
    #[must_use]
    pub const fn with_latency_ns(mut self, ns: u64) -> Self {
        self.latency_ns = ns;
        self
    }

    /// This value with [`reorder_ns`](Self::reorder_ns) set.
    #[must_use]
    pub const fn with_reorder_ns(mut self, ns: u64) -> Self {
        self.reorder_ns = ns;
        self
    }
}
