// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

/// How a history variable or cluster guarantees stuttering invariance (`r.node = nodes[p] => h' = h`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stuttering {
    /// Syntactically guaranteed: `r.node = nodes[p]` implies `h' = h`.
    Always,
    /// The update reads neither `net`, the action's event parameter, nor `r.out`; soundness relies
    /// on the runtime `is_still` check on every kept state.
    Checked,
}
