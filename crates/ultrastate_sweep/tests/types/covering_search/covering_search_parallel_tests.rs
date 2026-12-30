// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Multi-threaded, rank-skipping, and `is_still` tests for the covering search.

use crate::utils_tests::post::{Flaw, Post, Sent};
use std::collections::{BTreeSet, HashSet};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::Duration;
use ultrastate_sweep::{Bound, Covering, CoveringSearch, Model, Property, SweepError};

const SEEDS: std::ops::Range<u64> = 0..300;

struct Fanout {
    width: usize,
    depth: usize,
    panic_at: Option<usize>,
    not_still_at: Option<usize>,
    empty_init: bool,
}

impl Fanout {
    fn plain(width: usize, depth: usize) -> Self {
        Self {
            width,
            depth,
            panic_at: None,
            not_still_at: None,
            empty_init: false,
        }
    }
}

impl Model for Fanout {
    type State = (usize, usize);
    type Action = usize;

    fn init_states(&self) -> Vec<Self::State> {
        if self.empty_init {
            return vec![(999, 999)];
        }
        (0..self.width).map(|id| (id, 0)).collect()
    }

    fn actions(&self, state: &Self::State, actions: &mut Vec<Self::Action>) {
        if state.1 < self.depth {
            actions.extend(0..self.width);
        }
    }

    fn next_state(&self, last: &Self::State, action: Self::Action) -> Option<Self::State> {
        if self.panic_at == Some(last.0) {
            panic!("worker boom at {}", last.0);
        }
        Some((action, last.1 + 1))
    }

    fn properties(&self) -> Vec<Property<Self>> {
        vec![Property::always(
            "within depth",
            |m: &Fanout, s: &(usize, usize)| s.1 <= m.depth,
        )]
    }

    fn within_boundary(&self, state: &Self::State) -> bool {
        state.1 <= self.depth
    }
}

impl Covering for Fanout {
    type Control = (usize, usize);

    fn control(&self, state: &Self::State) -> Self::Control {
        *state
    }

    fn covers(&self, covering: &Self::State, covered: &Self::State) -> bool {
        covering == covered
    }

    fn is_still(&self, state: &Self::State) -> bool {
        self.not_still_at != Some(state.0)
    }

    fn preserved(&self) -> Vec<&'static str> {
        vec!["within depth"]
    }
}

struct CountingPost {
    inner: Post,
    calls: Arc<AtomicUsize>,
}

impl Model for CountingPost {
    type State = Sent;
    type Action = Option<u8>;

    fn init_states(&self) -> Vec<Sent> {
        self.inner.init_states()
    }

    fn actions(&self, state: &Sent, actions: &mut Vec<Option<u8>>) {
        self.inner.actions(state, actions);
    }

    fn next_state(&self, last: &Sent, action: Option<u8>) -> Option<Sent> {
        self.inner.next_state(last, action)
    }

    fn properties(&self) -> Vec<Property<Self>> {
        vec![Property::always("never at 5", |_, s: &Sent| s.level != 5)]
    }
}

impl Covering for CountingPost {
    type Control = (u8, bool);

    fn control(&self, state: &Sent) -> (u8, bool) {
        self.inner.control(state)
    }

    fn covers(&self, covering: &Sent, covered: &Sent) -> bool {
        let _: usize = self.calls.fetch_add(1, Ordering::Relaxed);
        self.inner.covers(covering, covered)
    }

    fn rank(&self, state: &Sent) -> usize {
        self.inner.rank(state)
    }

    fn preserved(&self) -> Vec<&'static str> {
        vec!["never at 5"]
    }
}

