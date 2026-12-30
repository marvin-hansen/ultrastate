// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from longshore's simulator (`longshore_sim`), Apache-2.0;
// see NOTICE.

//! Socket slot state and small outcome types.

use crate::NetAddr;
use std::net::SocketAddr;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum SockState {
    Free,
    Listening,
    Connecting,
    Open,
    UdpBound,
    UdpConnected,
}

#[derive(Clone, Copy)]
pub(super) struct SockSlot {
    pub(super) state: SockState,
    pub(super) addr: Option<NetAddr>,
    pub(super) peer: u32,
    pub(super) rx_head: usize,
    pub(super) rx_len: usize,
    pub(super) accepted_from: Option<SocketAddr>,
    pub(super) reuse_port: bool,
    pub(super) peer_closed: bool,
    pub(super) peer_wr_shut: bool,
    pub(super) wr_shut: bool,
    pub(super) rd_shut: bool,
    pub(super) reset: bool,
    pub(super) has_peer: bool,
    pub(super) segment: u32,
}

impl SockSlot {
    pub(super) const FREE: Self = Self {
        state: SockState::Free,
        addr: None,
        peer: 0,
        rx_head: 0,
        rx_len: 0,
        accepted_from: None,
        reuse_port: false,
        peer_closed: false,
        peer_wr_shut: false,
        wr_shut: false,
        rd_shut: false,
        reset: false,
        has_peer: false,
        segment: 0,
    };

    pub(super) fn reset_for_exit(&mut self) {
        *self = Self::FREE;
    }

    pub(super) const fn ip_addr(&self) -> Option<SocketAddr> {
        match self.addr {
            Some(NetAddr::Ip(ip)) => Some(ip),
            Some(NetAddr::Unix { .. }) | None => None,
        }
    }
}

/// Immediate state of a stream socket inspected before draining receive bytes
/// (used by external zero-copy receive engines).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RecvState {
    /// Connection was reset.
    Reset,
    /// Socket is not an open stream.
    NotOpen,
    /// Read side has been shut down.
    ReadShut,
    /// No bytes remain and the peer has closed or shut down its write side.
    Eof,
    /// No bytes are currently queued.
    Empty,
    /// `n` unread bytes wait in the socket's receive buffer.
    Data(usize),
}

/// Result of a stream send, including the peer socket slot that received bytes
/// so an external zero-copy adapter can wake it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SendOutcome {
    bytes: usize,
    woken_peer: Option<u32>,
}

impl SendOutcome {
    pub(super) const fn new(bytes: usize, woken_peer: Option<u32>) -> Self {
        Self { bytes, woken_peer }
    }

    /// Bytes accepted into the peer's receive buffer (or dropped if read-shut).
    #[must_use]
    pub const fn bytes(self) -> usize {
        self.bytes
    }

    /// Peer socket slot to wake when bytes were queued, if any.
    #[must_use]
    pub const fn woken_peer(self) -> Option<u32> {
        self.woken_peer
    }
}

/// Result of a completed IP stream connect, carrying routed segment metadata.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ConnectOutcome {
    segment: u32,
    path_limit: u32,
}

impl ConnectOutcome {
    pub(super) const fn new(segment: u32, path_limit: u32) -> Self {
        Self {
            segment,
            path_limit,
        }
    }

    /// Segment size of the route taken, or 0 if unrouted.
    #[must_use]
    pub const fn segment(self) -> u32 {
        self.segment
    }

    /// Path limit configured on [`Sockets`](crate::Sockets), or 0 if unknown.
    #[must_use]
    pub const fn path_limit(self) -> u32 {
        self.path_limit
    }
}
