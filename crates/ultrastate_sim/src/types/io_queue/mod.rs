// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Opt-in split start-and-poll I/O queue layered above [`Disk`] and
//! [`Sockets`].

mod crash;
mod digest;
mod exec;
mod io_op;
mod slot;
mod validate;

pub use io_op::{IoOp, IoResult, OpId};

use crate::{Chooser, Disk, Fault, Kind, QueueConfig, QueueError, Sockets};
use slot::Slot;

/// Pre-allocated split-completion queue for plain-call [`Disk`] and
/// [`Sockets`] operations.
///
/// [`submit`](Self::submit) validates limits, copies borrowed payloads and
/// paths into an internal compacted arena, and returns an [`OpId`] without
/// performing I/O. [`poll`](Self::poll) selects and executes one pending
/// operation via [`Chooser`].
#[derive(Clone)]
pub struct IoQueue {
    config: QueueConfig,
    delay_rate: u32,
    reorder_rate: u32,
    slots: Box<[Slot]>,
    active_count: usize,
    next_op_id: u64,
    arena: Box<[u8]>,
    arena_used: usize,
    gather_lens: Box<[usize]>,
    order_buf: Box<[usize]>,
    phase_buf: Box<[usize]>,
}

impl IoQueue {
    /// Allocates an empty queue with the capacities of `config`.
    ///
    /// # Panics
    ///
    /// If any capacity in `config` is zero or `max_slots * max_gather_pieces`
    /// overflows `usize`.
    #[must_use]
    pub fn new(config: QueueConfig) -> Self {
        config.validate();
        let max_slots = config.max_slots() as usize;
        let max_pieces = config.max_gather_pieces() as usize;
        Self {
            config,
            delay_rate: 0,
            reorder_rate: 0,
            slots: vec![Slot::EMPTY; max_slots].into_boxed_slice(),
            active_count: 0,
            next_op_id: 1,
            arena: vec![0u8; config.payload_arena_bytes()].into_boxed_slice(),
            arena_used: 0,
            gather_lens: vec![0usize; max_slots * max_pieces].into_boxed_slice(),
            order_buf: vec![0usize; max_slots].into_boxed_slice(),
            phase_buf: vec![0usize; max_slots].into_boxed_slice(),
        }
    }

    /// Sizing this queue was built with.
    #[must_use]
    pub const fn config(&self) -> QueueConfig {
        self.config
    }

    /// Rate (in parts per million) at which [`poll`](Self::poll) holds back a
    /// completion under [`Fault::DELAY`].
    #[must_use]
    pub const fn delay_rate(&self) -> u32 {
        self.delay_rate
    }

    /// Sets the [`Fault::DELAY`] rate in parts per million. Zero draws nothing
    /// from [`Chooser`].
    pub const fn set_delay_rate(&mut self, per_million: u32) {
        self.delay_rate = per_million;
    }

    /// Rate (in parts per million) at which [`poll`](Self::poll) draws a
    /// non-first ready operation under [`Fault::REORDER`].
    #[must_use]
    pub const fn reorder_rate(&self) -> u32 {
        self.reorder_rate
    }

    /// Sets the [`Fault::REORDER`] rate in parts per million.
    ///
    /// When `per_million == 0`, [`poll`](Self::poll) never records
    /// [`Fault::REORDER`] and selects among multiple ready operations directly
    /// with [`Kind::Pick`] over `0..n`. When `per_million > 0`, a non-first
    /// selection (`1..n`) is gated behind [`Fault::REORDER`].
    pub const fn set_reorder_rate(&mut self, per_million: u32) {
        self.reorder_rate = per_million;
    }

    /// Number of operations currently pending.
    #[must_use]
    pub const fn pending(&self) -> usize {
        self.active_count
    }