#[test]
fn threads_four_matches_threads_one_on_post() {
    for seed in SEEDS {
        let model = Post::new(seed, Flaw::None);
        let single = CoveringSearch::new(Post::new(seed, Flaw::None))
            .threads(1)
            .run()
            .unwrap();
        let parallel = CoveringSearch::new(Post::new(seed, Flaw::None))
            .threads(4)
            .run()
            .unwrap();
        let kept_set = |states: &[Sent]| states.iter().copied().collect::<HashSet<_>>();
        let preserved: BTreeSet<&'static str> = model.preserved().into_iter().collect();
        let preserved_violations = |v: &[(&'static str, _)]| {
            v.iter()
                .map(|(name, _)| *name)
                .filter(|name| preserved.contains(name))
                .collect::<BTreeSet<_>>()
        };
        assert_eq!(
            kept_set(single.kept()),
            kept_set(parallel.kept()),
            "seed {seed}"
        );
        assert_eq!(single.controls(), parallel.controls(), "seed {seed}");
        assert_eq!(single.covered(), parallel.covered(), "seed {seed}");
        assert_eq!(
            preserved_violations(single.violations()),
            preserved_violations(parallel.violations()),
            "seed {seed}"
        );
        // Non-preserved properties may be reported in either `not_covered` or `violations`
        // depending on arrival order, but never in `covered`.
        for name in single.not_covered().iter().chain(parallel.not_covered()) {
            assert!(!preserved.contains(name), "seed {seed}: {name}");
        }
        single.verify(&model).unwrap();
        parallel.verify(&model).unwrap();
        for (name, path) in parallel.violations() {
            let prop = model.property(name).unwrap();
            assert!(
                !prop.holds(&model, path.last_state()),
                "seed {seed}: {name}"
            );
        }
    }
}

#[test]
fn threads_zero_clamps_to_one() {
    let model = Fanout::plain(3, 2);
    let report = CoveringSearch::new(Fanout::plain(3, 2))
        .threads(0)
        .run()
        .unwrap();
    assert_eq!(report.controls(), 9);
    report.verify(&model).unwrap();
}

#[test]
fn empty_in_bounds_init_completes_single_and_four_threads() {
    for threads in [1, 4] {
        let model = Fanout {
            empty_init: true,
            ..Fanout::plain(2, 2)
        };
        let report = CoveringSearch::new(Fanout {
            empty_init: true,
            ..Fanout::plain(2, 2)
        })
        .threads(threads)
        .run()
        .unwrap();
        assert!(report.kept().is_empty(), "threads={threads}");
        assert_eq!(report.controls(), 0, "threads={threads}");
        report.verify(&model).unwrap();
    }
}

#[test]
fn parallel_exact_fit_max_states_completes() {
    let model = Fanout::plain(3, 2);
    let ok = CoveringSearch::new(Fanout::plain(3, 2))
        .threads(4)
        .max_states(9)
        .run()
        .unwrap();
    assert_eq!(ok.visited(), 9);
    ok.verify(&model).unwrap();

    let Err(SweepError::Bounded { bound, receipt }) = CoveringSearch::new(Fanout::plain(3, 2))
        .threads(4)
        .max_states(8)
        .run()
    else {
        panic!("expected SweepError::Bounded for max_states(8)");
    };
    assert_eq!(bound, Bound::States(8));
    assert_eq!(receipt.states(), 8);
}

#[test]
pub fn worker_panic_returns_panicked_error() {
    let model = Fanout {
        panic_at: Some(2),
        ..Fanout::plain(8, 3)
    };
    let Err(SweepError::Panicked { message }) = CoveringSearch::new(model).threads(4).run() else {
        panic!("expected worker panic to be returned as SweepError::Panicked");
    };
    assert!(message.contains("worker boom at 2"), "got {message}");
}

struct CallbackPanic {
    panic_in_covers: bool,
}

impl Model for CallbackPanic {
    type State = (u8, u8);
    type Action = u8;

    fn init_states(&self) -> Vec<(u8, u8)> {
        vec![(0, 1), (0, 2), (1, 1), (2, 1), (3, 1)]
    }

    fn actions(&self, state: &(u8, u8), actions: &mut Vec<u8>) {
        if !self.panic_in_covers && state.0 == 2 {
            panic!("actions boom");
        }
        actions.push(0);
    }

    fn next_state(&self, _last: &(u8, u8), _action: u8) -> Option<(u8, u8)> {
        None
    }

    fn properties(&self) -> Vec<Property<Self>> {
        vec![]
    }
}

impl Covering for CallbackPanic {
    type Control = u8;

    fn control(&self, state: &(u8, u8)) -> u8 {
        state.0
    }

    fn covers(&self, covering: &(u8, u8), covered: &(u8, u8)) -> bool {
        if self.panic_in_covers {
            panic!("covers boom");
        }
        covering == covered
    }

    fn preserved(&self) -> Vec<&'static str> {
        vec![]
    }
}

