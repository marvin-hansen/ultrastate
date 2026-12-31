// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! `StateXOK`: the unfolded `TypeOK` conjunct of every variable of `StateX`, in `State` field
//! order.

use crate::RocqError;
use crate::types::printer::Printer;
use crate::types::spec_file::{conjunction, defined};
use crate::types::translation::Translation;

/// Emits `StateXOK (sx : StateX) : Prop` in `State` field order, refusing any variable for which
/// `TypeOK` has no `v \in S` or `v \subseteq S` conjunct.
pub(super) fn text(translation: &Translation, printer: &Printer<'_>) -> Result<String, RocqError> {
    let mut parts = Vec::with_capacity(translation.variables.len());
    for variable in &translation.variables {
        let wanted = format!("TypeOK_{}", variable.name);
        let Some(conjunct) = translation.typing.iter().find(|item| item.name == wanted) else {
            let what = format!(
                "the variable {}, for which TypeOK has no conjunct {} \\in S or {} \\subseteq S",
                variable.name, variable.name, variable.name
            );
            return Err(RocqError::new(&what, None));
        };
        parts.push(printer.proposition(&conjunct.term));
    }
    let body = conjunction(parts);
    Ok(format!(
        "(* The domain of each variable of StateX, unfolded in State order. *)\n{}",
        defined("StateXOK (sx : StateX) : Prop", body)
    ))
}
