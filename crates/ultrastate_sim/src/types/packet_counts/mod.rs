// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from longshore's simulator (`longshore_sim`), Apache-2.0;
// see NOTICE.

//! Counters and slot placement for a packet link.

/// What a [`PacketLink`](crate::PacketLink) has done so far, and where its
/// slots are now.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PacketCounts {
    pub(crate) sent: u64,
    pub(crate) duplicated: u64,
    pub(crate) lost: u64,
    pub(crate) overrun: u64,
    pub(crate) received: u64,
    pub(crate) held_back: u64,
    pub(crate) delayed: u64,
    pub(crate) free: u32,
    pub(crate) queued: u32,
    pub(crate) in_flight: u32,
    pub(crate) delivered: u32,
}

impl PacketCounts {
    /// Packets [`PacketLink::send`](crate::PacketLink::send) took.
    #[must_use]
    pub const fn sent(self) -> u64 {
        self.sent
    }

    /// Duplicates made.
    #[must_use]
    pub const fn duplicated(self) -> u64 {
        self.duplicated
    }

    /// Packets lost on the way.
    #[must_use]
    pub const fn lost(self) -> u64 {
        self.lost
    }

    /// Packets dropped because their receiver's queue was full.
    #[must_use]
    pub const fn overrun(self) -> u64 {
        self.overrun
    }

    /// Packets [`PacketLink::recv`](crate::PacketLink::recv) handed out.
    #[must_use]
    pub const fn received(self) -> u64 {
        self.received
    }

    /// Packets held back by reordering.
    #[must_use]
    pub const fn held_back(self) -> u64 {
        self.held_back
    }

    /// Packets delayed by a drawn time.
    #[must_use]
    pub const fn delayed(self) -> u64 {
        self.delayed
    }

    /// Slots free, queued at a sender, in flight, and delivered but not yet
    /// received: together, every slot of the link.
    #[must_use]
    pub const fn places(self) -> [u32; 4] {
        [self.free, self.queued, self.in_flight, self.delivered]
    }
}
