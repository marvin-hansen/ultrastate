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
// Content:    sha256 f022732c9811d97b925ac78a02e824e83cf2c2f9420a7c4642f7a6bd69d6c435

//! The type `CoverCounts`.

use std::time::Duration;

use ultrastate_sweep::{CoveringReport, Receipt};

/// The counts and verification outcomes of a `cover` run.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CoverCounts {
    kept: Option<usize>,
    visited: usize,
    expanded: Option<usize>,
    controls: Option<usize>,
    events: usize,
    steps: usize,
    depth: usize,
    elapsed: Duration,
    symmetry: bool,
    covered: Vec<&'static str>,
    not_covered: Vec<&'static str>,
    certificate: Option<Result<Duration, String>>,
    compare: Option<(usize, usize, usize)>,
}

impl CoverCounts {
    /// Counts taken from a completed covering search `report`.
    #[must_use]
    pub fn from_report<S, A>(report: &CoveringReport<S, A>) -> Self {
        let receipt = report.receipt();
        Self {
            kept: Some(report.kept().len()),
            visited: report.visited(),
            expanded: Some(report.expanded()),
            controls: Some(report.controls()),
            events: receipt.events(),
            steps: receipt.steps(),
            depth: receipt.depth(),
            elapsed: receipt.elapsed(),
            symmetry: report.uses_symmetry(),
            covered: report.covered().to_vec(),
            not_covered: report.not_covered().to_vec(),
            certificate: None,
            compare: None,
        }
    }

    /// Counts taken from a bounded covering search `receipt`.
    #[must_use]
    pub fn from_receipt(receipt: Receipt) -> Self {
        Self {
            kept: None,
            visited: receipt.states(),
            expanded: None,
            controls: None,
            events: receipt.events(),
            steps: receipt.steps(),
            depth: receipt.depth(),
            elapsed: receipt.elapsed(),
            symmetry: false,
            covered: Vec::new(),
            not_covered: Vec::new(),
            certificate: None,
            compare: None,
        }
    }

    /// Records the certificate verification outcome.
    #[must_use]
    pub fn with_certificate(mut self, certificate: Result<Duration, String>) -> Self {
        self.certificate = Some(certificate);
        self
    }

    /// Records the full-BFS comparison counts: `(states, uncovered, unreachable)`.
    #[must_use]
    pub fn with_compare(mut self, states: usize, uncovered: usize, unreachable: usize) -> Self {
        self.compare = Some((states, uncovered, unreachable));
        self
    }

    /// Number of kept states when the search completed.
    #[must_use]
    pub const fn kept(&self) -> Option<usize> {
        self.kept
    }

    /// Number of visited states (those not covered when first reached).
    #[must_use]
    pub const fn visited(&self) -> usize {
        self.visited
    }

    /// Number of expanded states when the search completed.
    #[must_use]
    pub const fn expanded(&self) -> Option<usize> {
        self.expanded
    }

    /// Number of distinct non-empty controls when the search completed.
    #[must_use]
    pub const fn controls(&self) -> Option<usize> {
        self.controls
    }

    /// Number of actions offered by expanded states.
    #[must_use]
    pub const fn events(&self) -> usize {
        self.events
    }

    /// Number of in-bounds steps taken.
    #[must_use]
    pub const fn steps(&self) -> usize {
        self.steps
    }

    /// Longest path depth followed.
    #[must_use]
    pub const fn depth(&self) -> usize {
        self.depth
    }

    /// Elapsed search time.
    #[must_use]
    pub const fn elapsed(&self) -> Duration {
        self.elapsed
    }

    /// Whether symmetry canonicalization was used.
    #[must_use]
    pub const fn symmetry(&self) -> bool {
        self.symmetry
    }

    /// Preserved properties that no kept state violated.
    #[must_use]
    pub fn covered(&self) -> &[&'static str] {
        &self.covered
    }

    /// Non-preserved properties that no kept state violated.
    #[must_use]
    pub fn not_covered(&self) -> &[&'static str] {
        &self.not_covered
    }

    /// Certificate verification outcome, if `--verify-certificate` was requested.
    #[must_use]
    pub fn certificate(&self) -> Option<&Result<Duration, String>> {
        self.certificate.as_ref()
    }

    /// Full-BFS comparison counts `(states, uncovered, unreachable)`, if `--compare` ran.
    #[must_use]
    pub const fn compare(&self) -> Option<(usize, usize, usize)> {
        self.compare
    }
}
