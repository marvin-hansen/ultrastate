// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use tla_tools_resolve::VarId;

use crate::Stuttering;

/// Covering-eligibility result for one history variable of a cluster specification.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HistoryCovering {
    var: VarId,
    name: String,
    stuttering: Stuttering,
}

impl HistoryCovering {
    pub(crate) fn new(var: VarId, name: String, stuttering: Stuttering) -> Self {
        Self {
            var,
            name,
            stuttering,
        }
    }

    /// The history variable's identifier in the resolved specification.
    #[must_use]
    pub fn var(&self) -> VarId {
        self.var
    }

    /// The history variable's name.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// How the variable's update establishes stuttering invariance.
    #[must_use]
    pub fn stuttering(&self) -> Stuttering {
        self.stuttering
    }
}
