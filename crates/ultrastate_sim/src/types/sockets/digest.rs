// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from longshore's simulator (`longshore_sim`), Apache-2.0;
// see NOTICE.

//! Canonical, history-free digest for [`Sockets`].
//!
//! Digests fault rates, waiting placed faults, path limit, socket states and
//! unread receive bytes (independent of raw ring `rx_head`), relative
//! packet-boundary marks and `end_sends` flags, and canonically sorted routes
//! and cuts. Leaves out diagnostic counters, route connect counts, and
//! diagnostic packet-length logs.

use super::Sockets;
use crate::{Digest, Digester};
use std::hash::Hasher;

impl Digest for Sockets {
    fn digest(&self, d: &mut Digester) {
        d.add(&self.faults);
        for (op, fault) in self.placed.waiting() {
            d.add(&(op, fault));
        }
        d.write_u64(u64::MAX);
        d.write_u32(self.path_limit);
        for (idx, sock) in self.socks.iter().enumerate() {
            d.add(&sock.state);
            d.add(&sock.addr);
            d.add(&sock.peer);
            d.write_usize(sock.rx_len);
            let base = idx * self.rx_buf_bytes;
            let head = sock.rx_head;
            for k in 0..sock.rx_len {
                d.write_u8(self.rx_buf[base + (head + k) % self.rx_buf_bytes]);
            }
            d.add(&sock.accepted_from);
            d.add(&sock.reuse_port);
            d.add(&sock.peer_closed);
            d.add(&sock.peer_wr_shut);
            d.add(&sock.wr_shut);
            d.add(&sock.rd_shut);
            d.add(&sock.reset);
            d.add(&sock.has_peer);
            d.add(&sock.segment);
        }
        self.marks.digest(|s| self.socks[s].rx_len, d);
        for r in self.routes.active() {
            d.add(&(r.addr, r.listener, r.segment));
        }
        d.write_u64(u64::MAX);
        for c in self.cuts.active() {
            d.add(&(c.start, c.end, c.addr, c.peer_range, c.silent));
        }
        d.write_u64(u64::MAX);
    }
}
