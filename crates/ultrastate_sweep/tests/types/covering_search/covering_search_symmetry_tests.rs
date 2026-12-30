// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Symmetry composition tests for the covering search.

use std::collections::HashSet;
use ultrastate_sweep::{
    Covering, CoveringSearch, Expectation, Fairness, Model, Property, Representative, SweepError,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct PairState {
    slots: [u8; 2],
    messages: u8,
}

impl Representative for PairState {
    fn representative(&self) -> Self {
        let slots = if self.slots[0] > self.slots[1] {
            [self.slots[1], self.slots[0]]
        } else {
            self.slots
        };
        Self {
            slots,
            messages: self.messages,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PairAction {
    Inc(usize),
    Send(u8),
}

struct PairModel {
    init: [u8; 2],
    max_slot: u8,
    limit: u8,
    expectation: Expectation,
    fair: bool,
}

impl PairModel {
    fn safe() -> Self {
        Self {
            init: [0, 0],
            max_slot: 2,
            limit: 5,
            expectation: Expectation::Always,
            fair: false,
        }
    }

    fn violating() -> Self {
        Self {
            // Non-canonical initial state: rep([2, 0]) = [0, 2].
            // At [0, 2], action index 1 is Inc(1) -> [0, 3], violating "below 3".
            // At [2, 0], action index 1 is Inc(1) -> [2, 1], which does NOT violate "below 3".
            init: [2, 0],
            max_slot: 3,
            limit: 3,
            expectation: Expectation::Always,
            fair: false,
        }
    }
}

impl Model for PairModel {
    type State = PairState;
    type Action = PairAction;

    fn init_states(&self) -> Vec<PairState> {
        vec![PairState {
            slots: self.init,
            messages: 0,
        }]
    }

    fn actions(&self, state: &PairState, actions: &mut Vec<PairAction>) {
        if state.slots[0] < self.max_slot {
            actions.push(PairAction::Inc(0));
        }
        if state.slots[1] < self.max_slot {
            actions.push(PairAction::Inc(1));
        }
        actions.push(PairAction::Send(0));
        actions.push(PairAction::Send(1));
    }

    fn next_state(&self, last: &PairState, action: PairAction) -> Option<PairState> {
        let mut next = *last;
        match action {
            PairAction::Inc(slot) => {
                next.slots[slot] += 1;
                next.messages |= 0b001;
            }
            PairAction::Send(bit) => {
                next.messages |= 1 << (bit + 1);
            }
        }
        (next != *last).then_some(next)
    }

    fn properties(&self) -> Vec<Property<Self>> {
        vec![Property::new(
            self.expectation,
            "below limit",
            |m: &PairModel, s: &PairState| s.slots[0] < m.limit && s.slots[1] < m.limit,
        )]
    }

    fn fairness(&self) -> Vec<Fairness<Self>> {
        let class = Fairness::weak("inc", 0, |_, _, a| matches!(a, PairAction::Inc(_)));
        self.fair.then_some(class).into_iter().collect()
    }
}

impl Covering for PairModel {
    type Control = [u8; 2];

    fn control(&self, state: &PairState) -> [u8; 2] {
        state.slots
    }

    fn covers(&self, covering: &PairState, covered: &PairState) -> bool {
        covered.messages & !covering.messages == 0
    }

    fn rank(&self, state: &PairState) -> usize {
        state.messages.count_ones() as usize
    }

    fn preserved(&self) -> Vec<&'static str> {
        vec!["below limit"]
    }
}

fn full_reachable(model: &PairModel) -> HashSet<PairState> {
    let mut seen: HashSet<PairState> = model.init_states().into_iter().collect();
    let mut stack: Vec<PairState> = seen.iter().copied().collect();
    while let Some(state) = stack.pop() {
        for next in model.next_states(&state) {
            if seen.insert(next) {
                stack.push(next);
            }
        }
    }
    seen
}

#[test]
fn symmetry_reduces_controls_and_covers_all_representatives() {
    let model = PairModel::safe();
    let plain = CoveringSearch::new(PairModel::safe()).run().unwrap();
    let sym = CoveringSearch::new(PairModel::safe())
        .symmetry()
        .run()
        .unwrap();
    let sym_fn = CoveringSearch::new(PairModel::safe())
        .symmetry_fn(PairState::representative)
        .threads(4)
        .run()
        .unwrap();

    assert!(sym.uses_symmetry());
    assert!(sym_fn.uses_symmetry());
    assert!(!plain.uses_symmetry());
    assert!(sym.controls() < plain.controls());
    assert_eq!(sym.controls(), sym_fn.controls());
    assert!(sym.to_string().contains("symmetry=yes"));

    let reach = full_reachable(&model);
    let reach_reps: HashSet<PairState> = reach.iter().map(Representative::representative).collect();
    for state in &reach {
        let rep = state.representative();
        assert!(sym
            .kept()
            .iter()
            .any(|k| { model.control(k) == model.control(&rep) && model.covers(k, &rep) }));
    }
    for kept in sym.kept() {
        assert_eq!(*kept, kept.representative());
        assert!(reach_reps.contains(kept));
    }
    let sym_set: HashSet<PairState> = sym.kept().iter().copied().collect();
    let sym_fn_set: HashSet<PairState> = sym_fn.kept().iter().copied().collect();
    assert_eq!(sym_set, sym_fn_set);
    sym.verify(&model).unwrap();
    sym_fn.verify(&model).unwrap();
}

#[test]
fn violation_trail_replays_cleanly_under_symmetry() {
    let model = PairModel::violating();
    for threads in [1, 4] {
        let report = CoveringSearch::new(PairModel::violating())
            .symmetry()
            .threads(threads)
            .run()
            .unwrap();
        let [(name, path)] = report.violations() else {
            panic!("expected one violation, got {:?}", report.violations());
        };
        assert_eq!(*name, "below limit");
        let prop = model.property(name).unwrap();
        assert!(!prop.holds(&model, path.last_state()));

        let mut current = model.init_states()[0].representative();
        for (left, action) in path.steps() {
            assert_eq!(*left, current);
            current = model.next_state(left, *action).unwrap().representative();
        }
        assert_eq!(current, *path.last_state());
        report.verify(&model).unwrap();
    }
}

#[test]
pub fn symmetry_refuses_fairness_and_non_always_properties() {
    let fair_model = PairModel {
        fair: true,
        ..PairModel::safe()
    };
    assert_eq!(
        CoveringSearch::new(fair_model)
            .symmetry()
            .run()
            .unwrap_err(),
        SweepError::FairnessUnderCovering
    );
    let sometimes_model = PairModel {
        expectation: Expectation::Sometimes,
        ..PairModel::safe()
    };
    assert_eq!(
        CoveringSearch::new(sometimes_model)
            .symmetry()
            .run()
            .unwrap_err(),
        SweepError::NotCoverable {
            property: "below limit"
        }
    );
}
