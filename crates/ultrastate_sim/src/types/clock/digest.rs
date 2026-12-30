// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Timed and untimed digesting for [`Clock`].

use super::Clock;
use crate::{Digest, Digester};

impl Clock {
    /// Digests the full clock state, including `global_now_ns`.
    pub fn digest_timed(&self, d: &mut Digester) {
        d.add(&self.global_now_ns);
        self.digest_untimed(d);
    }

    /// Digests clock configuration and jump offsets while omitting
    /// `global_now_ns` so states differing only in elapsed idle ticks merge.
    pub fn digest_untimed(&self, d: &mut Digester) {
        d.add(&self.drift_ppm);
        d.add(&self.mono_base_ns);
        d.add(&self.wall_base_ns);
        d.add(&self.wall_offset_ns);
    }
}

impl Digest for Clock {
    fn digest(&self, d: &mut Digester) {
        self.digest_timed(d);
    }
}
