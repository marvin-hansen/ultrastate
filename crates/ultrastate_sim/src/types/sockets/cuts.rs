// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from longshore's simulator (`longshore_sim`), Apache-2.0;
// see NOTICE.

//! Fixed-capacity, canonically sorted partition cuts.

use super::routes::addr_key;
use crate::NetError;
use std::net::{IpAddr, SocketAddr};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct CutEntry {
    pub(super) start: u32,
    pub(super) end: u32,
    pub(super) addr: SocketAddr,
    pub(super) peer_range: Option<(u32, u32)>,
    pub(super) silent: bool,
}

type CutKey = (u32, u32, (u8, [u8; 16], u16), Option<(u32, u32)>, bool);

impl CutEntry {
    pub(super) const EMPTY: Self = Self {
        start: 0,
        end: 0,
        addr: SocketAddr::new(IpAddr::V4(std::net::Ipv4Addr::UNSPECIFIED), 0),
        peer_range: None,
        silent: false,
    };

    fn key(self) -> CutKey {
        (
            self.start,
            self.end,
            addr_key(self.addr),
            self.peer_range,
            self.silent,
        )
    }
}

#[derive(Clone)]
pub(super) struct Cuts {
    entries: Box<[CutEntry]>,
    len: usize,
}

impl Cuts {
    pub(super) fn new(cap: usize) -> Self {
        Self {
            entries: vec![CutEntry::EMPTY; cap].into_boxed_slice(),
            len: 0,
        }
    }

    pub(super) fn insert(
        &mut self,
        start: u32,
        end: u32,
        addr: SocketAddr,
        silent: bool,
    ) -> Result<(), NetError> {
        self.insert_entry(CutEntry {
            start,
            end,
            addr,
            peer_range: None,
            silent,
        })
    }

    pub(super) fn insert_between(
        &mut self,
        start: u32,
        end: u32,
        addr: SocketAddr,
        peer_range: (u32, u32),
        silent: bool,
    ) -> Result<(), NetError> {
        self.insert_entry(CutEntry {
            start,
            end,
            addr,
            peer_range: Some(peer_range),
            silent,
        })
    }

    fn insert_entry(&mut self, entry: CutEntry) -> Result<(), NetError> {
        if self.entries[..self.len].contains(&entry) {
            return Ok(());
        }
        if self.len >= self.entries.len() {
            return Err(NetError::NoSpace);
        }
        let k = entry.key();
        let pos = self.entries[..self.len]
            .iter()
            .position(|e| e.key() > k)
            .unwrap_or(self.len);
        self.entries.copy_within(pos..self.len, pos + 1);
        self.entries[pos] = entry;
        self.len += 1;
        Ok(())
    }

    pub(super) fn clear(&mut self) {
        self.len = 0;
    }

    pub(super) fn clear_for_range(&mut self, start: u32, end: u32) {
        let mut i = 0usize;
        while i < self.len {
            let e = self.entries[i];
            let matches_src = e.start == start && e.end == end;
            let matches_dst = e.peer_range == Some((start, end));
            if matches_src || matches_dst {
                self.entries.copy_within(i + 1..self.len, i);
                self.len -= 1;
            } else {
                i += 1;
            }
        }
    }

    /// Returns whether `sock` is cut from `addr` by either a reset cut or a
    /// silent cut (used for new connects).
    pub(super) fn is_cut_any(&self, sock: u32, addr: SocketAddr) -> Option<bool> {
        let mut silent = None;
        for entry in &self.entries[..self.len] {
            if (entry.start..entry.end).contains(&sock) && entry.addr == addr {
                if !entry.silent {
                    return Some(false);
                }
                silent = Some(true);
            }
        }
        silent
    }

    /// Returns whether traffic from `sock` to `addr` is under a silent cut.
    pub(super) fn is_silent(&self, sock: u32, addr: SocketAddr) -> bool {
        self.entries[..self.len]
            .iter()
            .any(|e| e.silent && (e.start..e.end).contains(&sock) && e.addr == addr)
    }

    /// Returns whether traffic from `sock` to peer slot `peer` is under a
    /// peer-range silent cut.
    pub(super) fn is_silent_peer(&self, sock: u32, peer: u32) -> bool {
        self.entries[..self.len].iter().any(|e| {
            e.silent
                && (e.start..e.end).contains(&sock)
                && e.peer_range
                    .is_some_and(|(ps, pe)| (ps..pe).contains(&peer))
        })
    }

    pub(super) fn active(&self) -> &[CutEntry] {
        &self.entries[..self.len]
    }
}
