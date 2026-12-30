// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from longshore's simulator (`longshore_sim`), Apache-2.0;
// see NOTICE.

//! Stream socket operations (IP and Unix) for [`Sockets`].

use super::sock::{ConnectOutcome, SockState};
use super::Sockets;
use crate::{Chooser, Fault, NetAddr, NetError, PlacedNetFault, Shut};
use std::net::{IpAddr, Ipv4Addr, SocketAddr};

const UNSPECIFIED_V4: SocketAddr = SocketAddr::new(IpAddr::V4(Ipv4Addr::UNSPECIFIED), 0);

impl Sockets {
    pub(super) fn validate_sock(&self, sock: u32) -> Result<usize, NetError> {
        let s = sock as usize;
        if s >= self.socks.len() {
            return Err(NetError::BadSocket);
        }
        Ok(s)
    }

    /// Checks whether traffic from stream socket `from` to `to` is blocked by
    /// a silent partition cut.
    pub(super) fn stream_silently_cut(&self, from: usize, to: usize) -> bool {
        if self.cuts.is_silent_peer(from as u32, to as u32) {
            return true;
        }
        let target = self.socks[to]
            .ip_addr()
            .or(self.socks[to].accepted_from)
            .or_else(|| self.socks[from].ip_addr());
        if let Some(ip) = target {
            if self.cuts.is_silent(from as u32, ip) {
                return true;
            }
        }
        if let Some(ip) = self.socks[from].ip_addr() {
            if self.cuts.is_silent(from as u32, ip) {
                return true;
            }
        }
        false
    }

    /// Binds an IP stream listener on `sock` at `addr`.
    ///
    /// # Errors
    ///
    /// [`NetError::BadSocket`] if out of range; [`NetError::AddrInUse`] if an
    /// incompatible listener already holds `addr`.
    pub fn listen(
        &mut self,
        sock: u32,
        addr: SocketAddr,
        reuse_port: bool,
    ) -> Result<(), NetError> {
        let s = self.validate_sock(sock)?;
        let target = Some(NetAddr::Ip(addr));
        if self.socks.iter().any(|l| {
            l.state == SockState::Listening && l.addr == target && !(l.reuse_port && reuse_port)
        }) {
            return Err(NetError::AddrInUse);
        }
        self.socks[s].state = SockState::Listening;
        self.socks[s].addr = target;
        self.socks[s].reuse_port = reuse_port;
        Ok(())
    }

    /// Binds a Unix-domain stream listener on `sock` at `path`.
    ///
    /// # Errors
    ///
    /// [`NetError::BadSocket`], [`NetError::Invalid`],
    /// [`NetError::NameTooLong`], or [`NetError::AddrInUse`].
    pub fn listen_unix(&mut self, sock: u32, path: &[u8]) -> Result<(), NetError> {
        let s = self.validate_sock(sock)?;
        let target = Some(NetAddr::unix(path)?);
        if self
            .socks
            .iter()
            .any(|l| l.state == SockState::Listening && l.addr == target)
        {
            return Err(NetError::AddrInUse);
        }
        self.socks[s].state = SockState::Listening;
        self.socks[s].addr = target;
        Ok(())
    }

    /// Starts or finishes an IP stream connect from `sock` to `addr`.
    ///
    /// Returns [`NetError::WouldBlock`] while waiting for `accept` or while
    /// stalled by a cut.
    ///
    /// # Errors
    ///
    /// [`NetError::BadSocket`], [`NetError::WouldBlock`],
    /// [`NetError::ConnectionRefused`], or [`NetError::Io`].
    pub fn connect(
        &mut self,
        sock: u32,
        addr: SocketAddr,
        op: u64,
        chooser: &mut Chooser,
    ) -> Result<ConnectOutcome, NetError> {
        let s = self.validate_sock(sock)?;
        if let Some(fault) = self.placed.take(op) {
            return self.connect_placed(fault);
        }
        if self.socks[s].state == SockState::Open {
            return Ok(ConnectOutcome::new(self.socks[s].segment, self.path_limit));
        }
        if self.socks[s].state == SockState::Connecting {
            return Err(NetError::WouldBlock);
        }
        self.marks.forget(sock);
        if let Some(silent) = self.cuts.is_cut_any(sock, addr) {
            if !silent {
                self.socks[s].state = SockState::Connecting;
                self.socks[s].addr = Some(NetAddr::Ip(UNSPECIFIED_V4));
            }
            return Err(NetError::WouldBlock);
        }
        let route_idx = self.routes.find(addr);
        let (target_addr, segment) = route_idx.map_or((addr, 0), |k| {
            let r = self.routes.get(k);
            (r.listener, r.segment)
        });
        let listening = self
            .socks
            .iter()
            .any(|l| l.state == SockState::Listening && l.addr == Some(NetAddr::Ip(target_addr)));
        if !listening || chooser.chance(Fault::CONNECT_REFUSED, self.faults.connect_refused()) {
            if listening {
                self.counters.connect_refused.one();
            }
            return Err(NetError::ConnectionRefused);
        }
        self.socks[s].state = SockState::Connecting;
        self.socks[s].addr = Some(NetAddr::Ip(target_addr));
        self.socks[s].segment = segment;
        if let Some(k) = route_idx {
            self.routes.note_connect(k);
        }
        Err(NetError::WouldBlock)
    }

