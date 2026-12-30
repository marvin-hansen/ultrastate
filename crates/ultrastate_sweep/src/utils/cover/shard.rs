// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! A single control shard's rank-ordered antichain and frontier.

use crate::utils::plan::Representation;
use crate::utils::trail::Trail;
use crate::Covering;
use ahash::RandomState;
use std::collections::hash_map::Entry;
use std::collections::HashMap;
use std::fmt;
use std::hash::Hash;

/// A kept state stored in a shard's slab. `Control` lives once as the map key and is not
/// duplicated here.
pub(super) struct KeptEntry<State> {
    pub(super) state: State,
    visit: usize,
    rank: usize,
}

/// A frontier item pointing at a kept state's slot and visit stamp.
pub(super) struct Next {
    place: usize,
    visit: usize,
    trail: Trail,
    depth: usize,
}

/// A reached, in-bounds, canonicalized state ready for admission to its owning shard.
pub(super) struct Reached<State, Control> {
    pub(super) state: State,
    pub(super) control: Control,
    pub(super) depth: usize,
    pub(super) trail: Trail,
}

/// Why admitting a state stopped the search.
pub(super) enum AdmitStop {
    NotStill(String),
    Bounded,
}

/// One shard's exclusive covering state: slab, descending-rank control buckets, and rank-ordered
/// frontier.
pub(super) struct Shard<State, Control> {
    places: Vec<Option<KeptEntry<State>>>,
    free: Vec<usize>,
    /// Places of kept states per control, each bucket sorted by descending `rank`.
    controls: HashMap<Control, Vec<usize>, RandomState>,
    /// Frontier entries grouped by `rank`; highest rank is popped last-in, first-out.
    frontier: Vec<Vec<Next>>,
    pub(super) expanded: usize,
    pub(super) events: usize,
    pub(super) steps: usize,
    pub(super) depth: usize,
}

impl<State, Control> Shard<State, Control> {
    /// Creates an empty shard with fixed-seed control hashing.
    pub(super) fn new() -> Self {
        Self {
            places: Vec::new(),
            free: Vec::new(),
            controls: HashMap::with_hasher(RandomState::with_seeds(1, 2, 3, 4)),
            frontier: Vec::new(),
            expanded: 0,
            events: 0,
            steps: 0,
            depth: 0,
        }
    }

    /// Pops the next live frontier item from the largest non-empty rank bucket, skipping entries
    /// that were already overtaken and dropped.
    pub(super) fn pop_live(&mut self) -> Option<Next> {
        while let Some(largest) = self.frontier.last_mut() {
            if let Some(next) = largest.pop() {
                if self
                    .places
                    .get(next.place)
                    .and_then(Option::as_ref)
                    .is_some_and(|kept| kept.visit == next.visit)
                {
                    return Some(next);
                }
                continue;
            }
            drop(self.frontier.pop());
        }
        None
    }

    /// Expands `next` without cloning the state, pushing in-bounds canonical successors into `out`.
    pub(super) fn expand_next<M>(
        &mut self,
        model: &M,
        symmetry: Option<Representation<M::State>>,
        next: &Next,
        actions: &mut Vec<M::Action>,
        out: &mut Vec<Reached<M::State, M::Control>>,
    ) where
        M: Covering<State = State, Control = Control>,
    {
        let Some(kept) = self.places.get(next.place).and_then(Option::as_ref) else {
            return;
        };
        if kept.visit != next.visit {
            return;
        }
        self.expanded += 1;
        let state = &kept.state;
        actions.clear();
        model.actions(state, actions);
        for (index, action) in actions.drain(..).enumerate() {
            self.events += 1;
            let Some(mut reached) = model.next_state(state, action) else {
                continue;
            };
            if !model.within_boundary(&reached) {
                continue;
            }
            if let Some(rep) = symmetry {
                reached = rep(&reached);
            }
            self.steps += 1;
            let control = model.control(&reached);
            out.push(Reached {
                state: reached,
                control,
                depth: next.depth + 1,
                trail: next.trail.child(index),
            });
        }
    }

