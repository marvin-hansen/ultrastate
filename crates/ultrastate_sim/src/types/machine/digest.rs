// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Timed and untimed digesting for [`Machine`].

use super::Machine;
use crate::{Digest, Digester};

impl Machine {
    fn digest_body(&self, d: &mut Digester) {
        d.add(&self.node_id);
        d.add(&self.addr);
        d.add(&self.sock_start);
        d.add(&self.sock_end);
        d.add(&self.alive);
        self.disk.digest(d);
    }

    /// Digests the full machine state, including elapsed clock time.
    pub fn digest_timed(&self, d: &mut Digester) {
        self.digest_body(d);
        self.clock.digest_timed(d);
    }

    /// Digests the machine state while omitting `global_now_ns` ticks from its
    /// [`Clock`](crate::Clock).
    pub fn digest_untimed(&self, d: &mut Digester) {
        self.digest_body(d);
        self.clock.digest_untimed(d);
    }
}

impl Digest for Machine {
    fn digest(&self, d: &mut Digester) {
        self.digest_timed(d);
    }
}
