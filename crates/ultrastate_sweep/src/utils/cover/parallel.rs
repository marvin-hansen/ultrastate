// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Sharded multi-threaded covering search using `std::thread::scope`.
//!
//! Initial states are collected via `model.init_states()` on the calling thread before spawning
//! workers, so a panic in `init_states` unwinds directly (matching `Checker`'s `Run::new`).
//! Panics inside worker threads are caught and returned as [`SweepError::Panicked`].

use super::shard::{Reached, Shard};
use super::worker::run_worker;
use super::{property_slots, replay_violations};
use crate::utils::end::End;
use crate::utils::panic_message::panic_message;
use crate::utils::plan::Representation;
use crate::utils::trail::Trail;
use crate::{Bound, Covering, CoveringReport, Property, Receipt, SweepError};
use ahash::RandomState;
use std::fmt;
use std::hash::Hash;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Condvar, Mutex, OnceLock, PoisonError};
use std::time::{Duration, Instant};

pub(super) const BATCH_SIZE: usize = 64;
pub(super) const FLUSH_MASK: usize = 255;
pub(super) const TIMEOUT_MASK: usize = 63;

type Inbox<S, C> = Mutex<Vec<Reached<S, C>>>;

struct Coord {
    active: usize,
    has_mail: Vec<bool>,
    end: End,
}

pub(super) struct Shared<'m, M: Covering> {
    pub(super) model: &'m M,
    pub(super) symmetry: Option<Representation<M::State>>,
    pub(super) properties: &'m [Property<M>],
    pub(super) slot_of: Vec<usize>,
    max_states: Option<usize>,
    pub(super) timeout: Option<Duration>,
    pub(super) start: Instant,
    hasher: RandomState,
    pub(super) worker_count: usize,
    inboxes: Vec<Inbox<M::State, M::Control>>,
    coord: Mutex<Coord>,
    wake: Condvar,
    visited: AtomicUsize,
    pub(super) violated: Vec<OnceLock<Trail>>,
    pub(super) stopped: AtomicBool,
    error: Mutex<Option<SweepError>>,
}

