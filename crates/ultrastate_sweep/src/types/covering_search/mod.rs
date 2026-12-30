// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The settings of a search that leaves covered states out.

mod covering_search_run;

use crate::utils::plan::Representation;
use crate::{Covering, Representative};
use std::time::Duration;

/// A search of a [`Covering`] model that keeps, of the states of equal control, only those that no
/// other kept state covers.
///
/// It serves a model too large for a full run. Under the conditions [`Covering`] states, every
/// reachable state is covered by a kept one, so a property that is preserved and holds in the kept
/// states holds in all. Every kept state is reachable, so a violation found is one of the model,
/// whatever the property.
///
/// The search expands a state of the largest [`Covering::rank`] first. With one thread it runs on
/// the calling thread; with more than one it shards controls across worker threads. It compares
/// controls whole, never by a fingerprint, so no collision drops a state. Worker panics are
/// reported as [`SweepError::Panicked`](crate::SweepError::Panicked).
#[must_use = "a search starts with run()"]
pub struct CoveringSearch<M: Covering> {
    model: M,
    max_states: Option<usize>,
    timeout: Option<Duration>,
    threads: usize,
    symmetry: Option<Representation<M::State>>,
}

impl<M: Covering> CoveringSearch<M> {
    /// A search of `model` on one thread, without bounds or symmetry.
    pub fn new(model: M) -> Self {
        Self {
            model,
            max_states: None,
            timeout: None,
            threads: 1,
            symmetry: None,
        }
    }

    /// Visits at most `states` states: those no kept state covered when they were reached, whether
    /// or not a later one did. A search with more to visit ends at
    /// [`Bound::States`](crate::Bound::States).
    pub fn max_states(mut self, states: usize) -> Self {
        self.max_states = Some(states);
        self
    }

    /// Expands no state once `timeout` has passed since the start; a search with states left then
    /// ends at [`Bound::Time`](crate::Bound::Time).
    pub fn timeout(mut self, timeout: Duration) -> Self {
        self.timeout = Some(timeout);
        self
    }

    /// Runs on `threads` worker threads, at least one. Controls are sharded across workers by
    /// hashing [`Covering::Control`].
    pub fn threads(mut self, threads: usize) -> Self {
        self.threads = threads.max(1);
        self
    }

    /// Canonicalizes every in-bounds initial state and successor with [`Representative`].
    ///
    /// See [`Covering`] for the soundness conditions required when combining symmetry with
    /// covering search.
    pub fn symmetry(self) -> Self
    where
        M::State: Representative,
    {
        self.symmetry_fn(Representative::representative)
    }

    /// Canonicalizes every in-bounds initial state and successor with `representative`.
    ///
    /// See [`Covering`] for the soundness conditions required when combining symmetry with
    /// covering search.
    pub fn symmetry_fn(mut self, representative: fn(&M::State) -> M::State) -> Self {
        self.symmetry = Some(representative);
        self
    }
}
