// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from longshore's simulator (`longshore_sim`), Apache-2.0;
// see NOTICE.

//! Stream socket send and receive operations for [`Sockets`].

use super::sock::{SendOutcome, SockState};
use super::Sockets;
use crate::{Chooser, Fault, Kind, NetError, PlacedNetFault};

impl Sockets {
    /// Sends stream bytes from `sock` to its peer.
    ///
    /// # Errors
    ///
    /// [`NetError::BadSocket`], [`NetError::ConnectionReset`],
    /// [`NetError::BrokenPipe`], [`NetError::WouldBlock`], or [`NetError::Io`].
    pub fn send(
        &mut self,
        sock: u32,
        bytes: &[u8],
        op: u64,
        chooser: &mut Chooser,
    ) -> Result<SendOutcome, NetError> {
        let s = self.validate_sock(sock)?;
        let placed = self.placed.take(op);
        if self.socks[s].reset {
            return Err(NetError::ConnectionReset);
        }
        if self.socks[s].state != SockState::Open
            || self.socks[s].peer_closed
            || self.socks[s].wr_shut
        {
            return Err(NetError::BrokenPipe);
        }
        let peer = self.socks[s].peer as usize;
        if self.socks[peer].state != SockState::Open || self.socks[peer].peer as usize != s {
            return Err(NetError::BrokenPipe);
        }
        if self.stream_silently_cut(s, peer) {
            return Err(NetError::WouldBlock);
        }
        if let Some(PlacedNetFault::Reset) = placed {
            self.reset_pair(sock);
            self.counters.reset.one();
            return Err(NetError::ConnectionReset);
        }
        if matches!(
            placed,
            Some(
                PlacedNetFault::Fail
                    | PlacedNetFault::ConnectRefused
                    | PlacedNetFault::PartialRecv
                    | PlacedNetFault::UdpDrop
            )
        ) {
            self.counters.placed_fail.one();
            return Err(NetError::Io);
        }
        if placed.is_none() && chooser.chance(Fault::RESET, self.faults.reset()) {
            self.reset_pair(sock);
            self.counters.reset.one();
            return Err(NetError::ConnectionReset);
        }
        if self.socks[peer].rd_shut {
            return Ok(SendOutcome::new(bytes.len(), None));
        }
        let space = self.rx_buf_bytes - self.socks[peer].rx_len;
        if space == 0 || bytes.is_empty() {
            return if bytes.is_empty() {
                Ok(SendOutcome::new(0, None))
            } else {
                Err(NetError::WouldBlock)
            };
        }
        let (n, flip) = self.pick_send_params(bytes.len().min(space), placed, chooser);
        self.push_rx_bytes(sock, peer as u32, &bytes[..n], flip);
        Ok(SendOutcome::new(n, Some(peer as u32)))
    }

    fn pick_send_params(
        &mut self,
        avail: usize,
        placed: Option<PlacedNetFault>,
        chooser: &mut Chooser,
    ) -> (usize, Option<(usize, u8)>) {
        let mut n = avail;
        let flip = match placed {
            Some(PlacedNetFault::ShortSend) => {
                if n >= 2 {
                    n = 1 + chooser.below(Kind::Size, (n - 1) as u64) as usize;
                    self.counters.short_send.one();
                }
                None
            }
            Some(PlacedNetFault::BitFlip) => {
                self.counters.bit_flip.one();
                Some((
                    chooser.below(Kind::Size, n as u64) as usize,
                    1u8 << chooser.below(Kind::Size, 8),
                ))
            }
            Some(
                PlacedNetFault::Fail
                | PlacedNetFault::ConnectRefused
                | PlacedNetFault::Reset
                | PlacedNetFault::PartialRecv
                | PlacedNetFault::UdpDrop,
            ) => None,
            None => {
                if chooser.chance(Fault::SHORT_SEND, self.faults.short_send()) {
                    n = 1 + chooser.below(Kind::Size, n as u64) as usize;
                    self.counters.short_send.one();
                }
                chooser
                    .chance(Fault::BIT_FLIP, self.faults.bit_flip())
                    .then(|| {
                        self.counters.bit_flip.one();
                        (
                            chooser.below(Kind::Size, n as u64) as usize,
                            1u8 << chooser.below(Kind::Size, 8),
                        )
                    })
            }
        };
        (n, flip)
    }

