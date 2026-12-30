// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-30 04:36:36 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/paxos/paxos_single/spec/SynodPriest.tla
// Inputs:     sha256 678ed0989fe3ff484990a865a77d2e6439fc2914a35d457492ea32a926c2b8b2
// Commit:     65ff988fd01a (for information)
// Model:      N = 3, MaxBallot = 1, MaxDecree = 1, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=paxos_single examples/paxos/paxos_single/spec examples/paxos/paxos_single/spec/config/MCSynodCluster.cfg examples/paxos/paxos_single/out
// Content:    sha256 5b6beeaafa783a0db769e9be92a5e633d1c7f18fc3fe82b6c663cf5f8c2b5bba

//! The type `CheckReport`.

mod check_report_display;

use std::time::Duration;

use ultrastate_sweep::{Checker, CoveringReport, Receipt, SweepError};
use ultrastate_tla::ModelConstant;

use crate::{
    AlphaCheck, CheckArgs, CheckMode, CoverCounts, EdgeCounts, ObligationSteps, SynodClusterModel,
};

/// What a run found: its settings, the model it held the cluster to, the exploration's counts
/// and how it ended, the invariants it found violated, the counts of the check it ran, and its
/// failures. A run passes when it has
/// neither a violated invariant nor a failure. A run of α or of the obligations' pairs explores
/// nothing: it has the check's counts and its time instead. The successor sets a receipt compares
/// in `tla-rs`'s search have their counts alone.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CheckReport {
    mode: CheckMode,
    threads: usize,
    max_states: Option<usize>,
    model: Option<String>,
    receipt: Option<Receipt>,
    ended: Option<String>,
    violated: Vec<&'static str>,
    pairs: Option<(usize, usize)>,
    observed: Option<usize>,
    edges: Option<EdgeCounts>,
    alpha: Option<(AlphaCheck, Duration)>,
    obligations: Option<(ObligationSteps, Duration)>,
    cover: Option<CoverCounts>,
    failures: Vec<String>,
}

impl CheckReport {
    /// The report of the joined run `checker` of `args`. A run that ended neither complete nor
    /// at its bound fails.
    #[must_use]
    pub fn new(args: &CheckArgs, checker: &Checker<SynodClusterModel>) -> Self {
        let mut failures = Vec::new();
        let ended = match checker.outcome() {
            Ok(_) => "complete".to_owned(),
            Err(SweepError::Bounded { bound, .. }) => format!("at {bound}"),
            Err(error) => {
                failures.push(format!("the exploration failed: {error}"));
                "failed".to_owned()
            }
        };
        Self {
            mode: args.mode(),
            threads: args.threads(),
            max_states: args.max_states(),
            model: None,
            receipt: Some(checker.receipt()),
            ended: Some(ended),
            violated: checker.discoveries().into_keys().collect(),
            pairs: None,
            observed: None,
            edges: None,
            alpha: None,
            obligations: None,
            cover: None,
            failures,
        }
    }

    /// The report of a completed covering search `report` of `args`.
    #[must_use]
    pub fn of_cover<S, A>(args: &CheckArgs, report: &CoveringReport<S, A>) -> Self {
        Self {
            mode: args.mode(),
            threads: args.threads(),
            max_states: args.max_states(),
            model: None,
            receipt: None,
            ended: Some("complete".to_owned()),
            violated: report.violations().iter().map(|(name, _)| *name).collect(),
            pairs: None,
            observed: None,
            edges: None,
            alpha: None,
            obligations: None,
            cover: Some(CoverCounts::from_report(report)),
            failures: Vec::new(),
        }
    }

    /// The report of a bounded covering search ending `ended` with `receipt`.
    #[must_use]
    pub fn of_cover_bounded(args: &CheckArgs, ended: String, receipt: Receipt) -> Self {
        Self {
            mode: args.mode(),
            threads: args.threads(),
            max_states: args.max_states(),
            model: None,
            receipt: None,
            ended: Some(ended),
            violated: Vec::new(),
            pairs: None,
            observed: None,
            edges: None,
            alpha: None,
            obligations: None,
            cover: Some(CoverCounts::from_receipt(receipt)),
            failures: Vec::new(),
        }
    }

