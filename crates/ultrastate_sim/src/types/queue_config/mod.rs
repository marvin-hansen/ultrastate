// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Fixed capacities for [`IoQueue`](crate::IoQueue).

/// Pre-allocated sizing for an [`IoQueue`](crate::IoQueue).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct QueueConfig {
    max_slots: u32,
    payload_arena_bytes: usize,
    max_op_bytes: usize,
    max_path_bytes: usize,
    max_gather_pieces: u32,
}

impl QueueConfig {
    /// Default configuration: 16 slots, 64 KiB payload arena, 4096-byte max
    /// operation payload, 256-byte max path, and 4 gather pieces per write.
    pub const BASE: Self = Self {
        max_slots: 16,
        payload_arena_bytes: 64 * 1024,
        max_op_bytes: 4096,
        max_path_bytes: 256,
        max_gather_pieces: 4,
    };

    /// Maximum number of simultaneously pending operations.
    #[must_use]
    pub const fn max_slots(self) -> u32 {
        self.max_slots
    }

    /// Total bytes reserved in the compacted payload and path arena.
    #[must_use]
    pub const fn payload_arena_bytes(self) -> usize {
        self.payload_arena_bytes
    }

    /// Maximum byte length allowed for any single write, read, send, or recv.
    #[must_use]
    pub const fn max_op_bytes(self) -> usize {
        self.max_op_bytes
    }

    /// Maximum byte length allowed for any single path argument.
    #[must_use]
    pub const fn max_path_bytes(self) -> usize {
        self.max_path_bytes
    }

    /// Maximum number of pieces allowed in a single
    /// [`IoOp::WriteGather`](crate::IoOp::WriteGather).
    #[must_use]
    pub const fn max_gather_pieces(self) -> u32 {
        self.max_gather_pieces
    }

    /// This config with [`max_slots`](Self::max_slots) set.
    #[must_use]
    pub const fn with_max_slots(mut self, n: u32) -> Self {
        self.max_slots = n;
        self
    }

    /// This config with [`payload_arena_bytes`](Self::payload_arena_bytes) set.
    #[must_use]
    pub const fn with_payload_arena_bytes(mut self, bytes: usize) -> Self {
        self.payload_arena_bytes = bytes;
        self
    }

    /// This config with [`max_op_bytes`](Self::max_op_bytes) set.
    #[must_use]
    pub const fn with_max_op_bytes(mut self, bytes: usize) -> Self {
        self.max_op_bytes = bytes;
        self
    }

    /// This config with [`max_path_bytes`](Self::max_path_bytes) set.
    #[must_use]
    pub const fn with_max_path_bytes(mut self, bytes: usize) -> Self {
        self.max_path_bytes = bytes;
        self
    }

    /// This config with [`max_gather_pieces`](Self::max_gather_pieces) set.
    #[must_use]
    pub const fn with_max_gather_pieces(mut self, n: u32) -> Self {
        self.max_gather_pieces = n;
        self
    }

    /// Checks that all capacities are positive and table sizing cannot overflow.
    ///
    /// # Panics
    ///
    /// If any capacity is zero or `max_slots * max_gather_pieces` overflows.
    pub(crate) fn validate(self) {
        assert!(self.max_slots > 0, "max_slots must be positive");
        assert!(
            self.payload_arena_bytes > 0,
            "payload_arena_bytes must be positive"
        );
        assert!(self.max_op_bytes > 0, "max_op_bytes must be positive");
        assert!(self.max_path_bytes > 0, "max_path_bytes must be positive");
        assert!(
            self.max_gather_pieces > 0,
            "max_gather_pieces must be positive"
        );
        assert!(
            (self.max_slots as usize)
                .checked_mul(self.max_gather_pieces as usize)
                .and_then(|n| n.checked_mul(core::mem::size_of::<usize>()))
                .is_some_and(|bytes| bytes <= isize::MAX as usize),
            "max_slots * max_gather_pieces overflow"
        );
    }
}

impl Default for QueueConfig {
    fn default() -> Self {
        Self::BASE
    }
}
