// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Printing and parsing `Proof.Spec.State` from Rocq without reading `Spec.v` text.

use super::spec_text::arrows;

/// One field of `Proof.Spec.State` as Rocq printed it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(in crate::types::rocq_gate) struct StateField {
    name: String,
    is_set: bool,
}

impl StateField {
    pub(super) fn name(&self) -> &str {
        &self.name
    }

    pub(super) const fn is_set(&self) -> bool {
        self.is_set
    }
}

/// The probe file that prints `Proof.Spec.State` with full qualification.
pub(in crate::types::rocq_gate) const fn probe_text() -> &'static str {
    "From Proof Require Spec.\n\
     Set Printing Fully Qualified.\n\
     Set Printing Width 100000.\n\
     Set Printing Depth 100000.\n\
     Print Proof.Spec.State.\n"
}

/// Parses the output of [`probe_text`] into the ordered fields of `Record State`.
///
/// Refuses a `State` that is not a `Record`, takes parameters, has zero fields, or has a field
/// that is neither a plain value nor a set `T -> Prop`.
pub(in crate::types::rocq_gate) fn parse(output: &str) -> Result<Vec<StateField>, String> {
    let decl = extract_record(output)?;
    let normalized = decl.split_whitespace().collect::<Vec<_>>().join(" ");
    let Some(after_name) = normalized.strip_prefix("Record State") else {
        return Err("Proof.Spec.State is not a Record".to_owned());
    };
    let Some((before_colon, after_colon)) = after_name.split_once(':') else {
        return Err("Proof.Spec.State has no type declaration".to_owned());
    };
    if after_colon.starts_with('=') {
        return Err("Proof.Spec.State has no type declaration".to_owned());
    }
    if !before_colon.trim().is_empty() {
        return Err("Proof.Spec.State takes parameters".to_owned());
    }
    let Some((_, body)) = after_colon.split_once(":=") else {
        return Err("Proof.Spec.State has no constructor".to_owned());
    };
    let Some((_, fields_block)) = body.split_once('{') else {
        return Err("Proof.Spec.State has no record fields".to_owned());
    };
    let (inner, after_brace) = matching_brace(fields_block)?;
    if after_brace.trim() != "." {
        return Err("Proof.Spec.State has unexpected tokens after `}`".to_owned());
    }
    let inner = inner.trim();
    if inner.is_empty() {
        return Err("Proof.Spec.State has no fields".to_owned());
    }
    let mut fields = Vec::new();
    for raw in inner.split(';') {
        let entry = raw.trim();
        if entry.is_empty() {
            continue;
        }
        if entry.contains(":=") {
            return Err(format!(
                "Proof.Spec.State field `{entry}` has a local definition"
            ));
        }
        let Some((name, ty)) = entry.split_once(" : ") else {
            return Err(format!("Proof.Spec.State field `{entry}` has no type"));
        };
        let name = name.trim();
        let ty = ty.trim();
        if !is_field_name(name) {
            return Err(format!("Proof.Spec.State has invalid field name `{name}`"));
        }
        let is_set = classify_field_type(name, ty)?;
        fields.push(StateField {
            name: name.to_owned(),
            is_set,
        });
    }
    if fields.is_empty() {
        return Err("Proof.Spec.State has no fields".to_owned());
    }
    Ok(fields)
}

/// Extracts the `Record State ... .` declaration lines before any `Arguments` lines.
fn extract_record(output: &str) -> Result<String, String> {
    let mut collected = String::new();
    let mut started = false;
    for line in output.lines() {
        let trimmed = line.trim();
        if !started {
            if trimmed.starts_with("Record State ") || trimmed.starts_with("Record State:") {
                started = true;
            } else {
                continue;
            }
        }
        if !collected.is_empty() {
            collected.push(' ');
        }
        collected.push_str(trimmed);
        if trimmed.ends_with('.') {
            return Ok(collected);
        }
    }
    Err("Proof.Spec.State is not a Record".to_owned())
}

/// Splits `text` (immediately after an opening `{`) at its matching closing `}`.
fn matching_brace(text: &str) -> Result<(&str, &str), String> {
    let mut depth = 1_usize;
    for (at, ch) in text.char_indices() {
        if ch == '{' {
            depth += 1;
        } else if ch == '}' {
            depth = depth.saturating_sub(1);
            if depth == 0 {
                return Ok((&text[..at], &text[at + 1..]));
            }
        }
    }
    Err("Proof.Spec.State has an unterminated field list".to_owned())
}

/// Returns `Ok(false)` for a plain value type, `Ok(true)` for a set `T -> Prop`, or an error.
fn classify_field_type(name: &str, ty: &str) -> Result<bool, String> {
    if ty.contains("forall ")
        || ty.contains("forall(")
        || ty.contains('{')
        || ty.contains('}')
        || ty.contains("->") && !ty.contains(" -> ")
    {
        return Err(format!(
            "Proof.Spec.State field `{name}` has unsupported type `{ty}`"
        ));
    }
    let arrow_count = arrows(ty);
    if arrow_count == 0 {
        return Ok(false);
    }
    if arrow_count == 1 {
        if let Some(elem) = ty.strip_suffix(" -> Prop") {
            let elem = elem.trim();
            if arrows(elem) == 0 && !elem.is_empty() && !elem.starts_with("forall ") {
                return Ok(true);
            }
        }
    }
    Err(format!(
        "Proof.Spec.State field `{name}` has unsupported type `{ty}`"
    ))
}

fn is_field_name(name: &str) -> bool {
    let mut chars = name.chars();
    chars
        .next()
        .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '\'')
}
