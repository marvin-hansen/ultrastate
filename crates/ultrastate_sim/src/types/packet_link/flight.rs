// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from longshore's simulator (`longshore_sim`), Apache-2.0;
// see NOTICE.

//! Packet metadata and min-heap flight queue.

use super::PacketLink;
use crate::End;

/// Metadata for a packet occupying one slot.
#[derive(Clone, Copy)]
pub(super) struct Packet {
    pub(super) len: u32,
    pub(super) to: End,
    pub(super) number: u64,
    pub(super) due: u64,
    pub(super) order: u64,
}

impl Packet {
    pub(super) const IDLE: Self = Self {
        len: 0,
        to: End::A,
        number: 0,
        due: 0,
        order: 0,
    };
}

impl PacketLink {
    pub(super) fn key(&self, slot: u32) -> (u64, u64) {
        let p = &self.packets[slot as usize];
        (p.due, p.order)
    }

    pub(super) fn flight_push(&mut self, slot: u32) {
        let mut at = self.flight_len;
        self.flight[at] = slot;
        self.flight_len += 1;
        while at > 0 {
            let parent = (at - 1) / 2;
            if self.key(self.flight[parent]) <= self.key(self.flight[at]) {
                break;
            }
            self.flight.swap(parent, at);
            at = parent;
        }
    }

    pub(super) fn flight_pop(&mut self, now: u64) -> Option<u32> {
        let first = *self.flight[..self.flight_len].first()?;
        if self.key(first).0 > now {
            return None;
        }
        self.flight_len -= 1;
        self.flight[0] = self.flight[self.flight_len];
        let mut at = 0;
        loop {
            let (left, right) = (2 * at + 1, 2 * at + 2);
            let mut least = at;
            for child in [left, right] {
                let nearer = child < self.flight_len
                    && self.key(self.flight[child]) < self.key(self.flight[least]);
                if nearer {
                    least = child;
                }
            }
            if least == at {
                return Some(first);
            }
            self.flight.swap(least, at);
            at = least;
        }
    }
}
