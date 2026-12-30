// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from longshore's simulator (`longshore_common::sim`), Apache-2.0;
// see NOTICE.

//! A fault a world may inject, by name.

/// A fault a world may inject, such as a message lost or a write torn,
/// named so that a decision says what it decided. Two faults of the same
/// name are the same fault. Every fault that fires spends the fault budget
/// of a [`Script`](crate::Script), unless the script makes it free.
///
/// The disk's faults are the constants below; a world names its own with
/// [`Fault::new`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Fault {
    name: &'static str,
}

impl Fault {
    /// A write stops at a sector boundary and reports how much it wrote.
    pub const SHORT_WRITE: Self = Self::new("ShortWrite");
    /// A write leaves a prefix of whole sectors and reports an error.
    pub const TORN_REPORTED: Self = Self::new("TornReported");
    /// A write leaves a prefix of whole sectors and reports success.
    pub const TORN_SILENT: Self = Self::new("TornSilent");
    /// A write leaves nothing and reports an error.
    pub const LOST_REPORTED: Self = Self::new("LostReported");
    /// A write leaves nothing and reports success.
    pub const LOST_SILENT: Self = Self::new("LostSilent");
    /// A write lands at another offset of its file and reports success.
    pub const MISDIRECTED: Self = Self::new("Misdirected");
    /// A read fails at a sector, which stays bad until it is written again.
    pub const READ_ERROR: Self = Self::new("ReadError");
    /// A bit of the bytes read is flipped on the way.
    pub const BIT_FLIP: Self = Self::new("BitFlip");
    /// A sync fails, and what it covered never becomes durable.
    pub const SYNC_FAIL: Self = Self::new("SyncFail");
    /// A reservation of space is refused.
    pub const RESERVE_REFUSED: Self = Self::new("ReserveRefused");
    /// A hole punch is refused.
    pub const PUNCH_REFUSED: Self = Self::new("PunchRefused");
    /// A write stops at a byte offset strictly inside the transfer.
    pub const BYTE_SHORT_WRITE: Self = Self::new("ByteShortWrite");
    /// A read stops at a byte offset strictly inside the available data.
    pub const SHORT_READ: Self = Self::new("ShortRead");
    /// A connect is refused.
    pub const CONNECT_REFUSED: Self = Self::new("ConnectRefused");
    /// A connection is reset.
    pub const RESET: Self = Self::new("Reset");
    /// A send moves fewer bytes than asked.
    pub const SHORT_SEND: Self = Self::new("ShortSend");
    /// A receive returns fewer bytes than are waiting.
    pub const PARTIAL_RECV: Self = Self::new("PartialRecv");
    /// An operation or packet is held back.
    pub const DELAY: Self = Self::new("Delay");
    /// A datagram is dropped.
    pub const UDP_DROP: Self = Self::new("UdpDrop");
    /// A completion or packet arrives after later ones.
    pub const REORDER: Self = Self::new("Reorder");
    /// A packet on a link is lost.
    pub const LOSS: Self = Self::new("Loss");
    /// A packet on a link arrives twice.
    pub const DUPLICATE: Self = Self::new("Duplicate");
    /// The machine loses power: what was not synced may be gone.
    pub const POWER_LOSS: Self = Self::new("PowerLoss");
    /// A fault is placed on an operation by number.
    pub const PLACED: Self = Self::new("Placed");

    /// The fault called `name`.
    #[must_use]
    pub const fn new(name: &'static str) -> Self {
        Self { name }
    }

    /// Its name.
    #[must_use]
    pub const fn name(self) -> &'static str {
        self.name
    }
}
