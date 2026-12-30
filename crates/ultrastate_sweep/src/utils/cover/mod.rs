// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The covering search: single-threaded and sharded multi-threaded execution.

pub(crate) mod parallel;
mod shard;
mod worker;

use self::shard::{AdmitStop, Reached, Shard};
use crate::utils::plan::Representation;
use crate::utils::trail::Trail;
use crate::{Bound, Covering, CoveringReport, Model, Path, Property, Receipt, SweepError};
use std::fmt;
use std::time::{Duration, Instant};

/// A single-threaded covering search of `model` under way.
pub(crate) struct Cover<'m, M: Covering> {
    model: &'m M,
    max_states: Option<usize>,
    timeout: Option<Duration>,
    symmetry: Option<Representation<M::State>>,
    start: Instant,
    shard: Shard<M::State, M::Control>,
    properties: Vec<Property<M>>,
    /// Index of the first property sharing each property's name.
    slot_of: Vec<usize>,
    /// First violation trail recorded at each unique property slot.
    violated: Vec<Option<Trail>>,
    visited: usize,
}

impl<'m, M: Covering> Cover<'m, M>
where
    M::State: Clone + fmt::Debug,
    M::Action: Clone,
{
    /// A search of `model` for violations of `properties`, within the bounds given.
    pub(crate) fn new(
        model: &'m M,
        properties: Vec<Property<M>>,
        max_states: Option<usize>,
        timeout: Option<Duration>,
        symmetry: Option<Representation<M::State>>,
    ) -> Self {
        let slot_of = property_slots(&properties);
        let violated = vec![None; properties.len()];
        Self {
            model,
            max_states,
            timeout,
            symmetry,
            start: Instant::now(),
            shard: Shard::new(),
            properties,
            slot_of,
            violated,
            visited: 0,
        }
    }

    /// Runs to the end; the properties `preserved` names are reported as covered.
    pub(crate) fn run(
        mut self,
        preserved: &[&'static str],
    ) -> Result<CoveringReport<M::State, M::Action>, SweepError> {
        for (index, mut state) in self.model.init_states().into_iter().enumerate() {
            if !self.model.within_boundary(&state) {
                continue;
            }
            if let Some(rep) = self.symmetry {
                state = rep(&state);
            }
            let control = self.model.control(&state);
            let reached = Reached {
                state,
                control,
                depth: 0,
                trail: Trail::root(index),
            };
            self.admit(reached)?;
        }
        let mut actions = Vec::new();
        let mut batch = Vec::new();
        while let Some(next) = self.shard.pop_live() {
            if let Some(timeout) = self.timeout {
                if self.start.elapsed() >= timeout {
                    return Err(self.bounded(Bound::Time(timeout)));
                }
            }
            self.shard
                .expand_next(self.model, self.symmetry, &next, &mut actions, &mut batch);
            for reached in batch.drain(..) {
                self.admit(reached)?;
            }
        }
        self.report(preserved)
    }

    fn admit(&mut self, reached: Reached<M::State, M::Control>) -> Result<(), SweepError> {
        let max_states = self.max_states;
        let visited = &mut self.visited;
        let properties = &self.properties;
        let slot_of = &self.slot_of;
        let violated = &mut self.violated;
        let model = self.model;
        let result = self.shard.admit(
            model,
            reached,
            || {
                if max_states.is_some_and(|most| *visited >= most) {
                    return None;
                }
                let visit = *visited;
                *visited += 1;
                Some(visit)
            },
            |state, trail| {
                for (index, property) in properties.iter().enumerate() {
                    let slot = slot_of[index];
                    if violated[slot].is_none() && !property.holds(model, state) {
                        violated[slot] = Some(trail.clone());
                    }
                }
            },
        );
        match result {
            Ok(()) => Ok(()),
            Err(AdmitStop::NotStill(state)) => Err(SweepError::NotStill { state }),
            Err(AdmitStop::Bounded) => {
                let bound = Bound::States(max_states.unwrap_or(self.visited));
                Err(self.bounded(bound))
            }
        }
    }

    fn receipt(&self) -> Receipt {
        Receipt::new(
            self.visited,
            self.shard.events,
            self.shard.steps,
            self.shard.depth,
            self.start.elapsed(),
        )
    }

    fn bounded(&self, bound: Bound) -> SweepError {
        SweepError::Bounded {
            bound,
            receipt: self.receipt(),
        }
    }

    fn report(
        self,
        preserved: &[&'static str],
    ) -> Result<CoveringReport<M::State, M::Action>, SweepError> {
        let receipt = self.receipt();
        let mut violated = Vec::new();
        let mut open = Vec::new();
        for (index, property) in self.properties.iter().enumerate() {
            if self.slot_of[index] != index {
                continue;
            }
            if let Some(trail) = &self.violated[index] {
                violated.push((property.name(), trail.clone()));
            } else {
                open.push(property.name());
            }
        }
        let unviolated = open.into_iter().partition(|name| preserved.contains(name));
        let violations = replay_violations(self.model, &violated, self.symmetry)?;
        let controls = self.shard.non_empty_controls();
        let expanded = self.shard.expanded;
        let kept = self.shard.into_kept();
        Ok(CoveringReport::new(
            kept,
            receipt,
            expanded,
            controls,
            self.symmetry,
            unviolated,
            violations,
        ))
    }
}

/// Maps each property index to the index of the first property with the same name.
pub(super) fn property_slots<M: Model>(properties: &[Property<M>]) -> Vec<usize> {
    properties
        .iter()
        .map(|p| {
            properties
                .iter()
                .position(|q| q.name() == p.name())
                .unwrap_or(0)
        })
        .collect()
}

type Violations<S, A> = Vec<(&'static str, Path<S, A>)>;

/// Replays each recorded violation trail into a [`Path`], honoring symmetry when enabled.
pub(super) fn replay_violations<M: Covering>(
    model: &M,
    violated: &[(&'static str, Trail)],
    symmetry: Option<Representation<M::State>>,
) -> Result<Violations<M::State, M::Action>, SweepError>
where
    M::State: Clone,
    M::Action: Clone,
{
    violated
        .iter()
        .map(|(name, trail)| {
            let path = Path::from_action_indices_with_symmetry(model, &trail.indices(), symmetry)?;
            Ok((*name, path))
        })
        .collect()
}
