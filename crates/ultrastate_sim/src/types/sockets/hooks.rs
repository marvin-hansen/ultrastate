// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from longshore's simulator (`longshore_sim`), Apache-2.0;
// see NOTICE.

//! Minimal two-phase hooks for external zero-copy receive engines
//! (such as `longshore_sim`'s `ops_armed.rs` and `area.rs`).

use super::sock::{RecvState, SockState};
use super::Sockets;
use crate::{Chooser, Fault, Kind, NetError};

impl Sockets {
    /// Accepts a pending client on `listener` into the first free slot in
    /// `start..start + len`.
    ///
    /// Returns `Ok(None)` when no client is connecting. When no slot in the
    /// range is free, marks the connecting client `Open` with `peer_closed`
    /// and `reset` set and returns [`NetError::NoFileSlots`].
    ///
    /// # Errors
    ///
    /// [`NetError::BadSocket`] if `listener` is not listening;
    /// [`NetError::NoFileSlots`] if the accept range has no free slot.
    pub fn accept_into_range(
        &mut self,
        listener: u32,
        start: u32,
        len: u32,
    ) -> Result<Option<u32>, NetError> {
        let l = self.validate_sock(listener)?;
        if self.socks[l].state != SockState::Listening {
            return Err(NetError::BadSocket);
        }
        let addr = self.socks[l].addr;
        let Some(client) = self
            .socks
            .iter()
            .position(|c| c.state == SockState::Connecting && c.addr == addr)
        else {
            return Ok(None);
        };
        let end = start.saturating_add(len).min(self.socks.len() as u32);
        let slot = (start..end).find(|&k| self.socks[k as usize].state == SockState::Free);
        if let Some(slot_idx) = slot {
            self.pair_accepted(client as u32, slot_idx, addr);
            Ok(Some(slot_idx))
        } else {
            let cs = &mut self.socks[client];
            cs.state = SockState::Open;
            cs.peer = client as u32;
            cs.rx_head = 0;
            cs.rx_len = 0;
            cs.peer_closed = true;
            cs.reset = true;
            Err(NetError::NoFileSlots)
        }
    }

    /// Inspects the immediate receive state of stream socket `sock` without
    /// drawing from the chooser or consuming bytes.
    #[must_use]
    pub fn recv_state(&self, sock: u32) -> RecvState {
        let Some(s) = self.socks.get(sock as usize) else {
            return RecvState::NotOpen;
        };
        if s.reset {
            return RecvState::Reset;
        }
        if s.state != SockState::Open {
            return RecvState::NotOpen;
        }
        if s.rd_shut {
            return RecvState::ReadShut;
        }
        if s.rx_len == 0 {
            if s.peer_closed || s.peer_wr_shut {
                RecvState::Eof
            } else {
                RecvState::Empty
            }
        } else {
            let peer = s.peer as usize;
            if self.socks[peer].state == SockState::Open
                && self.socks[peer].peer as usize == sock as usize
                && self.stream_silently_cut(peer, sock as usize)
            {
                RecvState::Empty
            } else {
                RecvState::Data(s.rx_len)
            }
        }
    }

    /// Draws `Fault::RESET` at the configured rate and resets `sock` and its
    /// peer if it fires.
    pub fn maybe_reset(&mut self, sock: u32, chooser: &mut Chooser) -> bool {
        if chooser.chance(Fault::RESET, self.faults.reset()) {
            self.reset_pair(sock);
            self.counters.reset.one();
            true
        } else {
            false
        }
    }

    /// Returns `(begins_here, firm, bytes_before_next_packet)` for stream
    /// socket `sock`.
    pub fn packet_marks_ahead(&mut self, sock: u32) -> (bool, bool, usize) {
        let waiting = self.socks[sock as usize].rx_len;
        self.marks.ahead(sock, waiting)
    }

    /// Drains up to `into.len()` queued bytes from stream socket `sock`
    /// (optionally drawing `Fault::PARTIAL_RECV` using Longshore's draw
    /// shape).
    pub fn take_rx(
        &mut self,
        sock: u32,
        into: &mut [u8],
        chooser: &mut Chooser,
        apply_partial: bool,
    ) -> usize {
        let s = sock as usize;
        let mut n = into.len().min(self.socks[s].rx_len);
        if n == 0 {
            return 0;
        }
        if apply_partial && chooser.chance(Fault::PARTIAL_RECV, self.faults.partial_recv()) {
            n = 1 + chooser.below(Kind::Size, n as u64) as usize;
            self.counters.partial_recv.one();
        }
        self.copy_out_rx(s, &mut into[..n]);
        n
    }
}