#[test]
pub fn worker_panic_in_covers_and_actions_returns_panicked() {
    for (panic_in_covers, expected) in [(true, "covers boom"), (false, "actions boom")] {
        let Err(SweepError::Panicked { message }) =
            CoveringSearch::new(CallbackPanic { panic_in_covers })
                .threads(4)
                .run()
        else {
            panic!("expected SweepError::Panicked for {expected}");
        };
        assert!(message.contains(expected), "got {message}");
    }
}

struct MiddleRank;

impl Model for MiddleRank {
    type State = u8;
    type Action = u8;

    fn init_states(&self) -> Vec<u8> {
        // Ranks arrive as [4, 1, 3, 2]; rank-2 state 0b0110_0000 is covered by rank-3 0b1110_0000.
        vec![0b0000_1111, 0b0001_0000, 0b1110_0000, 0b0110_0000]
    }

    fn actions(&self, _state: &u8, _actions: &mut Vec<u8>) {}

    fn next_state(&self, _last: &u8, _action: u8) -> Option<u8> {
        None
    }

    fn properties(&self) -> Vec<Property<Self>> {
        vec![]
    }
}

impl Covering for MiddleRank {
    type Control = u8;

    fn control(&self, _state: &u8) -> u8 {
        0
    }

    fn covers(&self, covering: &u8, covered: &u8) -> bool {
        covered & !covering == 0
    }

    fn rank(&self, state: &u8) -> usize {
        state.count_ones() as usize
    }

    fn preserved(&self) -> Vec<&'static str> {
        vec![]
    }
}

#[test]
fn middle_rank_insertion_preserves_descending_order() {
    let report = CoveringSearch::new(MiddleRank).run().unwrap();
    let kept: HashSet<u8> = report.kept().iter().copied().collect();
    let expected: HashSet<u8> = [0b0000_1111, 0b0001_0000, 0b1110_0000]
        .into_iter()
        .collect();
    assert_eq!(kept, expected);
    report.verify(&MiddleRank).unwrap();
}

struct LongChain(usize);

impl Model for LongChain {
    type State = usize;
    type Action = ();

    fn init_states(&self) -> Vec<usize> {
        vec![0]
    }

    fn actions(&self, state: &usize, actions: &mut Vec<()>) {
        if *state < self.0 {
            actions.push(());
        }
    }

    fn next_state(&self, last: &usize, (): ()) -> Option<usize> {
        Some(last + 1)
    }

    fn properties(&self) -> Vec<Property<Self>> {
        vec![Property::always("bounded", |m: &LongChain, s: &usize| {
            *s <= m.0
        })]
    }
}

impl Covering for LongChain {
    type Control = usize;

    fn control(&self, state: &usize) -> usize {
        *state
    }

    fn covers(&self, covering: &usize, covered: &usize) -> bool {
        covering == covered
    }

    fn preserved(&self) -> Vec<&'static str> {
        vec!["bounded"]
    }
}

#[test]
fn sleeping_workers_wake_for_delayed_cross_shard_work() {
    let model = LongChain(64);
    let report = CoveringSearch::new(LongChain(64)).threads(4).run().unwrap();
    assert_eq!(report.controls(), 65);
    assert_eq!(report.kept().len(), 65);
    report.verify(&model).unwrap();
}