    /// Admits `reached` unless a kept state of equal control covers it, pruning covered entries.
    ///
    /// Uses descending `rank` order on each bucket to skip impossible subsumption checks.
    pub(super) fn admit<M>(
        &mut self,
        model: &M,
        reached: Reached<State, Control>,
        admit_visit: impl FnOnce() -> Option<usize>,
        on_admitted: impl FnOnce(&State, &Trail),
    ) -> Result<(), AdmitStop>
    where
        M: Covering<State = State, Control = Control>,
        State: fmt::Debug,
        Control: Eq + Hash,
    {
        if !model.is_still(&reached.state) {
            return Err(AdmitStop::NotStill(format!("{:?}", reached.state)));
        }
        let new_rank = model.rank(&reached.state);
        let places = &mut self.places;
        let freed = &mut self.free;
        match self.controls.entry(reached.control) {
            Entry::Occupied(mut entry) => {
                let same = entry.get_mut();
                if is_covered_desc(model, places, same, &reached.state, new_rank) {
                    return Ok(());
                }
                let visit = admit_visit().ok_or(AdmitStop::Bounded)?;
                prune_covered_desc(model, places, freed, same, &reached.state, new_rank);
                on_admitted(&reached.state, &reached.trail);
                let place = insert_kept(places, freed, reached.state, visit, new_rank);
                insert_sorted_desc(same, places, place, new_rank);
                self.push_frontier(new_rank, place, visit, reached.trail, reached.depth);
            }
            Entry::Vacant(entry) => {
                let visit = admit_visit().ok_or(AdmitStop::Bounded)?;
                on_admitted(&reached.state, &reached.trail);
                let place = insert_kept(places, freed, reached.state, visit, new_rank);
                let _: &mut Vec<usize> = entry.insert(vec![place]);
                self.push_frontier(new_rank, place, visit, reached.trail, reached.depth);
            }
        }
        Ok(())
    }

    fn push_frontier(
        &mut self,
        rank: usize,
        place: usize,
        visit: usize,
        trail: Trail,
        depth: usize,
    ) {
        self.depth = self.depth.max(depth);
        if self.frontier.len() <= rank {
            self.frontier.resize_with(rank + 1, Vec::new);
        }
        if let Some(equal) = self.frontier.get_mut(rank) {
            equal.push(Next {
                place,
                visit,
                trail,
                depth,
            });
        }
    }

    /// Number of distinct controls currently holding at least one kept state.
    pub(super) fn non_empty_controls(&self) -> usize {
        self.controls.len()
    }

    /// Moves all remaining kept states out of the slab.
    pub(super) fn into_kept(self) -> Vec<State> {
        self.places
            .into_iter()
            .flatten()
            .map(|kept| kept.state)
            .collect()
    }
}

/// Checks whether any entry in `same` (sorted by descending `rank`) covers `state`.
fn is_covered_desc<M: Covering>(
    model: &M,
    places: &[Option<KeptEntry<M::State>>],
    same: &[usize],
    state: &M::State,
    new_rank: usize,
) -> bool {
    for &at in same {
        if let Some(kept) = places.get(at).and_then(Option::as_ref) {
            if kept.rank < new_rank {
                break;
            }
            if model.covers(&kept.state, state) {
                return true;
            }
        }
    }
    false
}

/// Drops every entry in `same` covered by `state`, preserving descending `rank` order.
fn prune_covered_desc<M: Covering>(
    model: &M,
    places: &mut [Option<KeptEntry<M::State>>],
    freed: &mut Vec<usize>,
    same: &mut Vec<usize>,
    state: &M::State,
    new_rank: usize,
) {
    same.retain(|&at| {
        let Some(place) = places.get_mut(at) else {
            return false;
        };
        let Some(kept) = place.as_ref() else {
            return false;
        };
        if kept.rank > new_rank {
            return true;
        }
        if model.covers(state, &kept.state) {
            *place = None;
            freed.push(at);
            false
        } else {
            true
        }
    });
}

fn insert_kept<State>(
    places: &mut Vec<Option<KeptEntry<State>>>,
    freed: &mut Vec<usize>,
    state: State,
    visit: usize,
    rank: usize,
) -> usize {
    let entry = Some(KeptEntry { state, visit, rank });
    let place = freed.pop().unwrap_or(places.len());
    match places.get_mut(place) {
        Some(empty) => *empty = entry,
        None => places.push(entry),
    }
    place
}

fn insert_sorted_desc<State>(
    same: &mut Vec<usize>,
    places: &[Option<KeptEntry<State>>],
    place: usize,
    new_rank: usize,
) {
    let insert_at = same.partition_point(|&at| {
        places
            .get(at)
            .and_then(Option::as_ref)
            .is_some_and(|kept| kept.rank >= new_rank)
    });
    same.insert(insert_at, place);
}
