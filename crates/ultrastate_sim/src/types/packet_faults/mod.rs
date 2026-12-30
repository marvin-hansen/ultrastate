// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from longshore's simulator (`longshore_sim`), Apache-2.0;
// see NOTICE.

//! Fault rates for a packet link.

/// How often a packet meets each fault on a [`PacketLink`](crate::PacketLink),
/// in parts per million, and how long a delay can be.
///
/// A rate of 0 draws nothing from the chooser.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct PacketFaults {
    loss: u32,
    duplicate: u32,
    reorder: u32,
    delay: u32,
    delay_max_ns: u64,
}

impl PacketFaults {
    /// No faults: every packet arrives once, in the order sent.
    pub const NONE: Self = Self {
        loss: 0,
        duplicate: 0,
        reorder: 0,
        delay: 0,
        delay_max_ns: 0,
    };

    /// Rate at which a packet is lost, in parts per million.
    #[must_use]
    pub const fn loss(self) -> u32 {
        self.loss
    }

    /// Rate at which a packet arrives twice, in parts per million.
    #[must_use]
    pub const fn duplicate(self) -> u32 {
        self.duplicate
    }

    /// Rate at which a packet is held back for
    /// [`PacketSizes::reorder_ns`](crate::PacketSizes::reorder_ns), in parts
    /// per million.
    #[must_use]
    pub const fn reorder(self) -> u32 {
        self.reorder
    }

    /// Rate at which a packet is delayed, in parts per million.
    #[must_use]
    pub const fn delay(self) -> u32 {
        self.delay
    }

    /// Maximum drawn delay in nanoseconds.
    #[must_use]
    pub const fn delay_max_ns(self) -> u64 {
        self.delay_max_ns
    }

    /// This value with [`loss`](Self::loss) set.
    #[must_use]
    pub const fn with_loss(mut self, per_million: u32) -> Self {
        self.loss = per_million;
        self
    }

    /// This value with [`duplicate`](Self::duplicate) set.
    #[must_use]
    pub const fn with_duplicate(mut self, per_million: u32) -> Self {
        self.duplicate = per_million;
        self
    }

    /// This value with [`reorder`](Self::reorder) set. Packets put in flight
    /// within [`PacketSizes::reorder_ns`](crate::PacketSizes::reorder_ns)
    /// arrive before it; one sent alone is merely late.
    #[must_use]
    pub const fn with_reorder(mut self, per_million: u32) -> Self {
        self.reorder = per_million;
        self
    }

    /// This value with [`delay`](Self::delay) and
    /// [`delay_max_ns`](Self::delay_max_ns) set.
    #[must_use]
    pub const fn with_delay(mut self, per_million: u32, max_ns: u64) -> Self {
        self.delay = per_million;
        self.delay_max_ns = max_ns;
        self
    }
}
