// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Digest implementation for [`ScriptedPeer`].

use super::ScriptedPeer;
use crate::{Digest, Digester};
use std::hash::Hasher;

impl Digest for ScriptedPeer {
    fn digest(&self, d: &mut Digester) {
        d.write_usize(self.rx_buf.len());
        d.write_usize(self.cursor);
        d.write_u32(self.flood_remaining);
        d.add(&self.closed);
        d.add(&self.has_rx);
        d.add(&self.rx_buf[..self.last_len]);
        d.add(&self.tx_ready);
        d.write_usize(self.tx_off);
        d.write_usize(self.tx_len);
        if self.tx_ready {
            d.add(&self.tx_buf[self.tx_off..self.tx_len]);
        }
        d.write_usize(self.action_len);
        for action in &self.actions[..self.action_len] {
            d.add(action);
        }
        d.add(&self.payload[..self.payload_len]);
    }
}
