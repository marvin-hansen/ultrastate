// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Stepping [`ScriptedPeer`] against [`PacketLink`].

use super::{PeerAction, PeerStep, ScriptedPeer};
use crate::{End, PacketError, PacketLink};

impl ScriptedPeer {
    /// Executes one scripted step against `end` of `link`.
    ///
    /// Packets larger than `scratch_bytes` remain queued on `link` and return
    /// [`PeerStep::Waiting`]. Buffered frames prepared by `FlipBit` or
    /// `ReplayLast` stay staged if `link.send` fails with
    /// [`PacketError::Full`], so retrying resends the same frame without
    /// consuming another packet.
    ///
    /// # Errors
    ///
    /// [`PacketError::TooLong`] if `SendBytes` is out of range for the loaded
    /// payload, `FlipBit` specifies `bit >= 8`, or an outgoing packet (including
    /// a `Flood` chunk of `scratch_bytes`) exceeds
    /// [`PacketSizes::packet_max`](crate::PacketSizes::packet_max);
    /// [`PacketError::Full`] if the link queue or slot pool is full.
    pub fn step_link(&mut self, link: &mut PacketLink, end: End) -> Result<PeerStep, PacketError> {
        let Some(action) = self.current_action() else {
            return Ok(PeerStep::Done);
        };
        match action {
            PeerAction::Stall => {
                self.cursor += 1;
                Ok(PeerStep::Stalled)
            }
            PeerAction::Close => {
                self.closed = true;
                self.cursor += 1;
                Ok(PeerStep::Closed)
            }
            PeerAction::RecvThenClose => {
                let Some(n) = link.recv(end, &mut self.rx_buf) else {
                    return Ok(PeerStep::Waiting);
                };
                self.last_len = n;
                self.has_rx = true;
                self.closed = true;
                self.cursor += 1;
                Ok(PeerStep::Closed)
            }
            PeerAction::SendBytes { offset, len } => {
                let (start, end_at) = self
                    .payload_range(offset, len)
                    .ok_or(PacketError::TooLong)?;
                let n = end_at - start;
                link.send(end, &self.payload[start..end_at])?;
                self.cursor += 1;
                Ok(PeerStep::Sent(n))
            }
            PeerAction::Flood { byte, count } => self.link_flood(link, end, byte, count),
            PeerAction::FlipBit { offset, bit } => self.link_flip_bit(link, end, offset, bit),
            PeerAction::ReplayLast => self.link_replay_last(link, end),
        }
    }

    fn link_flush_tx(&mut self, link: &mut PacketLink, end: End) -> Result<PeerStep, PacketError> {
        let n = self.tx_len;
        link.send(end, &self.tx_buf[..n])?;
        self.clear_tx();
        self.cursor += 1;
        Ok(PeerStep::Sent(n))
    }

    fn link_flood(
        &mut self,
        link: &mut PacketLink,
        end: End,
        byte: u8,
        count: u32,
    ) -> Result<PeerStep, PacketError> {
        if count == 0 {
            self.cursor += 1;
            return Ok(PeerStep::Sent(0));
        }
        if self.flood_remaining == 0 {
            self.flood_remaining = count;
        }
        let chunk = (self.flood_remaining as usize).min(self.tx_buf.len());
        self.tx_buf[..chunk].fill(byte);
        link.send(end, &self.tx_buf[..chunk])?;
        self.flood_remaining = self.flood_remaining.saturating_sub(chunk as u32);
        if self.flood_remaining == 0 {
            self.cursor += 1;
        }
        Ok(PeerStep::Sent(chunk))
    }

    fn link_flip_bit(
        &mut self,
        link: &mut PacketLink,
        end: End,
        offset: u32,
        bit: u8,
    ) -> Result<PeerStep, PacketError> {
        if bit >= 8 {
            return Err(PacketError::TooLong);
        }
        if !self.tx_ready {
            let Some(n) = link.recv(end, &mut self.rx_buf) else {
                return Ok(PeerStep::Waiting);
            };
            self.last_len = n;
            self.has_rx = true;
            self.stage_last_for_tx(Some((offset, bit)));
        }
        self.link_flush_tx(link, end)
    }

    fn link_replay_last(
        &mut self,
        link: &mut PacketLink,
        end: End,
    ) -> Result<PeerStep, PacketError> {
        if !self.tx_ready {
            if !self.has_rx {
                let Some(n) = link.recv(end, &mut self.rx_buf) else {
                    return Ok(PeerStep::Waiting);
                };
                self.last_len = n;
                self.has_rx = true;
            }
            self.stage_last_for_tx(None);
        }
        self.link_flush_tx(link, end)
    }
}
