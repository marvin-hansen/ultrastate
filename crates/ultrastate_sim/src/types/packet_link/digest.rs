// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from longshore's simulator (`longshore_sim`), Apache-2.0;
// see NOTICE.

//! Canonical, history-free digest for [`PacketLink`].
//!
//! Digests faults, sizes, chooser state, queued transmit packets, in-flight
//! packets in logical `(due, order)` delivery order, and delivered receive
//! packets. Leaves out `trace_hash`, lifetime counters, packet sequence
//! numbers, raw slot indices, and the free stack so equivalent logical link
//! states reached through different histories compare equal.

use super::ring::Ring;
use super::PacketLink;
use crate::{Digest, Digester};
use std::hash::Hasher;

impl PacketLink {
    fn digest_packet(&self, slot: u32, include_due: bool, d: &mut Digester) {
        let p = &self.packets[slot as usize];
        let size = self.sizes.packet_max() as usize;
        let at = slot as usize * size;
        d.write_usize(p.to.index());
        if include_due {
            d.write_u64(p.due);
        }
        d.add(&self.bytes[at..at + p.len as usize]);
    }

    fn digest_ring(&self, ring: &Ring, d: &mut Digester) {
        d.write_usize(ring.len());
        for i in 0..ring.len() {
            self.digest_packet(ring.at(i), false, d);
        }
        d.write_u64(u64::MAX);
    }

    /// Walks in-flight packets in ascending `(due, order)` without allocating.
    fn digest_flight(&self, d: &mut Digester) {
        d.write_usize(self.flight_len);
        let mut prev: Option<(u64, u64)> = None;
        for _ in 0..self.flight_len {
            let mut best: Option<((u64, u64), u32)> = None;
            for &slot in &self.flight[..self.flight_len] {
                let k = self.key(slot);
                let after_prev = prev.is_none_or(|p| k > p);
                let earlier = best.is_none_or(|(bk, _)| k < bk);
                if after_prev && earlier {
                    best = Some((k, slot));
                }
            }
            if let Some((k, slot)) = best {
                self.digest_packet(slot, true, d);
                prev = Some(k);
            }
        }
        d.write_u64(u64::MAX);
    }
}

impl Digest for PacketLink {
    fn digest(&self, d: &mut Digester) {
        d.add(&self.faults);
        d.add(&self.sizes);
        self.rng.digest(d);
        self.digest_ring(&self.tx[0], d);
        self.digest_ring(&self.tx[1], d);
        self.digest_flight(d);
        self.digest_ring(&self.rx[0], d);
        self.digest_ring(&self.rx[1], d);
    }
}
