// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! End-to-end validation harnesses pairing `ultrastate_sim` (`Cluster`,
//! `IoQueue`, `ScriptedPeer`) with `ultrastate_sweep` (`explore_cloned`,
//! `LinearizabilityTester`).

#[cfg(test)]
mod cluster_linearizability_tests;
#[cfg(test)]
mod rules_codec;
#[cfg(test)]
mod rules_tests;