struct DuplicateProp;

impl Model for DuplicateProp {
    type State = u8;
    type Action = u8;

    fn init_states(&self) -> Vec<u8> {
        vec![0, 1]
    }

    fn actions(&self, _state: &u8, _actions: &mut Vec<u8>) {}

    fn next_state(&self, _last: &u8, _action: u8) -> Option<u8> {
        None
    }

    fn properties(&self) -> Vec<Property<Self>> {
        vec![
            Property::always("dup", |_, _: &u8| true),
            Property::always("dup", |_, s: &u8| *s != 1),
        ]
    }
}

impl Covering for DuplicateProp {
    type Control = u8;

    fn control(&self, state: &u8) -> u8 {
        *state
    }

    fn covers(&self, covering: &u8, covered: &u8) -> bool {
        covering == covered
    }

    fn preserved(&self) -> Vec<&'static str> {
        vec!["dup"]
    }
}

#[test]
fn duplicate_property_names_are_deduplicated() {
    for threads in [1, 4] {
        let report = CoveringSearch::new(DuplicateProp)
            .threads(threads)
            .run()
            .unwrap();
        let names: Vec<_> = report.violations().iter().map(|(name, _)| *name).collect();
        assert_eq!(names, vec!["dup"], "threads={threads}");
        assert!(report.covered().is_empty(), "threads={threads}");
        assert!(report.not_covered().is_empty(), "threads={threads}");
        report.verify(&DuplicateProp).unwrap();
    }
}

#[test]
pub fn parallel_max_states_returns_bounded() {
    let model = Fanout::plain(8, 4);
    let Err(SweepError::Bounded { bound, receipt }) =
        CoveringSearch::new(model).threads(4).max_states(5).run()
    else {
        panic!("expected SweepError::Bounded for max_states");
    };
    assert_eq!(bound, Bound::States(5));
    assert_eq!(receipt.states(), 5);
}

#[test]
pub fn parallel_timeout_returns_bounded() {
    let model = Fanout::plain(8, 4);
    let Err(SweepError::Bounded { bound, .. }) = CoveringSearch::new(model)
        .threads(4)
        .timeout(Duration::ZERO)
        .run()
    else {
        panic!("expected SweepError::Bounded for timeout");
    };
    assert_eq!(bound, Bound::Time(Duration::ZERO));
}

#[test]
pub fn non_still_state_is_refused_single_and_parallel() {
    for threads in [1, 4] {
        let model = Fanout {
            not_still_at: Some(3),
            ..Fanout::plain(6, 2)
        };
        let Err(SweepError::NotStill { state }) = CoveringSearch::new(model).threads(threads).run()
        else {
            panic!("expected SweepError::NotStill for threads={threads}");
        };
        assert!(state.contains('3'), "got {state}");
    }
}

#[test]
fn rank_ordering_skips_incomparable_covers_checks() {
    let mut ranked_calls = 0;
    let mut unranked_calls = 0;
    for seed in SEEDS {
        let r_counter = Arc::new(AtomicUsize::new(0));
        let u_counter = Arc::new(AtomicUsize::new(0));
        let ranked_model = CountingPost {
            inner: Post::new(seed, Flaw::None),
            calls: Arc::clone(&r_counter),
        };
        let unranked_model = CountingPost {
            inner: Post {
                ranked: false,
                ..Post::new(seed, Flaw::None)
            },
            calls: Arc::clone(&u_counter),
        };
        let report_r = CoveringSearch::new(ranked_model).run().unwrap();
        let report_u = CoveringSearch::new(unranked_model).run().unwrap();
        assert_eq!(report_r.controls(), report_u.controls());
        ranked_calls += r_counter.load(Ordering::Relaxed);
        unranked_calls += u_counter.load(Ordering::Relaxed);
    }
    assert!(
        ranked_calls < unranked_calls,
        "{ranked_calls} covers calls with rank vs {unranked_calls} without"
    );
}
