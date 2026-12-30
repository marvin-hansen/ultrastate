// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Covering-control type synthesis and `src/utils/cover.rs` generation for check crates.

use std::collections::BTreeSet;

use super::CheckCrate;
use crate::{GeneratedCluster, RustType};

/// Owned type, value expression from `state`, and core imports for a cluster's covering control.
pub(super) struct ControlSpec {
    pub(super) ty: String,
    pub(super) expr: String,
    pub(super) imports: BTreeSet<String>,
}

/// Builds the owned control type and extractor expression for all variables of `cluster` except
/// `net_field`.
pub(super) fn control_spec(
    cluster: &GeneratedCluster,
    compute_type: &str,
    net_field: &str,
) -> ControlSpec {
    let mut types = Vec::new();
    let mut exprs = Vec::new();
    let mut imports = BTreeSet::new();
    for (field, ty, _) in cluster.variables() {
        if field == net_field {
            continue;
        }
        let is_array = matches!(ty, RustType::Array(..));
        collect_core_types(ty, is_array, &mut imports);
        types.push(type_expr(ty, compute_type, is_array));
        exprs.push(if is_array {
            format!("*state.{field}()")
        } else {
            format!("state.{field}()")
        });
    }
    let (ty, expr) = pack_tuple(&types, &exprs);
    ControlSpec { ty, expr, imports }
}

/// Builds an independent `struct TrueControl` definition and extractor directly from
/// `cluster.variables()` so `--compare` does not reuse [`control_spec`].
fn true_control_code(
    cluster: &GeneratedCluster,
    compute_type: &str,
    net_field: &str,
) -> (String, BTreeSet<String>) {
    let state = cluster.name();
    let mut fields = String::new();
    let mut inits = String::new();
    let mut imports = BTreeSet::new();
    let mut count = 0usize;
    for (field, ty, _) in cluster.variables() {
        if field == net_field {
            continue;
        }
        let is_array = matches!(ty, RustType::Array(..));
        collect_core_types(ty, is_array, &mut imports);
        let field_ty = type_expr(ty, compute_type, is_array);
        let read = if is_array {
            format!("*state.{field}()")
        } else {
            format!("state.{field}()")
        };
        fields.push_str(&format!("    f{count}: {field_ty},\n"));
        inits.push_str(&format!("        f{count}: {read},\n"));
        count += 1;
    }
    let struct_def = format!(
        "#[derive(Clone, Copy, PartialEq, Eq, Hash)]\nstruct TrueControl {{\n{fields}}}\n\n\
         fn true_control(state: &{state}) -> TrueControl {{\n    TrueControl {{\n{inits}    }}\n}}"
    );
    (struct_def, imports)
}

fn collect_core_types(ty: &RustType, is_stored: bool, imports: &mut BTreeSet<String>) {
    match ty {
        RustType::Int(_) if is_stored => {
            let _inserted = imports.insert("Int".to_owned());
        }
        RustType::Bits(_) => {
            let _inserted = imports.insert("Set".to_owned());
        }
        RustType::Enum(name)
        | RustType::Struct(name, _)
        | RustType::Union(name, _)
        | RustType::Seq(name, _, _)
        | RustType::Subset(name, _) => {
            let _inserted = imports.insert(name.clone());
        }
        RustType::Array(_, element) | RustType::Opt(element) => {
            collect_core_types(element, true, imports);
        }
        RustType::Int(_) | RustType::Bool | RustType::Unknown => {}
    }
}

fn type_expr(ty: &RustType, compute_type: &str, is_stored: bool) -> String {
    match ty {
        RustType::Int(_) if is_stored => "Int".to_owned(),
        RustType::Int(_) => compute_type.to_owned(),
        RustType::Bool => "bool".to_owned(),
        RustType::Bits(_) => "Set".to_owned(),
        RustType::Enum(name)
        | RustType::Struct(name, _)
        | RustType::Union(name, _)
        | RustType::Seq(name, _, _)
        | RustType::Subset(name, _) => name.clone(),
        RustType::Array(len, element) => {
            format!("[{}; {len}]", type_expr(element, compute_type, true))
        }
        RustType::Opt(element) => format!("Option<{}>", type_expr(element, compute_type, true)),
        RustType::Unknown => String::new(),
    }
}

