// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Internal slot representation and gather adapter for [`IoQueue`].

use crate::{Gather, OpenFlags};

/// Stored variant of a pending [`IoQueue`](crate::IoQueue) entry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum SlotKind {
    Open {
        handle: u32,
        flags: OpenFlags,
    },
    Close {
        handle: u32,
    },
    Read {
        handle: u32,
        at: u64,
        len: usize,
    },
    Write {
        handle: u32,
        at: u64,
    },
    WriteGather {
        handle: u32,
        at: u64,
        pieces: u32,
    },
    Sync {
        handle: u32,
    },
    Datasync {
        handle: u32,
    },
    Reserve {
        handle: u32,
        at: u64,
        len: u64,
        keep_size: bool,
    },
    Punch {
        handle: u32,
        at: u64,
        len: u64,
    },
    Rename {
        from_len: usize,
    },
    Remove,
    MakeDir,
    Truncate {
        handle: u32,
    },
    Send {
        sock: u32,
    },
    Recv {
        sock: u32,
        len: usize,
    },
    UdpSend {
        sock: u32,
    },
    UdpRecv {
        sock: u32,
        len: usize,
    },
    CloseSock {
        sock: u32,
    },
}

/// One pending entry in [`IoQueue`](crate::IoQueue)'s pre-allocated table.
#[derive(Clone, Copy, Debug)]
pub(super) struct Slot {
    pub(super) active: bool,
    pub(super) op_id: u64,
    pub(super) kind: SlotKind,
    pub(super) arena_off: usize,
    pub(super) arena_len: usize,
}

impl Slot {
    pub(super) const EMPTY: Self = Self {
        active: false,
        op_id: 0,
        kind: SlotKind::Close { handle: 0 },
        arena_off: 0,
        arena_len: 0,
    };

    pub(super) const fn is_network_send(&self) -> bool {
        matches!(self.kind, SlotKind::Send { .. } | SlotKind::UdpSend { .. })
    }

    pub(super) const fn is_disk_mutation(&self) -> bool {
        matches!(
            self.kind,
            SlotKind::Write { .. }
                | SlotKind::WriteGather { .. }
                | SlotKind::Rename { .. }
                | SlotKind::Remove
                | SlotKind::MakeDir
                | SlotKind::Truncate { .. }
                | SlotKind::Punch { .. }
                | SlotKind::Reserve { .. }
        )
    }

    pub(super) const fn is_disk_sync(&self) -> bool {
        matches!(self.kind, SlotKind::Sync { .. } | SlotKind::Datasync { .. })
    }
}

/// Zero-allocation [`Gather`] view over a contiguous arena slice and piece
/// lengths.
pub(super) struct ArenaGather<'a> {
    bytes: &'a [u8],
    lens: &'a [usize],
}

impl<'a> ArenaGather<'a> {
    pub(super) const fn new(bytes: &'a [u8], lens: &'a [usize]) -> Self {
        Self { bytes, lens }
    }
}

impl Gather for ArenaGather<'_> {
    fn pieces(&self) -> usize {
        self.lens.len()
    }

    fn piece(&self, i: usize) -> &[u8] {
        let start: usize = self.lens[..i].iter().sum();
        &self.bytes[start..start + self.lens[i]]
    }
}
