// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Certificate verification for a covering report.

use crate::{verify_covering_certificate, Covering, CoveringReport, SweepError};
use std::fmt;

impl<State, Action> CoveringReport<State, Action> {
    /// Independently verifies that this report's kept states form a valid covering certificate for
    /// `model`.
    ///
    /// Delegates to [`verify_covering_certificate`], checking [`CoveringReport::covered`]
    /// unconditionally (violated properties are already excluded from `covered`) and applying the
    /// symmetry representative that this search used.
    ///
    /// # Errors
    ///
    /// Returns [`SweepError::InvalidCertificate`] naming the failed check and offending state.
    pub fn verify<M>(&self, model: &M) -> Result<(), SweepError>
    where
        M: Covering<State = State, Action = Action>,
        State: fmt::Debug,
    {
        verify_covering_certificate(model, &self.kept, &self.covered, true, self.symmetry)
    }
}
