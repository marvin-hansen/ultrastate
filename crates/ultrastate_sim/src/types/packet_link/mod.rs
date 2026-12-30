// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from longshore's simulator (`longshore_sim`), Apache-2.0;
// see NOTICE.

//! A simulated link carrying whole packets between two ends.

mod digest;
mod flight;
mod ring;

use crate::{Chooser, End, Fault, Kind, PacketCounts, PacketError, PacketFaults, PacketSizes};
use flight::Packet;
use ring::Ring;

/// Initial FNV-1a value matching Longshore's trace hash.
const TRACE_START: u64 = 0xcbf2_9ce4_8422_2325;
/// FNV-1a prime matching Longshore's trace hash.
const TRACE_PRIME: u64 = 0x0000_0100_0000_01b3;

fn fold(trace: &mut u64, parts: &[u64]) {
    for part in parts {
        *trace = (*trace ^ part).wrapping_mul(TRACE_PRIME);
    }
}

/// A link between two ends with seeded or scripted loss, duplication, delay,
/// and reordering. Memory and queues are allocated once at construction.
///
/// Every slot is in exactly one place: free, queued at its sender, in flight
/// with a due timestamp, or delivered in its receiver's queue.
pub struct PacketLink {
    faults: PacketFaults,
    sizes: PacketSizes,
    rng: Chooser,
    bytes: Box<[u8]>,
    packets: Box<[Packet]>,
    free: Box<[u32]>,
    free_len: usize,
    tx: [Ring; 2],
    rx: [Ring; 2],
    flight: Box<[u32]>,
    flight_len: usize,
    next_order: u64,
    next_number: u64,
    counts: PacketCounts,
    trace: u64,
}

impl PacketLink {
    /// A link of `sizes` whose faults come from `seed`. Allocates once.
    #[must_use]
    pub fn new(seed: u64, faults: PacketFaults, sizes: PacketSizes) -> Self {
        Self::with_chooser(Chooser::seeded(seed), faults, sizes)
    }

    /// A link of `sizes` whose faults come from `chooser`, seeded or scripted.
    /// Allocates once.
    #[must_use]
    pub fn with_chooser(chooser: Chooser, faults: PacketFaults, sizes: PacketSizes) -> Self {
        let (slots, queue, packet_max) = (sizes.slots(), sizes.queue(), sizes.packet_max());
        Self {
            faults,
            sizes,
            rng: chooser,
            bytes: vec![0; slots as usize * packet_max as usize].into_boxed_slice(),
            packets: vec![Packet::IDLE; slots as usize].into_boxed_slice(),
            free: (0..slots).rev().collect(),
            free_len: slots as usize,
            tx: [Ring::new(queue), Ring::new(queue)],
            rx: [Ring::new(queue), Ring::new(queue)],
            flight: vec![0; slots as usize].into_boxed_slice(),
            flight_len: 0,
            next_order: 0,
            next_number: 0,
            counts: PacketCounts::default(),
            trace: TRACE_START,
        }
    }

    /// The chooser driving this link.
    #[must_use]
    pub const fn chooser(&self) -> &Chooser {
        &self.rng
    }

    /// The chooser driving this link, mutably.
    pub const fn chooser_mut(&mut self) -> &mut Chooser {
        &mut self.rng
    }

    fn memory(&mut self, slot: u32) -> &mut [u8] {
        let size = self.sizes.packet_max() as usize;
        let at = slot as usize * size;
        &mut self.bytes[at..at + size]
    }

    fn take_slot(&mut self) -> Option<u32> {
        let top = self.free_len.checked_sub(1)?;
        self.free_len = top;
        Some(self.free[top])
    }

    fn free_slot(&mut self, slot: u32) {
        self.free[self.free_len] = slot;
        self.free_len += 1;
    }

    fn note(&mut self, what: u64, slot: u32, at: u64) {
        let p = self.packets[slot as usize];
        let parts = [what, p.number, u64::from(p.len), p.to.index() as u64, at];
        fold(&mut self.trace, &parts);
    }

    /// Queue `bytes` as a packet from `from` to the other end.
    ///
    /// # Errors
    ///
    /// [`PacketError::TooLong`] if `bytes` exceeds
    /// [`PacketSizes::packet_max`], or [`PacketError::Full`] if the sender's
    /// queue or the shared slot pool is full.
    pub fn send(&mut self, from: End, bytes: &[u8]) -> Result<(), PacketError> {
        if bytes.len() > self.sizes.packet_max() as usize {
            return Err(PacketError::TooLong);
        }
        if self.tx[from.index()].is_full() {
            return Err(PacketError::Full);
        }
        let slot = self.take_slot().ok_or(PacketError::Full)?;
        self.memory(slot)[..bytes.len()].copy_from_slice(bytes);
        let packet = &mut self.packets[slot as usize];
        (packet.len, packet.to) = (bytes.len() as u32, from.other());
        packet.number = self.next_number;
        self.next_number += 1;
        self.tx[from.index()].push(slot);
        self.counts.sent += 1;
        Ok(())
    }

