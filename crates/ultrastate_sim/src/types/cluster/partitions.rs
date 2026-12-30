// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Asymmetric partition cuts and healing for [`Cluster`].

use super::Cluster;
use crate::NetError;
use std::net::SocketAddr;

impl Cluster {
    /// Installs a one-way silent cut from `from_slot` to `to_slot`'s address:
    /// UDP datagrams from `from_slot` are dropped silently and TCP traffic
    /// stalls with [`NetError::WouldBlock`], while reverse traffic continues.
    ///
    /// # Errors
    ///
    /// [`NetError::Invalid`] if either slot is invalid or unallocated;
    /// [`NetError::NoSpace`] if the cut table is full.
    pub fn cut_silent(&mut self, from_slot: u32, to_slot: u32) -> Result<(), NetError> {
        let from_socks = self.machine(from_slot).ok_or(NetError::Invalid)?.socks();
        let to = self.machine(to_slot).ok_or(NetError::Invalid)?;
        let (to_addr, to_socks) = (to.addr(), to.socks());
        self.sockets
            .cut_silent_between(from_socks, to_addr, to_socks)
    }

    /// Installs a one-way silent cut from `from_slot` to `to_addr`.
    ///
    /// # Errors
    ///
    /// [`NetError::Invalid`] if `from_slot` is invalid or unallocated;
    /// [`NetError::NoSpace`] if the cut table is full.
    pub fn cut_silent_addr(&mut self, from_slot: u32, to_addr: SocketAddr) -> Result<(), NetError> {
        let from_socks = self.machine(from_slot).ok_or(NetError::Invalid)?.socks();
        self.sockets.cut_silent(from_socks, to_addr)
    }

    /// Installs a one-way reset cut from `from_slot` to `to_slot`'s address.
    ///
    /// # Errors
    ///
    /// [`NetError::Invalid`] if either slot is invalid or unallocated;
    /// [`NetError::NoSpace`] if the cut table is full.
    pub fn cut_reset(&mut self, from_slot: u32, to_slot: u32) -> Result<(), NetError> {
        let from_socks = self.machine(from_slot).ok_or(NetError::Invalid)?.socks();
        let to = self.machine(to_slot).ok_or(NetError::Invalid)?;
        let (to_addr, to_socks) = (to.addr(), to.socks());
        self.sockets
            .cut_reset_between(from_socks, to_addr, to_socks)
    }

    /// Installs a one-way reset cut from `from_slot` to `to_addr`.
    ///
    /// # Errors
    ///
    /// [`NetError::Invalid`] if `from_slot` is invalid or unallocated;
    /// [`NetError::NoSpace`] if the cut table is full.
    pub fn cut_reset_addr(&mut self, from_slot: u32, to_addr: SocketAddr) -> Result<(), NetError> {
        let from_socks = self.machine(from_slot).ok_or(NetError::Invalid)?.socks();
        self.sockets.cut_reset(from_socks, to_addr)
    }

    /// Clears all reset and silent partition cuts across the cluster.
    pub fn heal(&mut self) {
        self.sockets.heal();
    }
}
