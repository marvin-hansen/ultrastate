// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-30 04:47:00 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/paxos/paxos_single/spec/SynodPriest.tla
// Inputs:     sha256 678ed0989fe3ff484990a865a77d2e6439fc2914a35d457492ea32a926c2b8b2
// Commit:     65ff988fd01a (for information)
// Model:      N = 3, MaxBallot = 1, MaxDecree = 1, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=paxos_single examples/paxos/paxos_single/spec examples/paxos/paxos_single/spec/config/MCSynodCluster.cfg examples/paxos/paxos_single/out
// Content:    sha256 2befa2bbc67682cfae0e6caa34a9a0d9892696627149472923ce634eadc8b6cc

//! Covering search, optional certificate verification, and full-BFS comparison.

use std::collections::{BTreeSet, HashMap};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Instant;

use paxos_single::{Action, BallotDecreeSet, Node, SynodCluster};
use ultrastate_sweep::{
    CheckerBuilder, Covering, CoveringReport, CoveringSearch, ExpansionObserver, SweepError,
};

use crate::{CheckArgs, CheckError, CheckReport, SynodClusterModel};

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct TrueControl {
    f0: [Node; 3],
    f1: [BallotDecreeSet; 3],
}

fn true_control(state: &SynodCluster) -> TrueControl {
    TrueControl {
        f0: *state.nodes(),
        f1: *state.votes(),
    }
}

/// Runs covering search according to `args`.
pub(crate) fn run(args: &CheckArgs) -> Result<CheckReport, CheckError> {
    let model = SynodClusterModel::default();
    let search = CoveringSearch::new(model).threads(args.threads());
    let search = match args.max_states() {
        Some(max) => search.max_states(max),
        None => search,
    };
    let report = match search.run() {
        Ok(report) => report,
        Err(SweepError::Bounded { bound, receipt }) => {
            return Ok(CheckReport::of_cover_bounded(
                args,
                format!("at {bound}"),
                receipt,
            ));
        }
        Err(error) => {
            return Ok(CheckReport::of_cover_failed(
                args,
                format!("the covering search failed: {error}"),
            ));
        }
    };
    let mut check = CheckReport::of_cover(args, &report);
    if args.verify_certificate() {
        let started = Instant::now();
        match report.verify(&model) {
            Ok(()) => check = check.with_certificate(Ok(started.elapsed())),
            Err(error) => {
                let message = error.to_string();
                check = check
                    .with_certificate(Err(message.clone()))
                    .with_failure(Some(format!("certificate verification failed: {message}")));
            }
        }
    }
    if args.compare() {
        check = compare_with_full_bfs(args, model, &report, check);
    }
    Ok(check)
}

struct CompareState {
    by_control: HashMap<TrueControl, Vec<SynodCluster>>,
    kept_seen: HashMap<SynodCluster, AtomicBool>,
    uncovered: AtomicUsize,
    first_uncovered: Mutex<Option<SynodCluster>>,
}

#[derive(Clone)]
struct CompareObserver(Arc<CompareState>);

impl ExpansionObserver<SynodClusterModel> for CompareObserver {
    fn expanded(&self, _model: &SynodClusterModel, state: &SynodCluster, _actions: &[Action]) {
        if let Some(flag) = self.0.kept_seen.get(state) {
            flag.store(true, Ordering::Relaxed);
        }
        let control = true_control(state);
        let covered = self
            .0
            .by_control
            .get(&control)
            .is_some_and(|bucket| bucket.iter().any(|kept| true_covers(kept, state)));
        if !covered {
            let _prev = self.0.uncovered.fetch_add(1, Ordering::Relaxed);
            if let Ok(mut first) = self.0.first_uncovered.lock() {
                if first.is_none() {
                    *first = Some(*state);
                }
            }
        }
    }
}

fn true_covers(a: &SynodCluster, b: &SynodCluster) -> bool {
    b.net().iter().all(|m| a.net().contains(m))
}