    fn launch(&mut self, slot: u32, now: u64) {
        let mut due = now.saturating_add(self.sizes.latency_ns());
        if self.rng.chance(Fault::DELAY, self.faults.delay()) {
            let longest = self.faults.delay_max_ns().saturating_add(1);
            due = due.saturating_add(self.rng.below(Kind::Size, longest));
            self.counts.delayed += 1;
        }
        if self.rng.chance(Fault::REORDER, self.faults.reorder()) {
            due = due.saturating_add(self.sizes.reorder_ns());
            self.counts.held_back += 1;
        }
        let packet = &mut self.packets[slot as usize];
        (packet.due, packet.order) = (due, self.next_order);
        self.next_order += 1;
        self.flight_push(slot);
    }

    fn depart(&mut self, from: End, now: u64) {
        while let Some(slot) = self.tx[from.index()].pop() {
            if self.rng.chance(Fault::LOSS, self.faults.loss()) {
                self.counts.lost += 1;
                self.note(1, slot, now);
                self.free_slot(slot);
                continue;
            }
            self.launch(slot, now);
            if !self.rng.chance(Fault::DUPLICATE, self.faults.duplicate()) {
                continue;
            }
            // A duplicate that finds no free slot is not made.
            let Some(twin) = self.take_slot() else {
                continue;
            };
            let size = self.sizes.packet_max() as usize;
            let len = self.packets[slot as usize].len as usize;
            let (from_at, to_at) = (slot as usize * size, twin as usize * size);
            self.bytes.copy_within(from_at..from_at + len, to_at);
            self.packets[twin as usize] = self.packets[slot as usize];
            self.launch(twin, now);
            self.counts.duplicated += 1;
        }
    }

    /// Move packets on at time `now`: queued packets depart, and due packets
    /// enter their receiver's queue (or are dropped as overruns if full).
    pub fn turn(&mut self, now: u64) {
        self.depart(End::A, now);
        self.depart(End::B, now);
        while let Some(slot) = self.flight_pop(now) {
            let to = self.packets[slot as usize].to.index();
            if self.rx[to].is_full() {
                self.counts.overrun += 1;
                self.note(2, slot, now);
                self.free_slot(slot);
            } else {
                self.note(3, slot, now);
                self.rx[to].push(slot);
            }
        }
    }

    /// Length of the oldest packet delivered to `at`.
    #[must_use]
    pub fn next_len(&self, at: End) -> Option<usize> {
        let slot = self.rx[at.index()].front()?;
        Some(self.packets[slot as usize].len as usize)
    }

    /// Copies the oldest packet delivered to `at` into `into` and returns its
    /// length, or `None` if none waits or `into` is too short (leaving the
    /// packet queued whole).
    pub fn recv(&mut self, at: End, into: &mut [u8]) -> Option<usize> {
        let len = self.next_len(at).filter(|len| *len <= into.len())?;
        let slot = self.rx[at.index()].pop()?;
        into[..len].copy_from_slice(&self.memory(slot)[..len]);
        self.free_slot(slot);
        self.counts.received += 1;
        Some(len)
    }

    /// Earliest time at which [`turn`](Self::turn) has work to do, never
    /// earlier than `now`.
    #[must_use]
    pub fn next_due(&self, now: u64) -> Option<u64> {
        if self.tx[0].len() + self.tx[1].len() > 0 {
            return Some(now);
        }
        let first = self.flight[..self.flight_len].first()?;
        Some(self.key(*first).0.max(now))
    }

    /// Counters and current slot placement.
    #[must_use]
    pub const fn counts(&self) -> PacketCounts {
        let mut counts = self.counts;
        counts.free = self.free_len as u32;
        counts.queued = (self.tx[0].len() + self.tx[1].len()) as u32;
        counts.in_flight = self.flight_len as u32;
        counts.delivered = (self.rx[0].len() + self.rx[1].len()) as u32;
        counts
    }

    /// Hash of every packet lost, dropped, and delivered so far, with its time.
    #[must_use]
    pub const fn trace_hash(&self) -> u64 {
        self.trace
    }
}
