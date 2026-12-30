// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from longshore's simulator (`longshore_sim`), Apache-2.0;
// see NOTICE.

//! Plain-call simulated IP/Unix stream sockets and UDP datagrams.

mod cuts;
mod datagram;
mod digest;
mod hooks;
mod packet_marks;
mod placed;
mod routes;
mod sock;
mod stream;
mod stream_io;

pub use sock::{ConnectOutcome, RecvState, SendOutcome};

use crate::{NetAddr, NetConfig, NetError, NetFaultCounters, NetFaults, PlacedNetFault};
use cuts::Cuts;
use packet_marks::PacketMarks;
use placed::PlacedTable;
use routes::Routes;
use sock::{SockSlot, SockState};
use std::net::SocketAddr;

/// Pre-allocated pool of simulated IP/Unix stream sockets and UDP datagrams
/// with routes, reset and TCP-safe silent cuts, packet-boundary marks, and
/// faults by rate and placement.
#[derive(Clone)]
pub struct Sockets {
    config: NetConfig,
    faults: NetFaults,
    counters: NetFaultCounters,
    socks: Box<[SockSlot]>,
    rx_buf_bytes: usize,
    rx_buf: Box<[u8]>,
    marks: PacketMarks,
    routes: Routes,
    cuts: Cuts,
    placed: PlacedTable,
    path_limit: u32,
}

impl Sockets {
    /// Builds an empty socket world with the capacities of `config` and no
    /// faults. Allocates once here.
    ///
    /// # Panics
    ///
    /// If `config` has zero `rx_buf_bytes` or overflows buffer sizing.
    #[must_use]
    pub fn new(config: NetConfig) -> Self {
        config.validate();
        let n = config.sockets_max() as usize;
        let rx_buf_bytes = config.rx_buf_bytes();
        Self {
            config,
            faults: NetFaults::NONE,
            counters: NetFaultCounters::default(),
            socks: (0..n).map(|_| SockSlot::FREE).collect(),
            rx_buf_bytes,
            rx_buf: vec![0u8; n * rx_buf_bytes].into_boxed_slice(),
            marks: PacketMarks::new(n, config.packet_marks() as usize),
            routes: Routes::new(config.max_routes() as usize),
            cuts: Cuts::new(config.max_cuts() as usize),
            placed: PlacedTable::new(config.placed_faults() as usize),
            path_limit: 0,
        }
    }

    /// Capacities this instance was built with.
    #[must_use]
    pub const fn config(&self) -> NetConfig {
        self.config
    }

    /// Current fault rates.
    #[must_use]
    pub const fn faults(&self) -> NetFaults {
        self.faults
    }

    /// Replaces fault rates from now on.
    pub const fn set_faults(&mut self, faults: NetFaults) {
        self.faults = faults;
    }

    /// Diagnostic counters of faults injected so far.
    #[must_use]
    pub const fn counters(&self) -> NetFaultCounters {
        self.counters
    }

    /// Largest segment the simulated path reports on routed connects, or 0.
    #[must_use]
    pub const fn path_limit(&self) -> u32 {
        self.path_limit
    }

    /// Sets the path segment limit reported on routed connects.
    pub const fn set_path_limit(&mut self, limit: u32) {
        self.path_limit = limit;
    }

    /// Places `fault` on caller-numbered operation `op` (1-based).
    ///
    /// # Errors
    ///
    /// [`NetError::Invalid`] if `op == 0`; [`NetError::NoSpace`] if the
    /// placed-fault table is full.
    pub fn place(&mut self, op: u64, fault: PlacedNetFault) -> Result<(), NetError> {
        self.placed.place(op, fault)
    }

    /// Adds or replaces an alternate address `addr` pointing at `listener`.
    ///
    /// # Errors
    ///
    /// [`NetError::NoSpace`] if the route table is full.
    pub fn route(
        &mut self,
        addr: SocketAddr,
        listener: SocketAddr,
        segment_size: u32,
    ) -> Result<(), NetError> {
        self.routes.insert(addr, listener, segment_size)
    }

    /// Connects to routed address `addr` that reached its listener.
    #[must_use]
    pub fn route_connects(&self, addr: SocketAddr) -> u64 {
        self.routes.connects(addr)
    }

    /// Cuts `socks` off from `addr` with immediate resets on open connections
    /// (matching Longshore's `SimIo::cut`) and stalled connects until
    /// [`heal`](Self::heal).
    ///
    /// # Errors
    ///
    /// [`NetError::NoSpace`] if the cut table is full.
    pub fn cut_reset(
        &mut self,
        socks: core::ops::Range<u32>,
        addr: SocketAddr,
    ) -> Result<(), NetError> {
        self.cuts.insert(socks.start, socks.end, addr, false)?;
        let end = socks.end.min(self.socks.len() as u32);
        for s in socks.start..end {
            let sock = &self.socks[s as usize];
            if sock.state == SockState::Open && sock.addr == Some(NetAddr::Ip(addr)) {
                let peer = sock.peer as usize;
                self.socks[s as usize].reset = true;
                self.socks[peer].reset = true;
            }
        }
        Ok(())
    }

