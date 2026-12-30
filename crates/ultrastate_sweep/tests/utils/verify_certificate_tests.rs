// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Independent covering certificate verifier tests.

use crate::utils_tests::post::{Flaw, Post, Sent};
use ultrastate_sweep::{
    verify_covering_certificate, Covering, CoveringSearch, Expectation, Fairness, Model, Property,
    Representative, SweepError,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct SymState {
    pair: [u8; 2],
    net: u8,
}

impl Representative for SymState {
    fn representative(&self) -> Self {
        let pair = if self.pair[0] > self.pair[1] {
            [self.pair[1], self.pair[0]]
        } else {
            self.pair
        };
        Self {
            pair,
            net: self.net,
        }
    }
}

struct SymModel {
    still: bool,
    boundary_sum: u8,
    fair: bool,
    expectation: Expectation,
    extra_out_of_bounds: bool,
}

impl SymModel {
    fn plain() -> Self {
        Self {
            still: true,
            boundary_sum: 255,
            fair: false,
            expectation: Expectation::Always,
            extra_out_of_bounds: false,
        }
    }
}

impl Model for SymModel {
    type State = SymState;
    type Action = u8;

    fn init_states(&self) -> Vec<SymState> {
        let mut inits = vec![SymState {
            pair: [1, 0],
            net: 0,
        }];
        if self.extra_out_of_bounds {
            inits.push(SymState {
                pair: [9, 9],
                net: 0,
            });
        }
        inits
    }

    fn actions(&self, _state: &SymState, actions: &mut Vec<u8>) {
        actions.push(0);
        actions.push(1);
        if self.extra_out_of_bounds {
            actions.push(2);
        }
    }

    fn next_state(&self, last: &SymState, action: u8) -> Option<SymState> {
        let mut next = *last;
        match action {
            0 => next.pair.swap(0, 1),
            1 => next.net |= 1,
            _ => next.pair = [9, 9],
        }
        (next != *last).then_some(next)
    }

    fn properties(&self) -> Vec<Property<Self>> {
        vec![Property::new(
            self.expectation,
            "sum is 1",
            |_, s: &SymState| s.pair[0] + s.pair[1] == 1,
        )]
    }

    fn fairness(&self) -> Vec<Fairness<Self>> {
        let class = Fairness::weak("flip", 0, |_, _, action| *action == 0);
        self.fair.then_some(class).into_iter().collect()
    }

    fn within_boundary(&self, state: &SymState) -> bool {
        state.pair[0] + state.pair[1] <= self.boundary_sum
    }
}

impl Covering for SymModel {
    type Control = [u8; 2];

    fn control(&self, state: &SymState) -> [u8; 2] {
        state.pair
    }

    fn covers(&self, covering: &SymState, covered: &SymState) -> bool {
        covered.net & !covering.net == 0
    }

    fn is_still(&self, _state: &SymState) -> bool {
        self.still
    }

    fn preserved(&self) -> Vec<&'static str> {
        vec!["sum is 1"]
    }
}

#[test]
fn valid_reports_pass_verification_single_parallel_and_symmetry() {
    let post = Post::new(7, Flaw::None);
    for threads in [1, 4] {
        let report = CoveringSearch::new(Post::new(7, Flaw::None))
            .threads(threads)
            .run()
            .unwrap();
        report.verify(&post).unwrap();
    }
    let sym_model = SymModel::plain();
    let sym_report = CoveringSearch::new(SymModel::plain())
        .symmetry()
        .threads(4)
        .run()
        .unwrap();
    sym_report.verify(&sym_model).unwrap();
}

#[test]
pub fn missing_initial_state_is_refused() {
    let model = Post::new(1, Flaw::None);
    let report = CoveringSearch::new(Post::new(1, Flaw::None)).run().unwrap();
    let kept: Vec<Sent> = report
        .kept()
        .iter()
        .copied()
        .filter(|s| (s.level, s.passed) != (0, false))
        .collect();
    let Err(SweepError::InvalidCertificate { reason }) =
        verify_covering_certificate(&model, &kept, report.covered(), true, None)
    else {
        panic!("expected InvalidCertificate for missing initial state");
    };
    assert!(reason.contains("initial"), "got {reason}");
}

