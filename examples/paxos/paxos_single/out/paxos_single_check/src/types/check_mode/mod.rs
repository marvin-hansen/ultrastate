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
// Content:    sha256 0bcfa605ff4b7620ee1855d278791ed8bf297587c592efde47251a574b9bee9d

//! The type `CheckMode`.

/// What a run checks: one check, or, for a receipt, all of them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CheckMode {
    /// The exploration alone, with the invariants the core translates.
    Plain,
    /// Covering search, keeping only states not covered by another state of equal control.
    Cover,
    /// Step agreement: each distinct pair of node and event applied, against `Step`.
    Steps,
    /// Successor sets: each expanded state's successors, against `Next`.
    Edges,
    /// Step agreement on each pair the obligations admit, without an exploration.
    ObligationSteps,
    /// α on its own, without an exploration: equality with `InitNode`, and injectivity over
    /// every value of each type of at most 2^16 values.
    Alpha,
    /// Every check that establishes a claim of the receipt, each run in full.
    Receipt,
}

impl CheckMode {
    /// The mode named `name`: `plain`, `cover`, `steps`, `edges`, `obligation_steps`, `alpha` or
    /// `receipt`.
    #[must_use]
    pub fn named(name: &str) -> Option<Self> {
        match name {
            "plain" => Some(Self::Plain),
            "cover" => Some(Self::Cover),
            "steps" => Some(Self::Steps),
            "edges" => Some(Self::Edges),
            "obligation_steps" => Some(Self::ObligationSteps),
            "alpha" => Some(Self::Alpha),
            "receipt" => Some(Self::Receipt),
            _ => None,
        }
    }

    /// The mode's name.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Plain => "plain",
            Self::Cover => "cover",
            Self::Steps => "steps",
            Self::Edges => "edges",
            Self::ObligationSteps => "obligation_steps",
            Self::Alpha => "alpha",
            Self::Receipt => "receipt",
        }
    }
}