    /// Cuts traffic from `socks` to `addr` silently until [`heal`](Self::heal):
    /// UDP datagrams are dropped silently, while TCP connects and open-stream
    /// sends/receives stall with [`NetError::WouldBlock`] so healing preserves
    /// TCP's in-order byte stream.
    ///
    /// # Errors
    ///
    /// [`NetError::NoSpace`] if the cut table is full.
    pub fn cut_silent(
        &mut self,
        socks: core::ops::Range<u32>,
        addr: SocketAddr,
    ) -> Result<(), NetError> {
        self.cuts.insert(socks.start, socks.end, addr, true)
    }

    /// Clears all reset and silent partition cuts.
    pub fn heal(&mut self) {
        self.cuts.clear();
    }

    /// Cuts traffic from `socks` to `to_addr` or peer sockets in `to_socks`
    /// with immediate resets on matching open streams until [`heal`](Self::heal).
    ///
    /// # Errors
    ///
    /// [`NetError::NoSpace`] if the cut table is full.
    pub fn cut_reset_between(
        &mut self,
        socks: core::ops::Range<u32>,
        to_addr: SocketAddr,
        to_socks: core::ops::Range<u32>,
    ) -> Result<(), NetError> {
        self.cuts.insert_between(
            socks.start,
            socks.end,
            to_addr,
            (to_socks.start, to_socks.end),
            false,
        )?;
        let end = socks.end.min(self.socks.len() as u32);
        for s in socks.start..end {
            let sock = &self.socks[s as usize];
            let peer = sock.peer;
            let hit = sock.state == SockState::Open
                && (sock.addr == Some(NetAddr::Ip(to_addr)) || to_socks.contains(&peer));
            if hit {
                self.socks[s as usize].reset = true;
                self.socks[peer as usize].reset = true;
            }
        }
        Ok(())
    }

    /// Cuts traffic silently from `socks` to `to_addr` or peer sockets in
    /// `to_socks` until [`heal`](Self::heal): UDP datagrams are dropped
    /// silently and TCP connects/streams stall with [`NetError::WouldBlock`].
    ///
    /// # Errors
    ///
    /// [`NetError::NoSpace`] if the cut table is full.
    pub fn cut_silent_between(
        &mut self,
        socks: core::ops::Range<u32>,
        to_addr: SocketAddr,
        to_socks: core::ops::Range<u32>,
    ) -> Result<(), NetError> {
        self.cuts.insert_between(
            socks.start,
            socks.end,
            to_addr,
            (to_socks.start, to_socks.end),
            true,
        )
    }

    /// Removes every cut whose source or peer range matches `range`.
    pub fn clear_cuts_for(&mut self, range: core::ops::Range<u32>) {
        self.cuts.clear_for_range(range.start, range.end);
    }

    /// Peer address recorded for an accepted IP stream socket.
    #[must_use]
    pub fn peer_addr(&self, sock: u32) -> Option<SocketAddr> {
        let s = self.socks.get(sock as usize)?;
        (s.state == SockState::Open)
            .then_some(s.accepted_from)
            .flatten()
    }

    /// Whether `sock` is a UDP socket.
    #[must_use]
    pub fn is_udp(&self, sock: u32) -> bool {
        self.socks
            .get(sock as usize)
            .is_some_and(|s| matches!(s.state, SockState::UdpBound | SockState::UdpConnected))
    }

    /// Whether `sock` is a Unix-domain stream socket (or paired with one).
    #[must_use]
    pub fn is_unix(&self, sock: u32) -> bool {
        let Some(s) = self.socks.get(sock as usize) else {
            return false;
        };
        let unix = |a: Option<NetAddr>| a.is_some_and(|addr| addr.is_unix());
        unix(s.addr) || (s.state == SockState::Open && unix(self.socks[s.peer as usize].addr))
    }

    /// Whether `sock` is currently in the `Connecting` state.
    #[must_use]
    pub fn is_connecting(&self, sock: u32) -> bool {
        self.socks
            .get(sock as usize)
            .is_some_and(|s| s.state == SockState::Connecting)
    }

    /// Releases a cancelled `Connecting` socket back to `Free`.
    pub fn release_connecting(&mut self, sock: u32) {
        if let Some(s) = self.socks.get_mut(sock as usize) {
            if s.state == SockState::Connecting {
                s.state = SockState::Free;
            }
        }
    }

    /// Marks whether each stream send from `sock` ends a buffer (preventing
    /// coalescing with the next packet in external zero-copy receive areas).
    pub fn end_sends(&mut self, sock: u32, on: bool) {
        self.marks.end_sends(sock, on);
    }

    /// Copies the lengths of the last stream packets sent (oldest first) into
    /// `into`, returning `(written, total_sent)`. Always returns `(0, 0)` under
    /// `--cfg ultrastate_explore`.
    pub fn last_packets(&self, into: &mut [u32]) -> (usize, u64) {
        self.marks.last(into)
    }

    /// Frees every socket and clears packet marks, modeling process exit or
    /// power loss on volatile socket state.
    pub fn drop_process(&mut self) {
        for s in &mut self.socks {
            s.reset_for_exit();
        }
        self.marks.reset();
    }

    /// Closes and resets every socket slot in `range`, notifying any open
    /// remote peers and clearing packet marks for those slots without touching
    /// other machines' sockets.
    pub fn drop_range(&mut self, range: core::ops::Range<u32>) {
        let end = range.end.min(self.socks.len() as u32);
        for s in range.start..end {
            let _res = self.close(s);
            self.socks[s as usize].reset_for_exit();
        }
    }
}