    /// The report of a covering search that failed with `failure`.
    #[must_use]
    pub fn of_cover_failed(args: &CheckArgs, failure: String) -> Self {
        Self {
            mode: args.mode(),
            threads: args.threads(),
            max_states: args.max_states(),
            model: None,
            receipt: None,
            ended: Some("failed".to_owned()),
            violated: Vec::new(),
            pairs: None,
            observed: None,
            edges: None,
            alpha: None,
            obligations: None,
            cover: None,
            failures: vec![failure],
        }
    }

    /// The report of the run of α `args` describe: `check`, which took `elapsed`, with its
    /// failures.
    #[must_use]
    pub fn of_alpha(args: &CheckArgs, check: AlphaCheck, elapsed: Duration) -> Self {
        Self {
            mode: args.mode(),
            threads: args.threads(),
            max_states: args.max_states(),
            model: None,
            receipt: None,
            ended: None,
            violated: Vec::new(),
            pairs: None,
            observed: None,
            edges: None,
            failures: check.failures().to_vec(),
            alpha: Some((check, elapsed)),
            obligations: None,
            cover: None,
        }
    }

    /// The report of the run of step agreement on the obligations' pairs `args` describe:
    /// `steps`, which took `elapsed`, with its failure. It fails, too, unless it checked every
    /// pair admitted.
    #[must_use]
    pub fn of_obligations(args: &CheckArgs, steps: ObligationSteps, elapsed: Duration) -> Self {
        let mut failures: Vec<String> = (steps.reads().failure().into_iter())
            .chain(steps.failure())
            .map(str::to_owned)
            .collect();
        if steps.checked() != steps.admitted() {
            failures.push(format!(
                "{} pairs checked of the {} the obligations admit",
                steps.checked(),
                steps.admitted()
            ));
        }
        Self {
            mode: args.mode(),
            threads: args.threads(),
            max_states: args.max_states(),
            model: None,
            receipt: None,
            ended: None,
            violated: Vec::new(),
            pairs: None,
            observed: None,
            edges: None,
            alpha: None,
            obligations: Some((steps, elapsed)),
            cover: None,
            failures,
        }
    }

    /// The report of the successor sets `counts`, compared in `tla-rs`'s search of the model
    /// with the constants `model`, with their first disagreement.
    #[must_use]
    pub fn of_search(
        args: &CheckArgs,
        counts: EdgeCounts,
        model: &[ModelConstant],
        failure: Option<String>,
    ) -> Self {
        let report = Self {
            mode: CheckMode::Edges,
            threads: args.threads(),
            max_states: args.max_states(),
            model: None,
            receipt: None,
            ended: None,
            violated: Vec::new(),
            pairs: None,
            observed: None,
            edges: Some(counts),
            alpha: None,
            obligations: None,
            cover: None,
            failures: Vec::new(),
        };
        report.with_model(model).with_failure(failure)
    }

    /// The report with the distinct pairs of node and event the exploration applied and those
    /// step agreement checked. It fails unless the two are equal.
    #[must_use]
    pub fn with_pairs(mut self, applied: usize, checked: usize) -> Self {
        if checked != applied {
            self.failures.push(format!(
                "{checked} distinct pairs checked of the {applied} the exploration applied"
            ));
        }
        self.pairs = Some((applied, checked));
        self
    }

    /// The report with the constants of the model the oracle loaded, as `N = 3, ...`.
    #[must_use]
    pub fn with_model(mut self, constants: &[ModelConstant]) -> Self {
        let shown: Vec<String> = constants.iter().map(ToString::to_string).collect();
        self.model = Some(shown.join(", "));
        self
    }

    /// The report with the counts of a successor-set run. Unless it has failed already, it
    /// fails when the run compared fewer or more states than the exploration visited.
    #[must_use]
    pub fn with_edges(mut self, counts: EdgeCounts) -> Self {
        let visited = self.receipt.as_ref().map_or(0, Receipt::states);
        if self.failures.is_empty() && counts.states() != visited {
            self.failures.push(format!(
                "{} states compared of the {visited} the exploration visited",
                counts.states()
            ));
        }
        self.edges = Some(counts);
        self
    }

