// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from longshore's simulator (`longshore_sim`), Apache-2.0;
// see NOTICE.

//! Stream packet-boundary marks for [`Sockets`](crate::Sockets).

use crate::Digester;
use std::hash::Hasher;

/// Diagnostic ring length when not compiled under `--cfg ultrastate_explore`.
#[cfg(not(ultrastate_explore))]
const LOG: usize = 256;
/// Bit marking that the packet before this mark ended a send buffer.
const FIRM: u64 = 1 << 63;

/// Tracks where stream sends begin relative to bytes read, plus optional
/// diagnostic lengths of the last packets sent.
#[derive(Clone)]
pub(super) struct PacketMarks {
    stride: usize,
    marks: Box<[u64]>,
    head: Box<[u8]>,
    len: Box<[u8]>,
    queued: Box<[u64]>,
    ends: Box<[bool]>,
    log: Log,
}

impl PacketMarks {
    pub(super) fn new(sockets: usize, marks_per_socket: usize) -> Self {
        Self {
            stride: marks_per_socket,
            marks: vec![0; sockets * marks_per_socket].into_boxed_slice(),
            head: vec![0; sockets].into_boxed_slice(),
            len: vec![0; sockets].into_boxed_slice(),
            queued: vec![0; sockets].into_boxed_slice(),
            ends: vec![false; sockets].into_boxed_slice(),
            log: Log::new(),
        }
    }

    pub(super) fn reset(&mut self) {
        self.head.fill(0);
        self.len.fill(0);
        self.queued.fill(0);
        self.ends.fill(false);
        self.log.reset();
    }

    pub(super) fn end_sends(&mut self, sock: u32, on: bool) {
        if let Some(slot) = self.ends.get_mut(sock as usize) {
            *slot = on;
        }
    }

    pub(super) fn forget(&mut self, sock: u32) {
        let s = sock as usize;
        if let Some(h) = self.head.get_mut(s) {
            *h = 0;
            self.len[s] = 0;
            self.ends[s] = false;
        }
    }

    pub(super) fn sent(&mut self, from: u32, to: u32, waiting: usize, n: usize) {
        let firm = if self.ends[from as usize] { FIRM } else { 0 };
        self.log.record(n as u32);
        let s = to as usize;
        let at = self.queued[s];
        self.queued[s] += n as u64;
        self.behind(s, at.saturating_sub(waiting as u64));
        if usize::from(self.len[s]) < self.stride {
            let slot = (usize::from(self.head[s]) + usize::from(self.len[s])) % self.stride;
            self.marks[s * self.stride + slot] = at | firm;
            self.len[s] += 1;
        }
    }

    fn mark(&self, s: usize, k: usize) -> u64 {
        let idx = (usize::from(self.head[s]) + k) % self.stride;
        self.marks[s * self.stride + idx] & !FIRM
    }

    fn behind(&mut self, s: usize, read: u64) {
        while self.len[s] > 0 && self.mark(s, 0) < read {
            self.head[s] = ((usize::from(self.head[s]) + 1) % self.stride) as u8;
            self.len[s] -= 1;
        }
    }

    /// Returns `(begins_here, firm, bytes_before_next_packet)`.
    pub(super) fn ahead(&mut self, sock: u32, rx_len: usize) -> (bool, bool, usize) {
        let s = sock as usize;
        let read = self.queued[s].saturating_sub(rx_len as u64);
        self.behind(s, read);
        if self.len[s] == 0 {
            return (false, false, rx_len);
        }
        let first = (self.mark(s, 0) - read) as usize;
        if first > 0 {
            return (false, false, first.min(rx_len));
        }
        let raw = self.marks[s * self.stride + usize::from(self.head[s])];
        let firm = raw & FIRM != 0;
        let next = if self.len[s] > 1 {
            ((self.mark(s, 1) - read) as usize).min(rx_len)
        } else {
            rx_len
        };
        (true, firm, next.max(1))
    }

    /// Digests relative mark offsets and `end_sends` flags, omitting monotonic
    /// byte totals and the diagnostic packet-length log.
    pub(super) fn digest(&self, waiting: impl Fn(usize) -> usize, d: &mut Digester) {
        for s in 0..self.head.len() {
            let read = self.queued[s].saturating_sub(waiting(s) as u64);
            for k in 0..usize::from(self.len[s]) {
                let idx = (usize::from(self.head[s]) + k) % self.stride;
                let raw = self.marks[s * self.stride + idx];
                let at = raw & !FIRM;
                if at >= read {
                    d.add(&(at - read, raw & FIRM != 0));
                }
            }
            d.write_u8(0xff);
            d.add(&self.ends[s]);
        }
    }

    pub(super) fn last(&self, into: &mut [u32]) -> (usize, u64) {
        self.log.last(into)
    }
}

#[derive(Clone)]
struct Log {
    #[cfg(not(ultrastate_explore))]
    lens: Box<[u32]>,
    #[cfg(not(ultrastate_explore))]
    sent: u64,
}

impl Log {
    fn new() -> Self {
        Self {
            #[cfg(not(ultrastate_explore))]
            lens: vec![0; LOG].into_boxed_slice(),
            #[cfg(not(ultrastate_explore))]
            sent: 0,
        }
    }

    fn reset(&mut self) {
        #[cfg(not(ultrastate_explore))]
        {
            self.sent = 0;
        }
    }

    fn record(&mut self, n: u32) {
        #[cfg(not(ultrastate_explore))]
        {
            self.lens[(self.sent % LOG as u64) as usize] = n;
            self.sent += 1;
        }
        #[cfg(ultrastate_explore)]
        let _ignored: u32 = n;
    }

    fn last(&self, into: &mut [u32]) -> (usize, u64) {
        #[cfg(not(ultrastate_explore))]
        {
            let have = (self.sent.min(LOG as u64) as usize).min(into.len());
            for (i, slot) in into[..have].iter_mut().enumerate() {
                let at = self.sent - have as u64 + i as u64;
                *slot = self.lens[(at % LOG as u64) as usize];
            }
            (have, self.sent)
        }
        #[cfg(ultrastate_explore)]
        {
            let _ignored: &mut [u32] = into;
            (0, 0)
        }
    }
}
