// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from longshore's simulator (`longshore_sim`), Apache-2.0;
// see NOTICE.

//! UDP datagram socket operations for [`Sockets`].

use super::sock::SockState;
use super::Sockets;
use crate::{Chooser, Fault, NetAddr, NetError, PlacedNetFault};
use std::net::SocketAddr;

impl Sockets {
    /// Binds a UDP socket on `sock` at `addr`.
    ///
    /// # Errors
    ///
    /// [`NetError::BadSocket`] if `sock` is out of range.
    pub fn bind_udp(&mut self, sock: u32, addr: SocketAddr) -> Result<(), NetError> {
        let s = self.validate_sock(sock)?;
        let slot = &mut self.socks[s];
        slot.state = SockState::UdpBound;
        slot.addr = Some(NetAddr::Ip(addr));
        slot.has_peer = false;
        slot.rx_head = 0;
        slot.rx_len = 0;
        Ok(())
    }

    /// Connects a UDP socket on `sock` to `addr` (succeeding even if nothing is
    /// bound there, matching POSIX UDP).
    ///
    /// # Errors
    ///
    /// [`NetError::BadSocket`] if `sock` is out of range.
    pub fn connect_udp(&mut self, sock: u32, addr: SocketAddr) -> Result<(), NetError> {
        let s = self.validate_sock(sock)?;
        let server = self
            .socks
            .iter()
            .position(|l| l.state == SockState::UdpBound && l.addr == Some(NetAddr::Ip(addr)));
        let slot = &mut self.socks[s];
        slot.state = SockState::UdpConnected;
        slot.addr = Some(NetAddr::Ip(addr));
        slot.has_peer = server.is_some();
        slot.peer = server.unwrap_or(0) as u32;
        slot.rx_head = 0;
        slot.rx_len = 0;
        Ok(())
    }

    /// Sends one datagram from `sock` to its connected or last-heard peer.
    ///
    /// # Errors
    ///
    /// [`NetError::BadSocket`] if `sock` is out of range; [`NetError::Io`] on a
    /// mismatched placed fault.
    pub fn udp_send(
        &mut self,
        sock: u32,
        bytes: &[u8],
        op: u64,
        chooser: &mut Chooser,
    ) -> Result<usize, NetError> {
        let s = self.validate_sock(sock)?;
        let placed = self.placed.take(op);
        if matches!(
            placed,
            Some(
                PlacedNetFault::Fail
                    | PlacedNetFault::ConnectRefused
                    | PlacedNetFault::Reset
                    | PlacedNetFault::ShortSend
                    | PlacedNetFault::PartialRecv
            )
        ) {
            self.counters.placed_fail.one();
            return Err(NetError::Io);
        }
        if !self.socks[s].has_peer {
            return Ok(bytes.len());
        }
        let to = self.socks[s].peer as usize;
        if !self.udp_target_reachable(sock, to) {
            return Ok(bytes.len());
        }
        let dropped = self.udp_dropped(placed, chooser);
        let n = bytes.len();
        if dropped || n > u16::MAX as usize || self.rx_buf_bytes - self.socks[to].rx_len < n + 4 {
            return Ok(n);
        }
        let base = to * self.rx_buf_bytes;
        let tail = self.socks[to].rx_head + self.socks[to].rx_len;
        let (l, f) = ((n as u16).to_le_bytes(), (sock as u16).to_le_bytes());
        let head = [l[0], l[1], f[0], f[1]];
        for (k, &b) in head.iter().chain(bytes.iter()).enumerate() {
            self.rx_buf[base + (tail + k) % self.rx_buf_bytes] = b;
        }
        self.socks[to].rx_len += n + 4;
        Ok(n)
    }

    fn udp_target_reachable(&self, sock: u32, to: usize) -> bool {
        if !matches!(
            self.socks[to].state,
            SockState::UdpBound | SockState::UdpConnected
        ) || self.cuts.is_silent_peer(sock, to as u32)
        {
            return false;
        }
        if let Some(ip) = self.socks[to]
            .ip_addr()
            .or(self.socks[sock as usize].ip_addr())
        {
            if self.cuts.is_silent(sock, ip) {
                return false;
            }
        }
        true
    }

    fn udp_dropped(&mut self, placed: Option<PlacedNetFault>, chooser: &mut Chooser) -> bool {
        match placed {
            Some(PlacedNetFault::UdpDrop) => {
                self.counters.udp_drop.one();
                true
            }
            Some(PlacedNetFault::BitFlip) => {
                self.counters.bit_flip.one();
                true
            }
            Some(
                PlacedNetFault::Fail
                | PlacedNetFault::ConnectRefused
                | PlacedNetFault::Reset
                | PlacedNetFault::ShortSend
                | PlacedNetFault::PartialRecv,
            ) => false,
            None => {
                if chooser.chance(Fault::UDP_DROP, self.faults.udp_drop()) {
                    self.counters.udp_drop.one();
                    true
                } else if chooser.chance(Fault::BIT_FLIP, self.faults.bit_flip()) {
                    self.counters.bit_flip.one();
                    true
                } else {
                    false
                }
            }
        }
    }

    /// Receives one datagram into `into`, truncating excess bytes as UDP does.
    ///
    /// # Errors
    ///
    /// [`NetError::BadSocket`] if `sock` is out of range;
    /// [`NetError::WouldBlock`] if no datagram waits; [`NetError::Io`] on a
    /// placed fault.
    pub fn udp_recv(&mut self, sock: u32, into: &mut [u8], op: u64) -> Result<usize, NetError> {
        let s = self.validate_sock(sock)?;
        if self.placed.take(op).is_some() {
            self.counters.placed_fail.one();
            return Err(NetError::Io);
        }
        if self.socks[s].rx_len == 0 {
            return Err(NetError::WouldBlock);
        }
        let base = s * self.rx_buf_bytes;
        let head = self.socks[s].rx_head;
        let cap = self.rx_buf_bytes;
        let byte_at = |buf: &[u8], k: usize| buf[base + (head + k) % cap];
        let n = usize::from(u16::from_le_bytes([
            byte_at(&self.rx_buf, 0),
            byte_at(&self.rx_buf, 1),
        ]));
        let from = u32::from(u16::from_le_bytes([
            byte_at(&self.rx_buf, 2),
            byte_at(&self.rx_buf, 3),
        ]));
        let take = n.min(into.len());
        for (k, slot) in into[..take].iter_mut().enumerate() {
            *slot = self.rx_buf[base + (head + 4 + k) % cap];
        }
        let q = &mut self.socks[s];
        q.rx_head = (head + n + 4) % cap;
        q.rx_len -= n + 4;
        if q.state == SockState::UdpBound {
            q.peer = from;
            q.has_peer = true;
        }
        Ok(take)
    }
}
