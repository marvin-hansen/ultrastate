// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from longshore's simulator (`longshore_sim`), Apache-2.0;
// see NOTICE.

//! Fault probabilities for [`Sockets`](crate::Sockets).

/// How often [`Sockets`](crate::Sockets) injects each fault, in parts per
/// million of eligible operations.
///
/// A rate of 0 draws nothing from the chooser.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct NetFaults {
    connect_refused: u32,
    reset: u32,
    short_send: u32,
    partial_recv: u32,
    bit_flip: u32,
    udp_drop: u32,
}

impl NetFaults {
    /// No faults, usable in `const` items.
    pub const NONE: Self = Self {
        connect_refused: 0,
        reset: 0,
        short_send: 0,
        partial_recv: 0,
        bit_flip: 0,
        udp_drop: 0,
    };

    /// Rate at which a connect is refused.
    #[must_use]
    pub const fn connect_refused(self) -> u32 {
        self.connect_refused
    }

    /// Rate at which a stream send or receive resets the connection.
    #[must_use]
    pub const fn reset(self) -> u32 {
        self.reset
    }

    /// Rate at which a stream send accepts fewer bytes than asked.
    #[must_use]
    pub const fn short_send(self) -> u32 {
        self.short_send
    }

    /// Rate at which a stream receive returns fewer bytes than available.
    #[must_use]
    pub const fn partial_recv(self) -> u32 {
        self.partial_recv
    }

    /// Rate at which a bit of a sent chunk is flipped (or a datagram dropped).
    #[must_use]
    pub const fn bit_flip(self) -> u32 {
        self.bit_flip
    }

    /// Rate at which a UDP datagram is dropped.
    #[must_use]
    pub const fn udp_drop(self) -> u32 {
        self.udp_drop
    }

    /// This value with [`connect_refused`](Self::connect_refused) set.
    #[must_use]
    pub const fn with_connect_refused(mut self, per_million: u32) -> Self {
        self.connect_refused = per_million;
        self
    }

    /// This value with [`reset`](Self::reset) set.
    #[must_use]
    pub const fn with_reset(mut self, per_million: u32) -> Self {
        self.reset = per_million;
        self
    }

    /// This value with [`short_send`](Self::short_send) set.
    #[must_use]
    pub const fn with_short_send(mut self, per_million: u32) -> Self {
        self.short_send = per_million;
        self
    }

    /// This value with [`partial_recv`](Self::partial_recv) set.
    #[must_use]
    pub const fn with_partial_recv(mut self, per_million: u32) -> Self {
        self.partial_recv = per_million;
        self
    }

    /// This value with [`bit_flip`](Self::bit_flip) set.
    #[must_use]
    pub const fn with_bit_flip(mut self, per_million: u32) -> Self {
        self.bit_flip = per_million;
        self
    }

    /// This value with [`udp_drop`](Self::udp_drop) set.
    #[must_use]
    pub const fn with_udp_drop(mut self, per_million: u32) -> Self {
        self.udp_drop = per_million;
        self
    }
}