fn pack_tuple(types: &[String], exprs: &[String]) -> (String, String) {
    match (types, exprs) {
        ([], []) => ("()".to_owned(), "()".to_owned()),
        ([ty], [expr]) => (ty.clone(), expr.clone()),
        _ if types.len() <= 12 => (
            format!("({})", types.join(", ")),
            format!("({})", exprs.join(", ")),
        ),
        ([head_ty, rest_ty @ ..], [head_expr, rest_expr @ ..]) => {
            let (tail_ty, tail_expr) = pack_tuple(rest_ty, rest_expr);
            (
                format!("({head_ty}, {tail_ty})"),
                format!("({head_expr}, {tail_expr})"),
            )
        }
        _ => ("()".to_owned(), "()".to_owned()),
    }
}

impl CheckCrate<'_> {
    /// Generates `src/utils/cover.rs`: runs `CoveringSearch`, optional certificate verification,
    /// and optional full-BFS `--compare` cross-checking when eligible, or returns
    /// `CheckError::CoveringIneligible` otherwise.
    pub(super) fn cover_file(&self) -> String {
        let covering = match self.cluster.covering() {
            Ok(covering) => covering,
            Err(reason) => return ineligible_cover_file(reason),
        };
        let state = self.cluster.name();
        let model = self.model_name();
        let net = covering.net_field();
        let (true_ctrl, mut core_imports) =
            true_control_code(&self.cluster, self.generated.compute_type(), net);
        let _action = core_imports.insert("Action".to_owned());
        let _state = core_imports.insert(state.to_owned());
        let core_use = core_imports.into_iter().collect::<Vec<_>>().join(", ");
        let header = cover_header(&self.core, &core_use, &model, &true_ctrl);
        let run_fn = cover_run_fn(&model);
        let observer = compare_observer_code(&model, state, net);
        let compare = compare_full_bfs_fn(&model, state);
        let helpers = compare_helpers_fn(&model, state);
        format!("{header}\n{run_fn}\n{observer}\n{compare}\n{helpers}")
    }
}

fn ineligible_cover_file(reason: &str) -> String {
    format!(
        "//! Covering search is unavailable for this crate.\n\n\
         use crate::{{CheckArgs, CheckError, CheckReport}};\n\n\
         /// Refuses covering search because covering is unavailable.\n\
         pub(crate) fn run(_args: &CheckArgs) -> Result<CheckReport, CheckError> {{\n    \
             Err(CheckError::CoveringIneligible({reason:?}.to_owned()))\n\
         }}\n"
    )
}

fn cover_header(core: &str, core_use: &str, model: &str, true_ctrl: &str) -> String {
    format!(
        "//! Covering search, optional certificate verification, and full-BFS comparison.\n\n\
         use std::collections::{{BTreeSet, HashMap}};\n\
         use std::sync::atomic::{{AtomicBool, AtomicUsize, Ordering}};\n\
         use std::sync::{{Arc, Mutex}};\n\
         use std::time::Instant;\n\n\
         use {core}::{{{core_use}}};\n\
         use ultrastate_sweep::{{\n    \
             CheckerBuilder, Covering, CoveringReport, CoveringSearch, ExpansionObserver, \
             SweepError,\n\
         }};\n\n\
         use crate::{{{model}, CheckArgs, CheckError, CheckReport}};\n\n\
         {true_ctrl}\n"
    )
}

