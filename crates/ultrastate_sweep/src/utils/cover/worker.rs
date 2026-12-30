// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Worker loop, local admission, and cross-shard successor routing for parallel covering search.

use super::parallel::{Shared, BATCH_SIZE, FLUSH_MASK, TIMEOUT_MASK};
use super::shard::{AdmitStop, Reached, Shard};
use crate::utils::panic_message::panic_message;
use crate::{Bound, Covering, SweepError};
use std::fmt;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::atomic::Ordering;

struct AbortOnPanic<'s, 'm, M: Covering> {
    shared: &'s Shared<'m, M>,
}

impl<M: Covering> Drop for AbortOnPanic<'_, '_, M> {
    fn drop(&mut self) {
        if std::thread::panicking() {
            self.shared.abort();
        }
    }
}

pub(super) fn run_worker<M>(id: usize, shared: &Shared<'_, M>) -> Shard<M::State, M::Control>
where
    M: Covering,
    M::State: fmt::Debug,
{
    let mut shard = Shard::new();
    let result = catch_unwind(AssertUnwindSafe(|| {
        let _guard = AbortOnPanic { shared };
        worker_loop(id, shared, &mut shard);
    }));
    if let Err(payload) = result {
        shared.record_error(SweepError::Panicked {
            message: panic_message(payload.as_ref()),
        });
    }
    shard
}

fn worker_loop<M>(id: usize, shared: &Shared<'_, M>, shard: &mut Shard<M::State, M::Control>)
where
    M: Covering,
    M::State: fmt::Debug,
{
    let mut local = Vec::new();
    let mut expanded_buf = Vec::new();
    let mut actions = Vec::new();
    let mut outbox: Vec<Vec<Reached<M::State, M::Control>>> =
        (0..shared.worker_count).map(|_| Vec::new()).collect();
    let mut pops: usize = 0;

    loop {
        if shared.stopped.load(Ordering::Acquire) {
            return;
        }
        if !admit_local(shared, shard, &mut local) {
            return;
        }
        if let Some(next) = shard.pop_live() {
            if pops & TIMEOUT_MASK == 0 {
                if let Some(timeout) = shared.timeout {
                    if shared.start.elapsed() >= timeout {
                        shared.stop(Bound::Time(timeout));
                        return;
                    }
                }
            }
            pops += 1;
            shard.expand_next(
                shared.model,
                shared.symmetry,
                &next,
                &mut actions,
                &mut expanded_buf,
            );
            route_successors(id, shared, &mut expanded_buf, &mut local, &mut outbox);
            if pops & FLUSH_MASK == 0 {
                flush_all(shared, &mut outbox);
            }
            continue;
        }
        flush_all(shared, &mut outbox);
        if !shared.take_mail(id, &mut local) {
            return;
        }
    }
}

fn admit_local<M>(
    shared: &Shared<'_, M>,
    shard: &mut Shard<M::State, M::Control>,
    local: &mut Vec<Reached<M::State, M::Control>>,
) -> bool
where
    M: Covering,
    M::State: fmt::Debug,
{
    for reached in local.drain(..) {
        if shared.stopped.load(Ordering::Acquire) {
            return false;
        }
        let result = shard.admit(
            shared.model,
            reached,
            || shared.admit_global(),
            |state, trail| {
                for (index, property) in shared.properties.iter().enumerate() {
                    let slot = shared.slot_of[index];
                    if shared.violated[slot].get().is_none() && !property.holds(shared.model, state)
                    {
                        shared.violated[slot].set(trail.clone()).unwrap_or(());
                    }
                }
            },
        );
        match result {
            Ok(()) => {}
            Err(AdmitStop::NotStill(state)) => {
                shared.record_error(SweepError::NotStill { state });
                return false;
            }
            Err(AdmitStop::Bounded) => return false,
        }
    }
    true
}

fn route_successors<M: Covering>(
    id: usize,
    shared: &Shared<'_, M>,
    expanded_buf: &mut Vec<Reached<M::State, M::Control>>,
    local: &mut Vec<Reached<M::State, M::Control>>,
    outbox: &mut [Vec<Reached<M::State, M::Control>>],
) {
    for reached in expanded_buf.drain(..) {
        let target = shared.shard_of(&reached.control);
        if target == id {
            local.push(reached);
        } else {
            let bucket = &mut outbox[target];
            bucket.push(reached);
            if bucket.len() >= BATCH_SIZE {
                shared.flush_target(target, bucket);
            }
        }
    }
}

fn flush_all<M: Covering>(
    shared: &Shared<'_, M>,
    outbox: &mut [Vec<Reached<M::State, M::Control>>],
) {
    for (target, bucket) in outbox.iter_mut().enumerate() {
        shared.flush_target(target, bucket);
    }
}