    /// Whether no operations are pending.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.active_count == 0
    }

    /// Bytes currently occupied in the compacted payload and path arena.
    #[must_use]
    pub const fn arena_used(&self) -> usize {
        self.arena_used
    }

    /// Validates `op`, copies borrowed bytes into the pre-allocated arena, and
    /// queues it without executing I/O.
    ///
    /// # Errors
    ///
    /// [`QueueError::Full`] if no slot is free or the arena lacks space;
    /// [`QueueError::TooLong`] if a path, payload, read/recv length, or gather
    /// piece count exceeds [`QueueConfig`] limits. Neither error mutates the
    /// queue.
    pub fn submit(&mut self, op: IoOp<'_>) -> Result<OpId, QueueError> {
        let (kind, need_bytes) = self.validate_op(op)?;
        if self.active_count >= self.slots.len()
            || need_bytes > self.arena.len().saturating_sub(self.arena_used)
        {
            return Err(QueueError::Full);
        }
        let slot_idx = self
            .slots
            .iter()
            .position(|s| !s.active)
            .ok_or(QueueError::Full)?;
        let op_id = self.next_op_id;
        self.next_op_id = self.next_op_id.wrapping_add(1).max(1);
        let arena_off = self.arena_used;
        self.copy_op_data(slot_idx, arena_off, op);
        self.arena_used += need_bytes;
        self.slots[slot_idx] = Slot {
            active: true,
            op_id,
            kind,
            arena_off,
            arena_len: need_bytes,
        };
        self.active_count += 1;
        Ok(OpId::new(op_id))
    }

    /// Cancels a pending operation and reclaims its slot and arena bytes.
    ///
    /// # Errors
    ///
    /// [`QueueError::BadOpId`] if `id` is not pending.
    pub fn cancel(&mut self, id: OpId) -> Result<(), QueueError> {
        let raw = id.raw();
        let idx = self
            .slots
            .iter()
            .position(|s| s.active && s.op_id == raw)
            .ok_or(QueueError::BadOpId)?;
        self.remove_slot(idx);
        Ok(())
    }

    /// Picks and executes one pending operation via `chooser`.
    ///
    /// Returns `None` with zero chooser draws when the queue is empty, or when
    /// [`Fault::DELAY`] fires. When multiple operations are ready and
    /// `reorder_rate == 0`, selection draws [`Kind::Pick`] over `0..n` in
    /// canonical order without recording [`Fault::REORDER`]. When
    /// `reorder_rate > 0`, firing [`Fault::REORDER`] selects a non-first
    /// operation via `1 + Kind::Pick(n - 1)`; otherwise index `0` runs.
    ///
    /// A `Read`, `Recv`, or `UdpRecv` whose `len` exceeds `rx_buf.len()`
    /// consumes its slot and returns `Err(QueueError::TooLong)`.
    pub fn poll(
        &mut self,
        disk: &mut Disk,
        sockets: &mut Sockets,
        rx_buf: &mut [u8],
        chooser: &mut Chooser,
    ) -> Option<(OpId, Result<IoResult, QueueError>)> {
        if self.active_count == 0 {
            return None;
        }
        if self.delay_rate > 0 && chooser.chance(Fault::DELAY, self.delay_rate) {
            return None;
        }
        let n = self.fill_canonical_order();
        let pick = if n == 1 {
            0
        } else if self.reorder_rate > 0 {
            if chooser.chance(Fault::REORDER, self.reorder_rate) {
                1 + chooser.below(Kind::Pick, (n - 1) as u64) as usize
            } else {
                0
            }
        } else {
            chooser.below(Kind::Pick, n as u64) as usize
        };
        let slot_idx = self.order_buf[pick];
        let slot = self.slots[slot_idx];
        let res = self.execute_slot(slot_idx, slot, disk, sockets, rx_buf, chooser);
        self.remove_slot(slot_idx);
        Some((OpId::new(slot.op_id), res))
    }

    pub(super) fn remove_slot(&mut self, idx: usize) {
        let slot = self.slots[idx];
        let start = slot.arena_off;
        let len = slot.arena_len;
        let end = start + len;
        if len > 0 {
            self.arena.copy_within(end..self.arena_used, start);
            self.arena_used -= len;
            for other in &mut self.slots {
                if other.active && other.arena_off >= end {
                    other.arena_off -= len;
                }
            }
        }
        self.slots[idx] = Slot::EMPTY;
        self.active_count -= 1;
    }

    pub(super) fn clear_all(&mut self) {
        self.slots.fill(Slot::EMPTY);
        self.active_count = 0;
        self.arena_used = 0;
    }
}
