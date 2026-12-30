// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Canonical slot-index-free digesting and ordering for [`IoQueue`].

use super::slot::SlotKind;
use super::IoQueue;
use crate::{Digest, Digester};
use std::hash::Hasher;

impl IoQueue {
    /// Writes the queue fault rates, pending count, next submission ID, and
    /// every pending operation in canonical ascending hash order including its
    /// [`OpId`](crate::OpId), for worlds with waiting placed faults keyed on
    /// operation IDs.
    pub fn digest_with_op_ids(&self, d: &mut Digester) {
        self.digest_header(d);
        d.write_u64(self.next_op_id);
        let mut prev: Option<(u128, u64)> = None;
        loop {
            let mut next: Option<(u128, u64)> = None;
            for (i, slot) in self.slots.iter().enumerate() {
                if !slot.active {
                    continue;
                }
                let key = (self.slot_digest(i), slot.op_id);
                if prev.is_some_and(|p| key <= p) {
                    continue;
                }
                if next.is_none_or(|best| key < best) {
                    next = Some(key);
                }
            }
            let Some((h, op_id)) = next else {
                break;
            };
            d.add(&h);
            d.write_u64(op_id);
            prev = Some((h, op_id));
        }
    }

    pub(super) fn fill_canonical_order(&mut self) -> usize {
        let mut n = 0usize;
        for (i, slot) in self.slots.iter().enumerate() {
            if slot.active {
                self.order_buf[n] = i;
                n += 1;
            }
        }
        // Insertion sort keeps zero allocations and breaks hash ties by op_id
        // so ordering never depends on physical slot reuse.
        for i in 1..n {
            let idx = self.order_buf[i];
            let key = (self.slot_digest(idx), self.slots[idx].op_id);
            let mut j = i;
            while j > 0 {
                let prev_idx = self.order_buf[j - 1];
                let prev_key = (self.slot_digest(prev_idx), self.slots[prev_idx].op_id);
                if prev_key <= key {
                    break;
                }
                self.order_buf[j] = prev_idx;
                j -= 1;
            }
            self.order_buf[j] = idx;
        }
        n
    }

    fn digest_header(&self, d: &mut Digester) {
        d.write_u32(self.delay_rate);
        d.write_u32(self.reorder_rate);
        d.write_usize(self.active_count);
    }

    pub(super) fn slot_digest(&self, slot_idx: usize) -> u128 {
        let slot = self.slots[slot_idx];
        let bytes = &self.arena[slot.arena_off..slot.arena_off + slot.arena_len];
        let mut d = Digester::new();
        let g_base = slot_idx * self.config.max_gather_pieces() as usize;
        let lens = &self.gather_lens[g_base..];
        if !digest_file_kind(&mut d, slot.kind, bytes, lens) {
            digest_ns_and_net_kind(&mut d, slot.kind, bytes);
        }
        d.digest()
    }
}

fn digest_file_kind(d: &mut Digester, kind: SlotKind, bytes: &[u8], gather_lens: &[usize]) -> bool {
    match kind {
        SlotKind::Open { handle, flags } => {
            d.write_u8(0);
            d.write_u32(handle);
            d.add(&flags);
            d.add(&bytes);
        }
        SlotKind::Close { handle } => {
            d.write_u8(1);
            d.write_u32(handle);
        }
        SlotKind::Read { handle, at, len } => {
            d.write_u8(2);
            d.write_u32(handle);
            d.write_u64(at);
            d.write_usize(len);
        }
        SlotKind::Write { handle, at } => {
            d.write_u8(3);
            d.write_u32(handle);
            d.write_u64(at);
            d.add(&bytes);
        }
        SlotKind::WriteGather { handle, at, pieces } => {
            d.write_u8(4);
            d.write_u32(handle);
            d.write_u64(at);
            d.write_u32(pieces);
            for &len in &gather_lens[..pieces as usize] {
                d.write_usize(len);
            }
            d.add(&bytes);
        }
        SlotKind::Sync { handle } => {
            d.write_u8(5);
            d.write_u32(handle);
        }
        SlotKind::Datasync { handle } => {
            d.write_u8(6);
            d.write_u32(handle);
        }
        SlotKind::Reserve { .. }
        | SlotKind::Punch { .. }
        | SlotKind::Rename { .. }
        | SlotKind::Remove
        | SlotKind::MakeDir
        | SlotKind::Truncate { .. }
        | SlotKind::Send { .. }
        | SlotKind::Recv { .. }
        | SlotKind::UdpSend { .. }
        | SlotKind::UdpRecv { .. }
        | SlotKind::CloseSock { .. } => return false,
    }
    true
}

fn digest_ns_and_net_kind(d: &mut Digester, kind: SlotKind, bytes: &[u8]) {
    match kind {
        SlotKind::Reserve {
            handle,
            at,
            len,
            keep_size,
        } => {
            d.write_u8(7);
            d.write_u32(handle);
            d.write_u64(at);
            d.write_u64(len);
            d.add(&keep_size);
        }
        SlotKind::Punch { handle, at, len } => {
            d.write_u8(8);
            d.write_u32(handle);
            d.write_u64(at);
            d.write_u64(len);
        }
        SlotKind::Rename { from_len } => {
            d.write_u8(9);
            d.write_usize(from_len);
            d.add(&bytes);
        }
        SlotKind::Remove => {
            d.write_u8(10);
            d.add(&bytes);
        }
        SlotKind::MakeDir => {
            d.write_u8(11);
            d.add(&bytes);
        }
        SlotKind::Truncate { handle } => {
            d.write_u8(12);
            d.write_u32(handle);
        }
        SlotKind::Send { sock } => {
            d.write_u8(13);
            d.write_u32(sock);
            d.add(&bytes);
        }
        SlotKind::Recv { sock, len } => {
            d.write_u8(14);
            d.write_u32(sock);
            d.write_usize(len);
        }
        SlotKind::UdpSend { sock } => {
            d.write_u8(15);
            d.write_u32(sock);
            d.add(&bytes);
        }
        SlotKind::UdpRecv { sock, len } => {
            d.write_u8(16);
            d.write_u32(sock);
            d.write_usize(len);
        }
        SlotKind::CloseSock { sock } => {
            d.write_u8(17);
            d.write_u32(sock);
        }
        SlotKind::Open { .. }
        | SlotKind::Close { .. }
        | SlotKind::Read { .. }
        | SlotKind::Write { .. }
        | SlotKind::WriteGather { .. }
        | SlotKind::Sync { .. }
        | SlotKind::Datasync { .. } => {}
    }
}

impl Digest for IoQueue {
    fn digest(&self, d: &mut Digester) {
        self.digest_header(d);
        let mut prev: Option<u128> = None;
        loop {
            let mut next: Option<u128> = None;
            let mut mult = 0usize;
            for (i, slot) in self.slots.iter().enumerate() {
                if !slot.active {
                    continue;
                }
                let h = self.slot_digest(i);
                if prev.is_some_and(|p| h <= p) {
                    continue;
                }
                match next {
                    None => {
                        next = Some(h);
                        mult = 1;
                    }
                    Some(best) if h < best => {
                        next = Some(h);
                        mult = 1;
                    }
                    Some(best) if h == best => {
                        mult += 1;
                    }
                    Some(_) => {}
                }
            }
            let Some(h) = next else {
                break;
            };
            d.add(&h);
            d.write_usize(mult);
            prev = Some(h);
        }
    }
}
