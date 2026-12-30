// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Timed and untimed digesting for [`Cluster`].

use super::Cluster;
use crate::{Digest, Digester};
use std::hash::Hasher;

impl Cluster {
    /// Digests the full cluster state, including `global_now_ns` and each
    /// machine's elapsed clock time.
    pub fn digest_timed(&self, d: &mut Digester) {
        d.add(&self.global_now_ns);
        self.digest_common(d, true);
    }

    /// Digests the cluster state while omitting `global_now_ns` ticks from the
    /// cluster and every machine clock.
    pub fn digest_untimed(&self, d: &mut Digester) {
        self.digest_common(d, false);
    }

    fn digest_common(&self, d: &mut Digester, timed: bool) {
        d.write_u32(self.config.machines());
        d.write_usize(self.machines.len());
        for (i, machine) in self.machines.iter().enumerate() {
            d.add(&self.allocated[i]);
            if self.allocated[i] {
                if timed {
                    machine.digest_timed(d);
                } else {
                    machine.digest_untimed(d);
                }
            }
        }
        self.sockets.digest(d);
    }
}

impl Digest for Cluster {
    fn digest(&self, d: &mut Digester) {
        self.digest_timed(d);
    }
}