#[test]
pub fn missing_successor_is_refused() {
    let model = Post::new(3, Flaw::None);
    let report = CoveringSearch::new(Post::new(3, Flaw::None)).run().unwrap();
    let init = model.init_states()[0];
    let kept: Vec<Sent> = report
        .kept()
        .iter()
        .copied()
        .filter(|s| (s.level, s.passed) == (init.level, init.passed))
        .collect();
    assert!(kept.len() < report.kept().len());
    let Err(SweepError::InvalidCertificate { reason }) =
        verify_covering_certificate(&model, &kept, report.covered(), true, None)
    else {
        panic!("expected InvalidCertificate for missing successor");
    };
    assert!(reason.contains("successor"), "got {reason}");
}

#[test]
pub fn violated_preserved_property_is_refused() {
    let model = SymModel::plain();
    let kept = vec![
        SymState {
            pair: [0, 1],
            net: 1,
        },
        SymState {
            pair: [0, 2],
            net: 1,
        },
    ];
    let Err(SweepError::InvalidCertificate { reason }) = verify_covering_certificate(
        &model,
        &kept,
        &["sum is 1"],
        true,
        Some(SymState::representative),
    ) else {
        panic!("expected InvalidCertificate for violated covered property");
    };
    assert!(reason.contains("sum is 1"), "got {reason}");
    verify_covering_certificate(
        &model,
        &kept,
        &["sum is 1"],
        false,
        Some(SymState::representative),
    )
    .unwrap();
}

#[test]
pub fn non_still_kept_state_is_refused() {
    let model = SymModel {
        still: false,
        ..SymModel::plain()
    };
    let kept = vec![SymState {
        pair: [0, 1],
        net: 1,
    }];
    let Err(SweepError::InvalidCertificate { reason }) = verify_covering_certificate(
        &model,
        &kept,
        &["sum is 1"],
        true,
        Some(SymState::representative),
    ) else {
        panic!("expected InvalidCertificate for non-still state");
    };
    assert!(reason.contains("not still"), "got {reason}");
}

#[test]
pub fn non_canonical_kept_state_is_refused_under_symmetry() {
    let model = SymModel::plain();
    let kept = vec![SymState {
        pair: [1, 0],
        net: 1,
    }];
    let Err(SweepError::InvalidCertificate { reason }) = verify_covering_certificate(
        &model,
        &kept,
        &["sum is 1"],
        true,
        Some(SymState::representative),
    ) else {
        panic!("expected InvalidCertificate for non-canonical state");
    };
    assert!(reason.contains("not canonical"), "got {reason}");

    // Same control as rep(state), but rep adds net bit so mutual covering fails.
    #[expect(
        clippy::trivially_copy_pass_by_ref,
        reason = "matches representative fn(&State) -> State signature"
    )]
    fn bump_net(state: &SymState) -> SymState {
        SymState {
            pair: state.pair,
            net: state.net | 1,
        }
    }
    let uncanonical = vec![SymState {
        pair: [0, 1],
        net: 0,
    }];
    let Err(SweepError::InvalidCertificate {
        reason: mutual_reason,
    }) = verify_covering_certificate(&model, &uncanonical, &["sum is 1"], true, Some(bump_net))
    else {
        panic!("expected InvalidCertificate for non-mutual representative");
    };
    assert!(
        mutual_reason.contains("not canonical"),
        "got {mutual_reason}"
    );
}

#[test]
pub fn out_of_bounds_kept_state_is_refused_and_oob_transitions_ignored() {
    let model = SymModel {
        boundary_sum: 2,
        extra_out_of_bounds: true,
        ..SymModel::plain()
    };
    let good = vec![SymState {
        pair: [0, 1],
        net: 1,
    }];
    verify_covering_certificate(
        &model,
        &good,
        &["sum is 1"],
        true,
        Some(SymState::representative),
    )
    .unwrap();

    let oob = vec![
        SymState {
            pair: [0, 1],
            net: 1,
        },
        SymState {
            pair: [2, 2],
            net: 1,
        },
    ];
    let Err(SweepError::InvalidCertificate { reason }) = verify_covering_certificate(
        &model,
        &oob,
        &["sum is 1"],
        true,
        Some(SymState::representative),
    ) else {
        panic!("expected InvalidCertificate for out-of-bounds kept state");
    };
    assert!(reason.contains("boundary"), "got {reason}");
}

