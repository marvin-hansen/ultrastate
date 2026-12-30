// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Covering metadata attached to an eligible [`GeneratedCluster`](crate::GeneratedCluster).

/// Static covering metadata for a generated cluster that passed
/// [`CoveringEligibility`](ultrastate_tla::CoveringEligibility) and the configuration override
/// check.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GeneratedCovering {
    net_field: String,
    preserved: Vec<String>,
    not_covered: Vec<String>,
    still_method: Option<String>,
}

impl GeneratedCovering {
    pub(crate) fn new(
        net_field: String,
        preserved: Vec<String>,
        not_covered: Vec<String>,
        still_method: Option<String>,
    ) -> Self {
        Self {
            net_field,
            preserved,
            not_covered,
            still_method,
        }
    }

    /// The state struct's field name for the monotonic network variable.
    #[must_use]
    pub fn net_field(&self) -> &str {
        &self.net_field
    }

    /// The translated `always` claims that never read the network.
    #[must_use]
    pub fn preserved(&self) -> &[String] {
        &self.preserved
    }

    /// The translated `always` claims that read the network.
    #[must_use]
    pub fn not_covered(&self) -> &[String] {
        &self.not_covered
    }

    /// The name of the generated stuttering-invariance predicate when any history variable is
    /// classified as `Stuttering::Checked`.
    #[must_use]
    pub fn still_method(&self) -> Option<&str> {
        self.still_method.as_deref()
    }
}