/// Runs a covering search sharded across `threads` worker threads.
pub(crate) fn run<M>(
    model: &M,
    properties: &[Property<M>],
    preserved: &[&'static str],
    max_states: Option<usize>,
    timeout: Option<Duration>,
    symmetry: Option<Representation<M::State>>,
    threads: usize,
) -> Result<CoveringReport<M::State, M::Action>, SweepError>
where
    M: Covering + Sync,
    M::State: Clone + fmt::Debug + Send,
    M::Action: Clone,
    M::Control: Send,
{
    let shared = Shared::new(model, properties, max_states, timeout, symmetry, threads);
    seed_initial_states(&shared);
    let shards = std::thread::scope(|scope| {
        let handles: Vec<_> = (0..threads)
            .map(|id| {
                let shared_ref = &shared;
                scope.spawn(move || run_worker(id, shared_ref))
            })
            .collect();
        let mut collected = Vec::with_capacity(handles.len());
        for handle in handles {
            match handle.join() {
                Ok(shard) => collected.push(shard),
                Err(payload) => shared.record_error(SweepError::Panicked {
                    message: panic_message(payload.as_ref()),
                }),
            }
        }
        collected
    });
    finish(&shared, shards, preserved)
}

impl<'m, M: Covering> Shared<'m, M> {
    fn new(
        model: &'m M,
        properties: &'m [Property<M>],
        max_states: Option<usize>,
        timeout: Option<Duration>,
        symmetry: Option<Representation<M::State>>,
        worker_count: usize,
    ) -> Self {
        let inboxes = (0..worker_count).map(|_| Mutex::new(Vec::new())).collect();
        let violated = (0..properties.len()).map(|_| OnceLock::new()).collect();
        let slot_of = property_slots(properties);
        Self {
            model,
            symmetry,
            properties,
            slot_of,
            max_states,
            timeout,
            start: Instant::now(),
            hasher: RandomState::with_seeds(1, 2, 3, 4),
            worker_count,
            inboxes,
            coord: Mutex::new(Coord {
                active: worker_count,
                has_mail: vec![false; worker_count],
                end: End::Open,
            }),
            wake: Condvar::new(),
            visited: AtomicUsize::new(0),
            violated,
            stopped: AtomicBool::new(false),
            error: Mutex::new(None),
        }
    }

    pub(super) fn shard_of(&self, control: &M::Control) -> usize
    where
        M::Control: Hash,
    {
        (self.hasher.hash_one(control) as usize) % self.worker_count
    }

    pub(super) fn admit_global(&self) -> Option<usize> {
        let Some(max) = self.max_states else {
            return Some(self.visited.fetch_add(1, Ordering::Relaxed));
        };
        let mut visited = self.visited.load(Ordering::Relaxed);
        while visited < max {
            let result = self.visited.compare_exchange_weak(
                visited,
                visited + 1,
                Ordering::Relaxed,
                Ordering::Relaxed,
            );
            match result {
                Ok(prev) => return Some(prev),
                Err(now) => visited = now,
            }
        }
        self.stop(Bound::States(max));
        None
    }

    pub(super) fn flush_target(
        &self,
        target: usize,
        batch: &mut Vec<Reached<M::State, M::Control>>,
    ) {
        if batch.is_empty() {
            return;
        }
        let mut inbox = self.inboxes[target]
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        inbox.append(batch);
        drop(inbox);
        let mut coord = self.coord.lock().unwrap_or_else(PoisonError::into_inner);
        if !coord.has_mail[target] {
            coord.has_mail[target] = true;
            self.wake.notify_all();
        }
    }

    /// Drains the next inbound batch for `id` into `out`, returning `false` once the search
    /// completes or stops.
    pub(super) fn take_mail(
        &self,
        id: usize,
        out: &mut Vec<Reached<M::State, M::Control>>,
    ) -> bool {
        let mut coord = self.coord.lock().unwrap_or_else(PoisonError::into_inner);
        if coord.end != End::Open {
            return false;
        }
        if coord.has_mail[id] {
            coord.has_mail[id] = false;
            drop(coord);
            self.drain_inbox(id, out);
            return true;
        }
        coord.active = coord.active.saturating_sub(1);
        loop {
            if coord.end != End::Open {
                return false;
            }
            if coord.has_mail[id] {
                coord.has_mail[id] = false;
                coord.active += 1;
                drop(coord);
                self.drain_inbox(id, out);
                return true;
            }
            if coord.active == 0 && !coord.has_mail.iter().any(|&mail| mail) {
                coord.end = End::Complete;
                self.stopped.store(true, Ordering::Release);
                self.wake.notify_all();
                return false;
            }
            coord = self
                .wake
                .wait(coord)
                .unwrap_or_else(PoisonError::into_inner);
        }
    }

    fn drain_inbox(&self, id: usize, out: &mut Vec<Reached<M::State, M::Control>>) {
        let mut inbox = self.inboxes[id]
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        if out.is_empty() {
            std::mem::swap(out, &mut *inbox);
        } else {
            out.append(&mut *inbox);
        }
    }

    pub(super) fn stop(&self, bound: Bound) {
        let mut coord = self.coord.lock().unwrap_or_else(PoisonError::into_inner);
        coord.end = coord.end.stopped_at(bound);
        self.stopped.store(true, Ordering::Release);
        self.wake.notify_all();
    }

    pub(super) fn abort(&self) {
        let mut coord = self.coord.lock().unwrap_or_else(PoisonError::into_inner);
        coord.end = End::Aborted;
        self.stopped.store(true, Ordering::Release);
        self.wake.notify_all();
    }

    pub(super) fn record_error(&self, error: SweepError) {
        let mut slot = self.error.lock().unwrap_or_else(PoisonError::into_inner);
        if slot.is_none() {
            *slot = Some(error);
        }
        drop(slot);
        self.abort();
    }
}

fn seed_initial_states<M: Covering>(shared: &Shared<'_, M>) {
    let mut batches: Vec<Vec<Reached<M::State, M::Control>>> =
        (0..shared.worker_count).map(|_| Vec::new()).collect();
    for (index, mut state) in shared.model.init_states().into_iter().enumerate() {
        if !shared.model.within_boundary(&state) {
            continue;
        }
        if let Some(rep) = shared.symmetry {
            state = rep(&state);
        }
        let control = shared.model.control(&state);
        let target = shared.shard_of(&control);
        batches[target].push(Reached {
            state,
            control,
            depth: 0,
            trail: Trail::root(index),
        });
    }
    for (target, mut batch) in batches.into_iter().enumerate() {
        shared.flush_target(target, &mut batch);
    }
}

fn finish<M>(
    shared: &Shared<'_, M>,
    shards: Vec<Shard<M::State, M::Control>>,
    preserved: &[&'static str],
) -> Result<CoveringReport<M::State, M::Action>, SweepError>
where
    M: Covering,
    M::State: Clone,
    M::Action: Clone,
{
    if let Some(error) = shared
        .error
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .take()
    {
        return Err(error);
    }
    let elapsed = shared.start.elapsed();
    let visited = shared.visited.load(Ordering::Relaxed);
    let events = shards.iter().map(|s| s.events).sum();
    let steps = shards.iter().map(|s| s.steps).sum();
    let depth = shards.iter().map(|s| s.depth).max().unwrap_or(0);
    let receipt = Receipt::new(visited, events, steps, depth, elapsed);

    let end = shared
        .coord
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .end;
    match end {
        End::Stopped(bound) => return Err(SweepError::Bounded { bound, receipt }),
        End::Complete => {}
        End::Open | End::Aborted => {
            return Err(SweepError::Panicked {
                message: "parallel covering search ended unexpectedly".to_owned(),
            });
        }
    }

    let expanded = shards.iter().map(|s| s.expanded).sum();
    let controls = shards.iter().map(Shard::non_empty_controls).sum();
    let kept: Vec<M::State> = shards.into_iter().flat_map(Shard::into_kept).collect();

    let mut violated = Vec::new();
    let mut open = Vec::new();
    for (index, property) in shared.properties.iter().enumerate() {
        if shared.slot_of[index] != index {
            continue;
        }
        if let Some(trail) = shared.violated[index].get() {
            violated.push((property.name(), trail.clone()));
        } else {
            open.push(property.name());
        }
    }
    let unviolated = open.into_iter().partition(|name| preserved.contains(name));
    let violations = replay_violations(shared.model, &violated, shared.symmetry)?;
    Ok(CoveringReport::new(
        kept,
        receipt,
        expanded,
        controls,
        shared.symmetry,
        unviolated,
        violations,
    ))
}
