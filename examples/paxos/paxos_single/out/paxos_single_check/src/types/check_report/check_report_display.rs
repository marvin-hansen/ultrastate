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
// Content:    sha256 3854e3fa41eeb0d9c44482a2c1c38c62ff5ed7737507c36cfe19c41aaa7aa5ca

//! The lines of a `CheckReport`: one `name: value` per line, in a fixed order.

use std::fmt;
use std::time::Duration;

use ultrastate_sweep::Receipt;

use crate::{AlphaCheck, CheckReport, CoverCounts, ObligationSteps};

impl fmt::Display for CheckReport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "mode: {}", self.mode.name())?;
        if let Some(model) = &self.model {
            writeln!(f, "model: {model}")?;
        }
        if let Some(r) = &self.receipt {
            self.explored(f, r)?;
        }
        if let Some(c) = &self.cover {
            self.covered(f, c)?;
        } else if self.mode == crate::CheckMode::Cover {
            if let Some(ended) = &self.ended {
                writeln!(f, "ended: {ended}")?;
            }
        }
        if let Some((applied, checked)) = self.pairs {
            writeln!(f, "pairs applied: {applied}")?;
            writeln!(f, "pairs checked: {checked}")?;
        }
        if let Some(actions) = self.observed {
            writeln!(f, "actions observed: {actions}")?;
        }
        if let Some(e) = self.edges {
            writeln!(f, "states compared: {}", e.states())?;
            writeln!(f, "edges generated: {}", e.generated())?;
            writeln!(f, "edges generated distinct: {}", e.generated_distinct())?;
            writeln!(f, "edges tla-rs: {}", e.spec())?;
            writeln!(f, "edges tla-rs distinct: {}", e.spec_distinct())?;
        }
        if let Some((check, elapsed)) = &self.alpha {
            alpha(f, check, *elapsed)?;
        }
        if let Some((steps, elapsed)) = &self.obligations {
            writeln!(f, "threads: {}", self.threads)?;
            obligations(f, steps, *elapsed)?;
        }
        for failure in &self.failures {
            writeln!(f, "failure: {}", failure.replace('\n', "\n  "))?;
        }
        let verdict = if self.passes() { "pass" } else { "fail" };
        write!(f, "verdict: {verdict}")
    }
}

impl CheckReport {
    /// The lines of the exploration, whose counts are `r`.
    fn explored(&self, f: &mut fmt::Formatter<'_>, r: &Receipt) -> fmt::Result {
        writeln!(f, "threads: {}", self.threads)?;
        match self.max_states {
            Some(max) => writeln!(f, "max states: {max}")?,
            None => writeln!(f, "max states: none")?,
        }
        writeln!(f, "ended: {}", self.ended.as_deref().unwrap_or("-"))?;
        writeln!(f, "states: {}", r.states())?;
        writeln!(f, "events: {}", r.events())?;
        writeln!(f, "steps: {}", r.steps())?;
        writeln!(f, "depth: {}", r.depth())?;
        writeln!(f, "seconds: {:.3}", r.elapsed().as_secs_f64())?;
        if self.violated.is_empty() {
            writeln!(f, "violated: none")
        } else {
            writeln!(f, "violated: {}", self.violated.join(", "))
        }
    }