    /// Starts or finishes a Unix-domain stream connect from `sock` to
    /// `path_with_nul`.
    ///
    /// # Errors
    ///
    /// [`NetError::BadSocket`], [`NetError::Invalid`],
    /// [`NetError::NameTooLong`], [`NetError::NotFound`],
    /// [`NetError::WouldBlock`], [`NetError::ConnectionRefused`], or
    /// [`NetError::Io`].
    pub fn connect_unix(
        &mut self,
        sock: u32,
        path_with_nul: &[u8],
        op: u64,
        chooser: &mut Chooser,
    ) -> Result<(), NetError> {
        let s = self.validate_sock(sock)?;
        if let Some(fault) = self.placed.take(op) {
            return self.connect_placed(fault).map(|_| ());
        }
        if self.socks[s].state == SockState::Open {
            return Ok(());
        }
        if self.socks[s].state == SockState::Connecting {
            return Err(NetError::WouldBlock);
        }
        self.marks.forget(sock);
        let target = NetAddr::unix_with_nul(path_with_nul)?;
        let listening = self
            .socks
            .iter()
            .any(|l| l.state == SockState::Listening && l.addr == Some(target));
        if !listening {
            return Err(NetError::NotFound);
        }
        if chooser.chance(Fault::CONNECT_REFUSED, self.faults.connect_refused()) {
            self.counters.connect_refused.one();
            return Err(NetError::ConnectionRefused);
        }
        self.socks[s].state = SockState::Connecting;
        self.socks[s].addr = Some(target);
        Err(NetError::WouldBlock)
    }

    fn connect_placed(&mut self, fault: PlacedNetFault) -> Result<ConnectOutcome, NetError> {
        match fault {
            PlacedNetFault::ConnectRefused => {
                self.counters.connect_refused.one();
                Err(NetError::ConnectionRefused)
            }
            PlacedNetFault::Fail
            | PlacedNetFault::Reset
            | PlacedNetFault::ShortSend
            | PlacedNetFault::PartialRecv
            | PlacedNetFault::BitFlip
            | PlacedNetFault::UdpDrop => {
                self.counters.placed_fail.one();
                Err(NetError::Io)
            }
        }
    }

    /// Accepts a pending client on `listener` into `sock`.
    ///
    /// # Errors
    ///
    /// [`NetError::BadSocket`] if `listener` is not listening or `sock` is out
    /// of range; [`NetError::WouldBlock`] if no client is connecting.
    pub fn accept(&mut self, listener: u32, sock: u32) -> Result<(), NetError> {
        let l = self.validate_sock(listener)?;
        let _s = self.validate_sock(sock)?;
        if self.socks[l].state != SockState::Listening {
            return Err(NetError::BadSocket);
        }
        let addr = self.socks[l].addr;
        let Some(client) = self
            .socks
            .iter()
            .position(|c| c.state == SockState::Connecting && c.addr == addr)
        else {
            return Err(NetError::WouldBlock);
        };
        self.pair_accepted(client as u32, sock, addr);
        Ok(())
    }

    pub(super) fn pair_accepted(&mut self, client: u32, server: u32, addr: Option<NetAddr>) {
        for (me, peer) in [(client, server), (server, client)] {
            let s = &mut self.socks[me as usize];
            s.state = SockState::Open;
            s.peer = peer;
            s.rx_head = 0;
            s.rx_len = 0;
            s.peer_closed = false;
            (s.peer_wr_shut, s.wr_shut, s.rd_shut) = (false, false, false);
            s.reset = false;
            s.accepted_from = None;
        }
        self.marks.forget(server);
        if let Some(NetAddr::Ip(listening)) = addr {
            let port = 49_152 + (client % 16_384) as u16;
            self.socks[server as usize].accepted_from = Some(SocketAddr::new(listening.ip(), port));
        }
    }

    /// Shuts one or both directions of an open stream socket down.
    ///
    /// # Errors
    ///
    /// [`NetError::BadSocket`] or [`NetError::NotConnected`].
    pub fn shutdown(&mut self, sock: u32, how: Shut) -> Result<(), NetError> {
        let s = self.validate_sock(sock)?;
        if self.socks[s].state != SockState::Open {
            return Err(NetError::NotConnected);
        }
        if matches!(how, Shut::Write | Shut::Both) && !self.socks[s].wr_shut {
            self.socks[s].wr_shut = true;
            let peer = self.socks[s].peer as usize;
            if !self.socks[s].peer_closed
                && self.socks[peer].state == SockState::Open
                && self.socks[peer].peer as usize == s
            {
                self.socks[peer].peer_wr_shut = true;
            }
        }
        if matches!(how, Shut::Read | Shut::Both) {
            self.socks[s].rd_shut = true;
            self.socks[s].rx_len = 0;
        }
        Ok(())
    }

    /// Closes `sock`, freeing its slot and notifying its peer if still paired.
    ///
    /// # Errors
    ///
    /// [`NetError::BadSocket`] if `sock` is out of range.
    pub fn close(&mut self, sock: u32) -> Result<(), NetError> {
        let s = self.validate_sock(sock)?;
        self.marks.forget(sock);
        if self.socks[s].state == SockState::Open {
            let peer = self.socks[s].peer as usize;
            if !self.socks[s].peer_closed
                && self.socks[peer].state == SockState::Open
                && self.socks[peer].peer as usize == s
            {
                self.socks[peer].peer_closed = true;
            }
        }
        self.socks[s].state = SockState::Free;
        self.socks[s].addr = None;
        self.socks[s].accepted_from = None;
        Ok(())
    }

    /// Marks `a` and its still-paired peer as reset and discards queued bytes.
    pub(crate) fn reset_pair(&mut self, a: u32) {
        let b = self.socks[a as usize].peer;
        let paired =
            self.socks[b as usize].state == SockState::Open && self.socks[b as usize].peer == a;
        for i in [Some(a), paired.then_some(b)].into_iter().flatten() {
            let s = &mut self.socks[i as usize];
            s.reset = true;
            s.rx_len = 0;
        }
    }
}