fn cover_run_fn(model: &str) -> String {
    format!(
        "/// Runs covering search according to `args`.\n\
         pub(crate) fn run(args: &CheckArgs) -> Result<CheckReport, CheckError> {{\n    \
             let model = {model}::default();\n    \
             let search = CoveringSearch::new(model).threads(args.threads());\n    \
             let search = match args.max_states() {{\n        \
                 Some(max) => search.max_states(max),\n        \
                 None => search,\n    \
             }};\n    \
             let report = match search.run() {{\n        \
                 Ok(report) => report,\n        \
                 Err(SweepError::Bounded {{ bound, receipt }}) => {{\n            \
                     return Ok(CheckReport::of_cover_bounded(args, format!(\"at {{bound}}\"), receipt));\n        \
                 }}\n        \
                 Err(error) => {{\n            \
                     return Ok(CheckReport::of_cover_failed(\n                \
                         args,\n                \
                         format!(\"the covering search failed: {{error}}\"),\n            \
                     ));\n        \
                 }}\n    \
             }};\n    \
             let mut check = CheckReport::of_cover(args, &report);\n    \
             if args.verify_certificate() {{\n        \
                 let started = Instant::now();\n        \
                 match report.verify(&model) {{\n            \
                     Ok(()) => check = check.with_certificate(Ok(started.elapsed())),\n            \
                     Err(error) => {{\n                \
                         let message = error.to_string();\n                \
                         check = check\n                    \
                             .with_certificate(Err(message.clone()))\n                    \
                             .with_failure(Some(format!(\"certificate verification failed: {{message}}\")));\n            \
                     }}\n        \
                 }}\n    \
             }}\n    \
             if args.compare() {{\n        \
                 check = compare_with_full_bfs(args, model, &report, check);\n    \
             }}\n    \
             Ok(check)\n\
         }}\n"
    )
}

fn compare_observer_code(model: &str, state: &str, net: &str) -> String {
    format!(
        "struct CompareState {{\n    \
             by_control: HashMap<TrueControl, Vec<{state}>>,\n    \
             kept_seen: HashMap<{state}, AtomicBool>,\n    \
             uncovered: AtomicUsize,\n    \
             first_uncovered: Mutex<Option<{state}>>,\n\
         }}\n\n\
         #[derive(Clone)]\n\
         struct CompareObserver(Arc<CompareState>);\n\n\
         impl ExpansionObserver<{model}> for CompareObserver {{\n    \
             fn expanded(&self, _model: &{model}, state: &{state}, _actions: &[Action]) {{\n        \
                 if let Some(flag) = self.0.kept_seen.get(state) {{\n            \
                     flag.store(true, Ordering::Relaxed);\n        \
                 }}\n        \
                 let control = true_control(state);\n        \
                 let covered = self.0.by_control.get(&control).is_some_and(|bucket| {{\n            \
                     bucket.iter().any(|kept| true_covers(kept, state))\n        \
                 }});\n        \
                 if !covered {{\n            \
                     let _prev = self.0.uncovered.fetch_add(1, Ordering::Relaxed);\n            \
                     if let Ok(mut first) = self.0.first_uncovered.lock() {{\n                \
                         if first.is_none() {{\n                    \
                             *first = Some(*state);\n                \
                         }}\n            \
                     }}\n        \
                 }}\n    \
             }}\n\
         }}\n\n\
         fn true_covers(a: &{state}, b: &{state}) -> bool {{\n    \
             b.{net}().iter().all(|m| a.{net}().contains(m))\n\
         }}\n"
    )
}

fn compare_full_bfs_fn(model: &str, state: &str) -> String {
    format!(
        "fn compare_with_full_bfs(\n    \
             args: &CheckArgs,\n    \
             model: {model},\n    \
             report: &CoveringReport<{state}, Action>,\n    \
             mut check: CheckReport,\n\
         ) -> CheckReport {{\n    \
             let shared = build_compare_state(report.kept());\n    \
             let checker = CheckerBuilder::new({model}::default())\n        \
                 .threads(args.threads())\n        \
                 .observer(CompareObserver(Arc::clone(&shared)))\n        \
                 .spawn_bfs()\n        \
                 .join();\n    \
             let bfs_states = match checker.outcome() {{\n        \
                 Ok(receipt) => receipt.states(),\n        \
                 Err(error) => {{\n            \
                     check = check.with_failure(Some(format!(\n                \
                         \"the full exploration for --compare failed: {{error}}\"\n            \
                     )));\n            \
                     checker.receipt().states()\n        \
                 }}\n    \
             }};\n    \
             let uncovered = check_uncovered(&shared, &mut check);\n    \
             let unreachable = check_unreachable(report.kept(), &shared, &mut check);\n    \
             check_verdicts(model, &checker, report, &mut check);\n    \
             check.with_compare(bfs_states, uncovered, unreachable)\n\
         }}\n\n\
         fn build_compare_state(kept_states: &[{state}]) -> Arc<CompareState> {{\n    \
             let mut by_control: HashMap<TrueControl, Vec<{state}>> = HashMap::new();\n    \
             let mut kept_seen: HashMap<{state}, AtomicBool> = HashMap::with_capacity(kept_states.len());\n    \
             for kept in kept_states {{\n        \
                 by_control.entry(true_control(kept)).or_default().push(*kept);\n        \
                 let _old = kept_seen.insert(*kept, AtomicBool::new(false));\n    \
             }}\n    \
             Arc::new(CompareState {{\n        \
                 by_control,\n        \
                 kept_seen,\n        \
                 uncovered: AtomicUsize::new(0),\n        \
                 first_uncovered: Mutex::new(None),\n    \
             }})\n\
         }}\n"
    )
}

