// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from longshore's simulator (`longshore_sim`), Apache-2.0;
// see NOTICE.

//! Fixed-capacity, canonically sorted listener routes.

use crate::NetError;
use std::net::{IpAddr, SocketAddr};

#[derive(Clone, Copy)]
pub(super) struct RouteEntry {
    pub(super) addr: SocketAddr,
    pub(super) listener: SocketAddr,
    pub(super) segment: u32,
    pub(super) connects: u64,
}

impl RouteEntry {
    pub(super) const EMPTY: Self = Self {
        addr: SocketAddr::new(IpAddr::V4(std::net::Ipv4Addr::UNSPECIFIED), 0),
        listener: SocketAddr::new(IpAddr::V4(std::net::Ipv4Addr::UNSPECIFIED), 0),
        segment: 0,
        connects: 0,
    };
}

/// Canonical total order for `SocketAddr` independent of insertion order.
pub(super) fn addr_key(addr: SocketAddr) -> (u8, [u8; 16], u16) {
    match addr {
        SocketAddr::V4(v4) => {
            let mut octets = [0u8; 16];
            octets[..4].copy_from_slice(&v4.ip().octets());
            (4, octets, v4.port())
        }
        SocketAddr::V6(v6) => (6, v6.ip().octets(), v6.port()),
    }
}

#[derive(Clone)]
pub(super) struct Routes {
    entries: Box<[RouteEntry]>,
    len: usize,
}

impl Routes {
    pub(super) fn new(cap: usize) -> Self {
        Self {
            entries: vec![RouteEntry::EMPTY; cap].into_boxed_slice(),
            len: 0,
        }
    }

    pub(super) fn insert(
        &mut self,
        addr: SocketAddr,
        listener: SocketAddr,
        segment: u32,
    ) -> Result<(), NetError> {
        if let Some(existing) = self.entries[..self.len].iter_mut().find(|r| r.addr == addr) {
            existing.listener = listener;
            existing.segment = segment;
            existing.connects = 0;
            return Ok(());
        }
        if self.len >= self.entries.len() {
            return Err(NetError::NoSpace);
        }
        let key = addr_key(addr);
        let pos = self.entries[..self.len]
            .iter()
            .position(|r| addr_key(r.addr) > key)
            .unwrap_or(self.len);
        self.entries.copy_within(pos..self.len, pos + 1);
        self.entries[pos] = RouteEntry {
            addr,
            listener,
            segment,
            connects: 0,
        };
        self.len += 1;
        Ok(())
    }

    pub(super) fn find(&self, addr: SocketAddr) -> Option<usize> {
        self.entries[..self.len].iter().position(|r| r.addr == addr)
    }

    pub(super) fn get(&self, idx: usize) -> RouteEntry {
        self.entries[idx]
    }

    pub(super) fn note_connect(&mut self, idx: usize) {
        self.entries[idx].connects += 1;
    }

    pub(super) fn connects(&self, addr: SocketAddr) -> u64 {
        self.find(addr).map_or(0, |k| self.entries[k].connects)
    }

    pub(super) fn active(&self) -> &[RouteEntry] {
        &self.entries[..self.len]
    }
}