    /// The lines of a covering search, whose counts are `c`.
    fn covered(&self, f: &mut fmt::Formatter<'_>, c: &CoverCounts) -> fmt::Result {
        writeln!(f, "threads: {}", self.threads)?;
        match self.max_states {
            Some(max) => writeln!(f, "max states: {max}")?,
            None => writeln!(f, "max states: none")?,
        }
        writeln!(f, "ended: {}", self.ended.as_deref().unwrap_or("-"))?;
        if let Some(kept) = c.kept() {
            writeln!(f, "kept: {kept}")?;
        }
        writeln!(f, "visited: {}", c.visited())?;
        if let Some(expanded) = c.expanded() {
            writeln!(f, "expanded: {expanded}")?;
        }
        if let Some(controls) = c.controls() {
            writeln!(f, "controls: {controls}")?;
        }
        writeln!(f, "events: {}", c.events())?;
        writeln!(f, "steps: {}", c.steps())?;
        writeln!(f, "depth: {}", c.depth())?;
        let symmetry = if c.symmetry() { "yes" } else { "no" };
        writeln!(f, "symmetry: {symmetry}")?;
        writeln!(f, "seconds: {:.3}", c.elapsed().as_secs_f64())?;
        writeln!(f, "covered: {}", list_or_none(c.covered()))?;
        writeln!(f, "not covered: {}", list_or_none(c.not_covered()))?;
        writeln!(f, "violated: {}", list_or_none(&self.violated))?;
        match c.certificate() {
            None => writeln!(f, "certificate: not run")?,
            Some(Ok(elapsed)) => {
                writeln!(f, "certificate: verified")?;
                writeln!(f, "verify seconds: {:.3}", elapsed.as_secs_f64())?;
            }
            Some(Err(_)) => writeln!(f, "certificate: failed")?,
        }
        if let Some((states, uncovered, unreachable)) = c.compare() {
            writeln!(f, "compare states: {states}")?;
            writeln!(f, "compare uncovered: {uncovered}")?;
            writeln!(f, "compare unreachable: {unreachable}")?;
        }
        Ok(())
    }
}

fn list_or_none(items: &[&str]) -> String {
    if items.is_empty() {
        "none".to_owned()
    } else {
        items.join(", ")
    }
}

/// The lines of `check`, a run of α that took `elapsed`: the node ids compared with `InitNode`,
/// a `type` line per type enumerated, a `skipped` line per type not, and the time.
fn alpha(f: &mut fmt::Formatter<'_>, check: &AlphaCheck, elapsed: Duration) -> fmt::Result {
    writeln!(f, "init nodes: {}", check.init_nodes_compared())?;
    for count in check.counts() {
        writeln!(f, "type {count}")?;
    }
    for (name, reason) in check.skipped() {
        writeln!(f, "skipped {name}: {reason}")?;
    }
    writeln!(f, "seconds: {:.3}", elapsed.as_secs_f64())
}

/// The lines of `steps`, a run of step agreement on the obligations' pairs that took `elapsed`:
/// the pairs admitted, of each kind, checked and agreeing, an `arm` line per arm, and the time.
fn obligations(
    f: &mut fmt::Formatter<'_>,
    steps: &ObligationSteps,
    elapsed: Duration,
) -> fmt::Result {
    let arms = steps.arms();
    writeln!(f, "pairs admitted: {}", steps.admitted())?;
    writeln!(
        f,
        "pairs exact: {}",
        arms.iter().map(|a| a.exact()).sum::<u64>()
    )?;
    writeln!(
        f,
        "pairs refilled: {}",
        arms.iter().map(|a| a.refilled()).sum::<u64>()
    )?;
    writeln!(
        f,
        "pairs represented: {}",
        arms.iter().map(|a| a.represented()).sum::<u64>()
    )?;
    writeln!(
        f,
        "pairs abstracted: {}",
        arms.iter().map(|a| a.abstracted()).sum::<u128>()
    )?;
    writeln!(
        f,
        "pairs sampled: {}",
        arms.iter().map(|a| a.sampled()).sum::<u64>()
    )?;
    writeln!(f, "pairs checked: {}", steps.checked())?;
    writeln!(f, "pairs agreeing: {}", steps.agreeing())?;
    writeln!(
        f,
        "pairs of every class: {}",
        steps.classes().iter().sum::<u64>()
    )?;
    for reads in steps.reads().arms() {
        let fields: Vec<&str> = reads.fields().iter().map(String::as_str).collect();
        writeln!(f, "reads {}: {}", reads.tag(), fields.join(", "))?;
    }
    for a in arms {
        writeln!(
            f,
            "arm {}: exact {}, refilled {}, represented {}, abstracted {}, sampled {}",
            a.tag(),
            a.exact(),
            a.refilled(),
            a.represented(),
            a.abstracted(),
            a.sampled()
        )?;
    }
    writeln!(f, "seconds: {:.3}", elapsed.as_secs_f64())
}
