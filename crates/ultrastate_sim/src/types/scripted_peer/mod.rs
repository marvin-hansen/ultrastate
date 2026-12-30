// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Protocol-agnostic, zero-allocation scripted adversarial peer.

mod digest;
mod link_step;
mod peer_action;
mod sockets_step;

pub use peer_action::{PeerAction, PeerStep};

/// Passive scripted peer backed exclusively by pre-allocated slices.
///
/// Steps deterministically against a [`Sockets`](crate::Sockets) slot or a
/// [`PacketLink`](crate::PacketLink) end using caller-supplied raw bytes, with
/// no awareness of application headers or cluster tags.
#[derive(Clone)]
pub struct ScriptedPeer {
    actions: Box<[PeerAction]>,
    action_len: usize,
    payload: Box<[u8]>,
    payload_len: usize,
    rx_buf: Box<[u8]>,
    last_len: usize,
    has_rx: bool,
    tx_buf: Box<[u8]>,
    tx_ready: bool,
    tx_off: usize,
    tx_len: usize,
    cursor: usize,
    flood_remaining: u32,
    closed: bool,
}

impl ScriptedPeer {
    /// Builds a peer initialized with `actions`, raw `payload` bytes, and
    /// `scratch_bytes`-sized receive/transmit scratch buffers.
    ///
    /// # Panics
    ///
    /// If `scratch_bytes == 0`.
    #[must_use]
    pub fn new(actions: &[PeerAction], payload: &[u8], scratch_bytes: usize) -> Self {
        assert!(scratch_bytes > 0, "scratch_bytes must be positive");
        Self {
            actions: actions.to_vec().into_boxed_slice(),
            action_len: actions.len(),
            payload: payload.to_vec().into_boxed_slice(),
            payload_len: payload.len(),
            rx_buf: vec![0u8; scratch_bytes].into_boxed_slice(),
            last_len: 0,
            has_rx: false,
            tx_buf: vec![0u8; scratch_bytes].into_boxed_slice(),
            tx_ready: false,
            tx_off: 0,
            tx_len: 0,
            cursor: 0,
            flood_remaining: 0,
            closed: false,
        }
    }

    /// Builds an empty peer with fixed pre-allocated capacities.
    ///
    /// # Panics
    ///
    /// If `scratch_bytes == 0`.
    #[must_use]
    pub fn with_capacity(
        max_actions: usize,
        max_payload_bytes: usize,
        scratch_bytes: usize,
    ) -> Self {
        assert!(scratch_bytes > 0, "scratch_bytes must be positive");
        Self {
            actions: vec![PeerAction::Stall; max_actions].into_boxed_slice(),
            action_len: 0,
            payload: vec![0u8; max_payload_bytes].into_boxed_slice(),
            payload_len: 0,
            rx_buf: vec![0u8; scratch_bytes].into_boxed_slice(),
            last_len: 0,
            has_rx: false,
            tx_buf: vec![0u8; scratch_bytes].into_boxed_slice(),
            tx_ready: false,
            tx_off: 0,
            tx_len: 0,
            cursor: 0,
            flood_remaining: 0,
            closed: false,
        }
    }

    /// Appends `action` if capacity remains; returns `false` when full.
    pub fn push_action(&mut self, action: PeerAction) -> bool {
        if self.action_len >= self.actions.len() {
            return false;
        }
        self.actions[self.action_len] = action;
        self.action_len += 1;
        true
    }

    /// Copies `bytes` into the pre-allocated payload buffer if it fits; returns
    /// `false` without modifying existing bytes when `bytes` is too long.
    pub fn set_payload(&mut self, bytes: &[u8]) -> bool {
        if bytes.len() > self.payload.len() {
            return false;
        }
        self.payload[..bytes.len()].copy_from_slice(bytes);
        self.payload_len = bytes.len();
        true
    }

    /// Index of the next action to execute.
    #[must_use]
    pub const fn cursor(&self) -> usize {
        self.cursor
    }

    /// Number of scripted actions remaining.
    #[must_use]
    pub const fn remaining_actions(&self) -> usize {
        self.action_len.saturating_sub(self.cursor)
    }

    /// Whether all actions have completed or the peer has closed.
    #[must_use]
    pub const fn is_done(&self) -> bool {
        self.closed || self.cursor >= self.action_len
    }

    /// Whether the peer has closed its transport.
    #[must_use]
    pub const fn is_closed(&self) -> bool {
        self.closed
    }

    /// Last received raw bytes kept for inspection or replay.
    #[must_use]
    pub fn last_received(&self) -> &[u8] {
        &self.rx_buf[..self.last_len]
    }

    /// Copies up to `rx_buf.len()` bytes into the last-received buffer and
    /// returns how many were stored.
    pub fn record_rx(&mut self, bytes: &[u8]) -> usize {
        let n = bytes.len().min(self.rx_buf.len());
        self.rx_buf[..n].copy_from_slice(&bytes[..n]);
        self.last_len = n;
        self.has_rx = true;
        n
    }

    /// Rewinds cursor, flood counter, pending transmit buffer, closed flag,
    /// and last-received buffer without allocating. Keeps loaded actions and
    /// payload bytes.
    pub const fn reset(&mut self) {
        self.cursor = 0;
        self.flood_remaining = 0;
        self.last_len = 0;
        self.has_rx = false;
        self.tx_ready = false;
        self.tx_off = 0;
        self.tx_len = 0;
        self.closed = false;
    }

    pub(super) fn current_action(&self) -> Option<PeerAction> {
        (!self.closed && self.cursor < self.action_len).then(|| self.actions[self.cursor])
    }

    pub(super) fn payload_range(&self, offset: u32, len: u32) -> Option<(usize, usize)> {
        let start = offset as usize;
        let end = start.checked_add(len as usize)?;
        (end <= self.payload_len).then_some((start, end))
    }

    pub(super) fn stage_last_for_tx(&mut self, flip: Option<(u32, u8)>) {
        let n = self.last_len;
        self.tx_buf[..n].copy_from_slice(&self.rx_buf[..n]);
        if let Some((offset, bit)) = flip {
            if (offset as usize) < n {
                self.tx_buf[offset as usize] ^= 1u8 << bit;
            }
        }
        self.tx_off = 0;
        self.tx_len = n;
        self.tx_ready = true;
    }

    pub(super) fn clear_tx(&mut self) {
        self.tx_ready = false;
        self.tx_off = 0;
        self.tx_len = 0;
    }
}