fn compare_with_full_bfs(
    args: &CheckArgs,
    model: SynodClusterModel,
    report: &CoveringReport<SynodCluster, Action>,
    mut check: CheckReport,
) -> CheckReport {
    let shared = build_compare_state(report.kept());
    let checker = CheckerBuilder::new(SynodClusterModel::default())
        .threads(args.threads())
        .observer(CompareObserver(Arc::clone(&shared)))
        .spawn_bfs()
        .join();
    let bfs_states = match checker.outcome() {
        Ok(receipt) => receipt.states(),
        Err(error) => {
            check = check.with_failure(Some(format!(
                "the full exploration for --compare failed: {error}"
            )));
            checker.receipt().states()
        }
    };
    let uncovered = check_uncovered(&shared, &mut check);
    let unreachable = check_unreachable(report.kept(), &shared, &mut check);
    check_verdicts(model, &checker, report, &mut check);
    check.with_compare(bfs_states, uncovered, unreachable)
}

fn build_compare_state(kept_states: &[SynodCluster]) -> Arc<CompareState> {
    let mut by_control: HashMap<TrueControl, Vec<SynodCluster>> = HashMap::new();
    let mut kept_seen: HashMap<SynodCluster, AtomicBool> =
        HashMap::with_capacity(kept_states.len());
    for kept in kept_states {
        by_control
            .entry(true_control(kept))
            .or_default()
            .push(*kept);
        let _old = kept_seen.insert(*kept, AtomicBool::new(false));
    }
    Arc::new(CompareState {
        by_control,
        kept_seen,
        uncovered: AtomicUsize::new(0),
        first_uncovered: Mutex::new(None),
    })
}

fn check_uncovered(shared: &CompareState, check: &mut CheckReport) -> usize {
    let uncovered = shared.uncovered.load(Ordering::Relaxed);
    if uncovered > 0 {
        let first = shared.first_uncovered.lock().ok().and_then(|guard| *guard);
        let detail = first.map_or_else(String::new, |s| format!(": {s:?}"));
        *check = check.clone().with_failure(Some(format!(
            "{uncovered} reachable states are not covered by any kept state{detail}"
        )));
    }
    uncovered
}

fn check_unreachable(
    kept_states: &[SynodCluster],
    shared: &CompareState,
    check: &mut CheckReport,
) -> usize {
    let mut unreachable = 0usize;
    let mut first_unreachable: Option<SynodCluster> = None;
    for kept in kept_states {
        if shared
            .kept_seen
            .get(kept)
            .is_some_and(|flag| !flag.load(Ordering::Relaxed))
        {
            unreachable += 1;
            if first_unreachable.is_none() {
                first_unreachable = Some(*kept);
            }
        }
    }
    if unreachable > 0 {
        let detail = first_unreachable.map_or_else(String::new, |s| format!(": {s:?}"));
        *check = check.clone().with_failure(Some(format!(
            "{unreachable} kept states were not reached by full BFS{detail}"
        )));
    }
    unreachable
}

fn check_verdicts(
    model: SynodClusterModel,
    checker: &ultrastate_sweep::Checker<SynodClusterModel>,
    report: &CoveringReport<SynodCluster, Action>,
    check: &mut CheckReport,
) {
    let bfs_violated: BTreeSet<&'static str> = checker.discoveries().into_keys().collect();
    let cover_violated: BTreeSet<&'static str> =
        report.violations().iter().map(|(n, _)| *n).collect();
    let preserved: BTreeSet<&'static str> = model.preserved().into_iter().collect();
    for name in &preserved {
        if bfs_violated.contains(name) != cover_violated.contains(name) {
            *check = check.clone().with_failure(Some(format!(
                "preserved property {name} verdict differs: full BFS violated={}, covering violated={}",
                bfs_violated.contains(name),
                cover_violated.contains(name)
            )));
        }
    }
    for name in &cover_violated {
        if !bfs_violated.contains(name) {
            *check = check.clone().with_failure(Some(format!(
                "covering reported violation of {name} not found by full BFS"
            )));
        }
    }
}