    fn push_rx_bytes(&mut self, from: u32, to: u32, src: &[u8], flip: Option<(usize, u8)>) {
        let p_idx = to as usize;
        let base = p_idx * self.rx_buf_bytes;
        let tail = self.socks[p_idx].rx_head + self.socks[p_idx].rx_len;
        for (k, &orig) in src.iter().enumerate() {
            let mut byte = orig;
            if let Some((at, bit)) = flip {
                if at == k {
                    byte ^= bit;
                }
            }
            self.rx_buf[base + (tail + k) % self.rx_buf_bytes] = byte;
        }
        let waiting = self.socks[p_idx].rx_len;
        self.socks[p_idx].rx_len += src.len();
        self.marks.sent(from, to, waiting, src.len());
    }

    /// Receives stream bytes from `sock` into `into`.
    ///
    /// # Errors
    ///
    /// [`NetError::BadSocket`], [`NetError::ConnectionReset`],
    /// [`NetError::BrokenPipe`], [`NetError::WouldBlock`], or [`NetError::Io`].
    pub fn recv(
        &mut self,
        sock: u32,
        into: &mut [u8],
        op: u64,
        chooser: &mut Chooser,
    ) -> Result<usize, NetError> {
        let s = self.validate_sock(sock)?;
        let placed = self.placed.take(op);
        if self.socks[s].reset {
            return Err(NetError::ConnectionReset);
        }
        if self.socks[s].state != SockState::Open {
            return Err(NetError::BrokenPipe);
        }
        if self.socks[s].rd_shut {
            return Ok(0);
        }
        let peer = self.socks[s].peer as usize;
        if self.socks[peer].state == SockState::Open
            && self.socks[peer].peer as usize == s
            && self.stream_silently_cut(peer, s)
        {
            return Err(NetError::WouldBlock);
        }
        let avail = self.socks[s].rx_len;
        if avail == 0 {
            if self.socks[s].peer_closed || self.socks[s].peer_wr_shut {
                return Ok(0);
            }
            return Err(NetError::WouldBlock);
        }
        if let Some(PlacedNetFault::Reset) = placed {
            self.reset_pair(sock);
            self.counters.reset.one();
            return Err(NetError::ConnectionReset);
        }
        if matches!(
            placed,
            Some(
                PlacedNetFault::Fail
                    | PlacedNetFault::ConnectRefused
                    | PlacedNetFault::ShortSend
                    | PlacedNetFault::BitFlip
                    | PlacedNetFault::UdpDrop
            )
        ) {
            self.counters.placed_fail.one();
            return Err(NetError::Io);
        }
        if placed.is_none() && chooser.chance(Fault::RESET, self.faults.reset()) {
            self.reset_pair(sock);
            self.counters.reset.one();
            return Err(NetError::ConnectionReset);
        }
        let n = self.pick_recv_len(into.len().min(avail), placed, chooser);
        self.copy_out_rx(s, &mut into[..n]);
        Ok(n)
    }

    fn pick_recv_len(
        &mut self,
        avail: usize,
        placed: Option<PlacedNetFault>,
        chooser: &mut Chooser,
    ) -> usize {
        if avail == 0 {
            return 0;
        }
        let mut n = avail;
        match placed {
            Some(PlacedNetFault::PartialRecv) => {
                if n >= 2 {
                    n = 1 + chooser.below(Kind::Size, (n - 1) as u64) as usize;
                    self.counters.partial_recv.one();
                }
            }
            Some(
                PlacedNetFault::Fail
                | PlacedNetFault::ConnectRefused
                | PlacedNetFault::Reset
                | PlacedNetFault::ShortSend
                | PlacedNetFault::BitFlip
                | PlacedNetFault::UdpDrop,
            ) => {}
            None => {
                if chooser.chance(Fault::PARTIAL_RECV, self.faults.partial_recv()) {
                    n = 1 + chooser.below(Kind::Size, n as u64) as usize;
                    self.counters.partial_recv.one();
                }
            }
        }
        n
    }

    pub(super) fn copy_out_rx(&mut self, s: usize, dst: &mut [u8]) {
        let base = s * self.rx_buf_bytes;
        let head = self.socks[s].rx_head;
        for (k, slot) in dst.iter_mut().enumerate() {
            *slot = self.rx_buf[base + (head + k) % self.rx_buf_bytes];
        }
        self.socks[s].rx_head = (head + dst.len()) % self.rx_buf_bytes;
        self.socks[s].rx_len -= dst.len();
    }
}
