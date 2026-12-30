// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Stepping [`ScriptedPeer`] against [`Sockets`].

use super::{PeerAction, PeerStep, ScriptedPeer};
use crate::{Chooser, NetError, Sockets};

impl ScriptedPeer {
    /// Executes one scripted step against `sock` in `sockets` (stream or UDP).
    ///
    /// On UDP sockets, incoming datagrams longer than `scratch_bytes` are
    /// truncated by [`Sockets::udp_recv`]; on streams, partial sends retain
    /// remaining bytes and advance the script only once all bytes are sent.
    ///
    /// # Errors
    ///
    /// [`NetError::Invalid`] if `SendBytes` exceeds the loaded payload or
    /// `FlipBit` specifies `bit >= 8`; otherwise any error returned by
    /// `sockets` (except `WouldBlock` on receives or sends, which returns
    /// [`PeerStep::Waiting`] without advancing or dropping buffered data).
    pub fn step_sockets(
        &mut self,
        sockets: &mut Sockets,
        sock: u32,
        chooser: &mut Chooser,
    ) -> Result<PeerStep, NetError> {
        let Some(action) = self.current_action() else {
            return Ok(PeerStep::Done);
        };
        let udp = sockets.is_udp(sock);
        match action {
            PeerAction::Stall => {
                self.cursor += 1;
                Ok(PeerStep::Stalled)
            }
            PeerAction::Close => {
                sockets.close(sock)?;
                self.closed = true;
                self.cursor += 1;
                Ok(PeerStep::Closed)
            }
            PeerAction::RecvThenClose => self.sock_recv_then_close(sockets, sock, udp, chooser),
            PeerAction::SendBytes { offset, len } => {
                self.sock_send_bytes(sockets, sock, udp, chooser, offset, len)
            }
            PeerAction::Flood { byte, count } => {
                self.sock_flood(sockets, sock, udp, chooser, byte, count)
            }
            PeerAction::FlipBit { offset, bit } => {
                self.sock_flip_bit(sockets, sock, udp, chooser, offset, bit)
            }
            PeerAction::ReplayLast => self.sock_replay_last(sockets, sock, udp, chooser),
        }
    }

    fn sock_recv_raw(
        &mut self,
        sockets: &mut Sockets,
        sock: u32,
        udp: bool,
        chooser: &mut Chooser,
    ) -> Result<Option<usize>, NetError> {
        let res = if udp {
            sockets.udp_recv(sock, &mut self.rx_buf, 0)
        } else {
            sockets.recv(sock, &mut self.rx_buf, 0, chooser)
        };
        match res {
            Ok(0) if !udp => Ok(Some(0)),
            Ok(n) => {
                self.last_len = n;
                self.has_rx = true;
                Ok(Some(n))
            }
            Err(NetError::WouldBlock) => Ok(None),
            Err(e) => Err(e),
        }
    }

    fn sock_send_raw(
        sockets: &mut Sockets,
        sock: u32,
        udp: bool,
        bytes: &[u8],
        chooser: &mut Chooser,
    ) -> Result<Option<usize>, NetError> {
        let res = if udp {
            sockets.udp_send(sock, bytes, 0, chooser)
        } else {
            sockets.send(sock, bytes, 0, chooser).map(|out| out.bytes())
        };
        match res {
            Ok(n) => Ok(Some(n)),
            Err(NetError::WouldBlock) => Ok(None),
            Err(e) => Err(e),
        }
    }

    fn sock_flush_tx(
        &mut self,
        sockets: &mut Sockets,
        sock: u32,
        udp: bool,
        chooser: &mut Chooser,
    ) -> Result<PeerStep, NetError> {
        let slice = &self.tx_buf[self.tx_off..self.tx_len];
        let Some(sent) = Self::sock_send_raw(sockets, sock, udp, slice, chooser)? else {
            return Ok(PeerStep::Waiting);
        };
        self.tx_off += sent;
        if self.tx_off >= self.tx_len {
            self.clear_tx();
            self.cursor += 1;
        }
        Ok(PeerStep::Sent(sent))
    }

    fn sock_recv_then_close(
        &mut self,
        sockets: &mut Sockets,
        sock: u32,
        udp: bool,
        chooser: &mut Chooser,
    ) -> Result<PeerStep, NetError> {
        if self.sock_recv_raw(sockets, sock, udp, chooser)?.is_none() {
            return Ok(PeerStep::Waiting);
        }
        sockets.close(sock)?;
        self.closed = true;
        self.cursor += 1;
        Ok(PeerStep::Closed)
    }

    fn sock_send_bytes(
        &mut self,
        sockets: &mut Sockets,
        sock: u32,
        udp: bool,
        chooser: &mut Chooser,
        offset: u32,
        len: u32,
    ) -> Result<PeerStep, NetError> {
        let (start, end) = self.payload_range(offset, len).ok_or(NetError::Invalid)?;
        let total = end - start;
        let rem = &self.payload[start + self.tx_off..end];
        let Some(sent) = Self::sock_send_raw(sockets, sock, udp, rem, chooser)? else {
            return Ok(PeerStep::Waiting);
        };
        self.tx_off += sent;
        if self.tx_off >= total {
            self.tx_off = 0;
            self.cursor += 1;
        }
        Ok(PeerStep::Sent(sent))
    }

    fn sock_flood(
        &mut self,
        sockets: &mut Sockets,
        sock: u32,
        udp: bool,
        chooser: &mut Chooser,
        byte: u8,
        count: u32,
    ) -> Result<PeerStep, NetError> {
        if count == 0 {
            self.cursor += 1;
            return Ok(PeerStep::Sent(0));
        }
        if self.flood_remaining == 0 {
            self.flood_remaining = count;
        }
        let chunk = (self.flood_remaining as usize).min(self.tx_buf.len());
        self.tx_buf[..chunk].fill(byte);
        let Some(sent) = Self::sock_send_raw(sockets, sock, udp, &self.tx_buf[..chunk], chooser)?
        else {
            return Ok(PeerStep::Waiting);
        };
        self.flood_remaining = self.flood_remaining.saturating_sub(sent as u32);
        if self.flood_remaining == 0 {
            self.cursor += 1;
        }
        Ok(PeerStep::Sent(sent))
    }

    fn sock_flip_bit(
        &mut self,
        sockets: &mut Sockets,
        sock: u32,
        udp: bool,
        chooser: &mut Chooser,
        offset: u32,
        bit: u8,
    ) -> Result<PeerStep, NetError> {
        if bit >= 8 {
            return Err(NetError::Invalid);
        }
        if !self.tx_ready {
            let Some(n) = self.sock_recv_raw(sockets, sock, udp, chooser)? else {
                return Ok(PeerStep::Waiting);
            };
            if n == 0 && !udp {
                self.cursor += 1;
                return Ok(PeerStep::Received(0));
            }
            self.stage_last_for_tx(Some((offset, bit)));
        }
        self.sock_flush_tx(sockets, sock, udp, chooser)
    }

    fn sock_replay_last(
        &mut self,
        sockets: &mut Sockets,
        sock: u32,
        udp: bool,
        chooser: &mut Chooser,
    ) -> Result<PeerStep, NetError> {
        if !self.tx_ready {
            if !self.has_rx {
                let Some(n) = self.sock_recv_raw(sockets, sock, udp, chooser)? else {
                    return Ok(PeerStep::Waiting);
                };
                if n == 0 && !udp {
                    self.cursor += 1;
                    return Ok(PeerStep::Received(0));
                }
            }
            self.stage_last_for_tx(None);
        }
        self.sock_flush_tx(sockets, sock, udp, chooser)
    }
}