fn compare_helpers_fn(model: &str, state: &str) -> String {
    format!(
        "fn check_uncovered(shared: &CompareState, check: &mut CheckReport) -> usize {{\n    \
             let uncovered = shared.uncovered.load(Ordering::Relaxed);\n    \
             if uncovered > 0 {{\n        \
                 let first = shared.first_uncovered.lock().ok().and_then(|guard| *guard);\n        \
                 let detail = first.map_or_else(String::new, |s| format!(\": {{s:?}}\"));\n        \
                 *check = check.clone().with_failure(Some(format!(\n            \
                     \"{{uncovered}} reachable states are not covered by any kept state{{detail}}\"\n        \
                 )));\n    \
             }}\n    \
             uncovered\n\
         }}\n\n\
         fn check_unreachable(\n    \
             kept_states: &[{state}],\n    \
             shared: &CompareState,\n    \
             check: &mut CheckReport,\n\
         ) -> usize {{\n    \
             let mut unreachable = 0usize;\n    \
             let mut first_unreachable: Option<{state}> = None;\n    \
             for kept in kept_states {{\n        \
                 if shared.kept_seen.get(kept).is_some_and(|flag| !flag.load(Ordering::Relaxed)) {{\n            \
                     unreachable += 1;\n            \
                     if first_unreachable.is_none() {{\n                \
                         first_unreachable = Some(*kept);\n            \
                     }}\n        \
                 }}\n    \
             }}\n    \
             if unreachable > 0 {{\n        \
                 let detail = first_unreachable.map_or_else(String::new, |s| format!(\": {{s:?}}\"));\n        \
                 *check = check.clone().with_failure(Some(format!(\n            \
                     \"{{unreachable}} kept states were not reached by full BFS{{detail}}\"\n        \
                 )));\n    \
             }}\n    \
             unreachable\n\
         }}\n\n\
         fn check_verdicts(\n    \
             model: {model},\n    \
             checker: &ultrastate_sweep::Checker<{model}>,\n    \
             report: &CoveringReport<{state}, Action>,\n    \
             check: &mut CheckReport,\n\
         ) {{\n    \
             let bfs_violated: BTreeSet<&'static str> = checker.discoveries().into_keys().collect();\n    \
             let cover_violated: BTreeSet<&'static str> = report.violations().iter().map(|(n, _)| *n).collect();\n    \
             let preserved: BTreeSet<&'static str> = model.preserved().into_iter().collect();\n    \
             for name in &preserved {{\n        \
                 if bfs_violated.contains(name) != cover_violated.contains(name) {{\n            \
                     *check = check.clone().with_failure(Some(format!(\n                \
                         \"preserved property {{name}} verdict differs: full BFS violated={{}}, covering violated={{}}\",\n                \
                         bfs_violated.contains(name),\n                \
                         cover_violated.contains(name)\n            \
                     )));\n        \
                 }}\n    \
             }}\n    \
             for name in &cover_violated {{\n        \
                 if !bfs_violated.contains(name) {{\n            \
                     *check = check.clone().with_failure(Some(format!(\n                \
                         \"covering reported violation of {{name}} not found by full BFS\"\n            \
                     )));\n        \
                 }}\n    \
             }}\n\
         }}\n"
    )
}

#[cfg(test)]
#[path = "../../../tests/types/check_crate/check_crate_cover_unit_tests.rs"]
mod check_crate_cover_unit_tests;