    /// The report with the actions step agreement was shown. It fails unless they are the
    /// actions the exploration's expanded states offered.
    #[must_use]
    pub fn with_observed(mut self, actions: usize) -> Self {
        let offered = self.receipt.as_ref().map_or(0, Receipt::events);
        if actions != offered {
            self.failures.push(format!(
                "{actions} actions shown to step agreement of the {offered} the exploration offered"
            ));
        }
        self.observed = Some(actions);
        self
    }

    /// The report with `failure`, if any: the first disagreement a check found.
    #[must_use]
    pub fn with_failure(mut self, failure: Option<String>) -> Self {
        self.failures.extend(failure);
        self
    }

    /// Records the certificate verification outcome on a covering report.
    #[must_use]
    pub fn with_certificate(mut self, certificate: Result<Duration, String>) -> Self {
        self.cover = self
            .cover
            .map(|counts| counts.with_certificate(certificate));
        self
    }

    /// Records the full-BFS comparison counts on a covering report.
    #[must_use]
    pub fn with_compare(mut self, states: usize, uncovered: usize, unreachable: usize) -> Self {
        self.cover = self
            .cover
            .map(|counts| counts.with_compare(states, uncovered, unreachable));
        self
    }

    /// Whether the run found no violated invariant and no failure.
    #[must_use]
    pub fn passes(&self) -> bool {
        self.violated.is_empty() && self.failures.is_empty()
    }

    /// What the run checked.
    #[must_use]
    pub fn mode(&self) -> CheckMode {
        self.mode
    }

    /// The constants of the model the run held the cluster to; `None` for a run without the
    /// oracle.
    #[must_use]
    pub fn model(&self) -> Option<&str> {
        self.model.as_deref()
    }

    /// How long the exploration, covering search, α or the obligations' pairs took.
    #[must_use]
    pub fn elapsed(&self) -> Option<Duration> {
        (self.receipt.as_ref().map(Receipt::elapsed))
            .or(self.cover.as_ref().map(CoverCounts::elapsed))
            .or(self.alpha.as_ref().map(|(_, elapsed)| *elapsed))
            .or(self.obligations.as_ref().map(|(_, elapsed)| *elapsed))
    }

    /// The exploration's counts; `None` for a run without an exploration.
    #[must_use]
    pub fn receipt(&self) -> Option<&Receipt> {
        self.receipt.as_ref()
    }

    /// How the exploration ended: `complete`, or at the bound it names; `None` for a run
    /// without an exploration.
    #[must_use]
    pub fn ended(&self) -> Option<&str> {
        self.ended.as_deref()
    }

    /// The invariants the exploration found violated, by name.
    #[must_use]
    pub fn violated(&self) -> &[&'static str] {
        &self.violated
    }

    /// The distinct pairs of node and event the exploration applied and those checked, after
    /// step agreement.
    #[must_use]
    pub fn pairs(&self) -> Option<(usize, usize)> {
        self.pairs
    }

    /// The actions step agreement was shown, after step agreement.
    #[must_use]
    pub fn observed(&self) -> Option<usize> {
        self.observed
    }

    /// The counts of a successor-set run.
    #[must_use]
    pub fn edges(&self) -> Option<EdgeCounts> {
        self.edges
    }

    /// The check of a run of α.
    #[must_use]
    pub fn alpha(&self) -> Option<&AlphaCheck> {
        self.alpha.as_ref().map(|(check, _)| check)
    }

    /// The check of a run of step agreement on the obligations' pairs.
    #[must_use]
    pub fn obligations(&self) -> Option<&ObligationSteps> {
        self.obligations.as_ref().map(|(steps, _)| steps)
    }

    /// The counts of a covering run.
    #[must_use]
    pub fn cover(&self) -> Option<&CoverCounts> {
        self.cover.as_ref()
    }

    /// The failures: the first disagreement, a count of pairs that falls short, an exploration
    /// that failed, or each failure of α.
    #[must_use]
    pub fn failures(&self) -> &[String] {
        &self.failures
    }
}