#[test]
pub fn fair_or_non_always_model_is_refused() {
    let kept = vec![SymState {
        pair: [0, 1],
        net: 1,
    }];
    let fair = SymModel {
        fair: true,
        ..SymModel::plain()
    };
    let Err(SweepError::InvalidCertificate { reason }) =
        verify_covering_certificate(&fair, &kept, &["sum is 1"], true, None)
    else {
        panic!("expected InvalidCertificate for fair model");
    };
    assert!(reason.contains("fairness"), "got {reason}");

    let sometimes = SymModel {
        expectation: Expectation::Sometimes,
        ..SymModel::plain()
    };
    let Err(SweepError::InvalidCertificate {
        reason: non_always_reason,
    }) = verify_covering_certificate(
        &sometimes,
        &kept,
        &["sum is 1"],
        false,
        Some(SymState::representative),
    )
    else {
        panic!("expected InvalidCertificate for non-always covered property");
    };
    assert!(
        non_always_reason.contains("always"),
        "got {non_always_reason}"
    );
}

#[test]
pub fn symmetry_missing_initial_and_successor_are_refused() {
    let model = SymModel::plain();
    let Err(SweepError::InvalidCertificate {
        reason: init_reason,
    }) = verify_covering_certificate(
        &model,
        &[],
        &["sum is 1"],
        true,
        Some(SymState::representative),
    )
    else {
        panic!("expected InvalidCertificate for missing symmetric initial state");
    };
    assert!(init_reason.contains("initial"), "got {init_reason}");

    let missing_succ = vec![SymState {
        pair: [0, 1],
        net: 0,
    }];
    let Err(SweepError::InvalidCertificate {
        reason: succ_reason,
    }) = verify_covering_certificate(
        &model,
        &missing_succ,
        &["sum is 1"],
        true,
        Some(SymState::representative),
    )
    else {
        panic!("expected InvalidCertificate for missing symmetric successor");
    };
    assert!(succ_reason.contains("successor"), "got {succ_reason}");
}

struct TwoPropModel {
    preserved_holds: bool,
}

impl Model for TwoPropModel {
    type State = u8;
    type Action = ();

    fn init_states(&self) -> Vec<u8> {
        vec![0, 1]
    }

    fn actions(&self, _state: &u8, _actions: &mut Vec<()>) {}

    fn next_state(&self, _last: &u8, (): ()) -> Option<u8> {
        None
    }

    fn properties(&self) -> Vec<Property<Self>> {
        vec![
            Property::always("other", |_, s: &u8| *s != 1),
            Property::always("ok", |m: &TwoPropModel, _: &u8| m.preserved_holds),
        ]
    }
}

impl Covering for TwoPropModel {
    type Control = u8;

    fn control(&self, state: &u8) -> u8 {
        *state
    }

    fn covers(&self, covering: &u8, covered: &u8) -> bool {
        covering == covered
    }

    fn preserved(&self) -> Vec<&'static str> {
        vec!["other", "ok"]
    }
}

#[test]
pub fn report_verify_checks_covered_even_with_violations() {
    let report = CoveringSearch::new(TwoPropModel {
        preserved_holds: true,
    })
    .run()
    .unwrap();
    assert_eq!(report.violations().len(), 1);
    assert_eq!(report.covered(), ["ok"]);
    report
        .verify(&TwoPropModel {
            preserved_holds: true,
        })
        .unwrap();
    let Err(SweepError::InvalidCertificate { reason }) = report.verify(&TwoPropModel {
        preserved_holds: false,
    }) else {
        panic!("expected InvalidCertificate even when violations is non-empty");
    };
    assert!(reason.contains("ok"), "got {reason}");
}

#[test]
pub fn unknown_covered_property_is_refused() {
    let model = SymModel::plain();
    let kept = vec![SymState {
        pair: [0, 1],
        net: 1,
    }];
    let Err(SweepError::InvalidCertificate { reason }) = verify_covering_certificate(
        &model,
        &kept,
        &["missing"],
        true,
        Some(SymState::representative),
    ) else {
        panic!("expected InvalidCertificate for unknown property");
    };
    assert!(reason.contains("missing"), "got {reason}");
}
