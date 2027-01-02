// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Self-test entry points for `ClusterGate` (populated with `CLUSTER_CASES` in Group 4).

use std::io::Write;

use super::ClusterGate;
use crate::ReceiptError;

pub(super) fn run_covering_self_test(
    gate: &ClusterGate,
    _out: &mut impl Write,
) -> Result<u8, ReceiptError> {
    gate.check_list()?;
    Err(ReceiptError::invalid(
        "cluster self-test fixtures are not yet populated",
    ))
}

pub(super) fn run_states_self_test(
    gate: &ClusterGate,
    _out: &mut impl Write,
) -> Result<u8, ReceiptError> {
    gate.check_list()?;
    Err(ReceiptError::invalid(
        "cluster self-test fixtures are not yet populated",
    ))
}

pub(super) fn run_cluster_self_test(
    gate: &ClusterGate,
    _out: &mut impl Write,
) -> Result<u8, ReceiptError> {
    gate.check_list()?;
    Err(ReceiptError::invalid(
        "cluster self-test fixtures are not yet populated",
    ))
}
