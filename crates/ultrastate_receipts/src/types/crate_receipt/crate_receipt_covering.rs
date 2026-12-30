// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Content checks for `.covering.md` exploration records.

use crate::Record;

/// Problems found in a `.covering.md` record body: missing required fields in `## Claims` or
/// `## Run`, reachable-state mislabeling, or omitted covering limitations in `## Not claimed`.
pub(super) fn covering_problems(record: &Record) -> Vec<String> {
    let lower = record.text().to_ascii_lowercase();
    let mut problems = Vec::new();
    let claims = section_lines(&lower, "## claims");
    let not_claimed = section_lines(&lower, "## not claimed");
    let run = section_lines(&lower, "## run");
    check_claims(claims.as_deref(), &mut problems);
    check_run(run.as_deref(), &mut problems);
    check_no_state_mislabeling(
        &lower,
        claims.as_deref().unwrap_or(&[]),
        run.as_deref().unwrap_or(&[]),
        &mut problems,
    );
    check_not_claimed(not_claimed.as_deref(), &mut problems);
    problems
}

/// The lines belonging to the exact markdown heading `heading`, up to the next `## ` heading.
fn section_lines<'a>(lower: &'a str, heading: &str) -> Option<Vec<&'a str>> {
    let mut lines = lower.lines();
    let _heading = lines.find(|line| line.trim() == heading)?;
    Some(
        lines
            .take_while(|line| !line.trim_start().starts_with("## "))
            .collect(),
    )
}

/// Checks required counts and claim summary bullets in `## Claims`.
fn check_claims(claims: Option<&[&str]>, problems: &mut Vec<String>) {
    let Some(lines) = claims else {
        problems.push("it has no `## Claims` section".to_owned());
        return;
    };
    for field in ["kept", "visited", "expanded", "controls"] {
        if !lines.iter().any(|line| has_number_before(line, field)) {
            problems.push(format!("it does not report `{field}`"));
        }
    }
    if !lines.iter().any(|line| has_number_after(line, "depth")) {
        problems.push("it does not report `depth`".to_owned());
    }
    let has_preserved = lines.iter().any(|line| {
        let trimmed = line.trim_start();
        trimmed.starts_with("- **preserved (covered).**")
            || trimmed.starts_with("- **preserved.**")
            || trimmed.starts_with("- **covered.**")
            || trimmed.starts_with("- preserved:")
            || trimmed.starts_with("- covered:")
    });
    if !has_preserved {
        problems.push("it does not report `preserved` or `covered`".to_owned());
    }
    let has_not_covered = lines.iter().any(|line| {
        let trimmed = line.trim_start();
        trimmed.starts_with("- **not covered.**") || trimmed.starts_with("- not covered:")
    });
    if !has_not_covered {
        problems.push("it does not report `not covered`".to_owned());
    }
}

/// Checks required run metadata lines in `## Run`.
fn check_run(run: Option<&[&str]>, problems: &mut Vec<String>) {
    let Some(lines) = run else {
        problems.push("it has no `## Run` section".to_owned());
        return;
    };
    if !has_value_line(lines, "- threads:") {
        problems.push("it does not report `threads`".to_owned());
    }
    let valid_symmetry = lines.iter().any(|line| {
        line.trim()
            .strip_prefix("- symmetry:")
            .is_some_and(|rest| matches!(rest.trim(), "yes" | "no"))
    });
    if !valid_symmetry {
        problems.push("it does not report `symmetry`".to_owned());
    }
    let valid_cert = lines.iter().any(|line| {
        line.trim()
            .strip_prefix("- certificate:")
            .is_some_and(|rest| {
                let value = rest.trim();
                value.starts_with("verified") || value == "failed" || value == "not run"
            })
    });
    if !valid_cert {
        problems.push("it does not report `certificate`".to_owned());
    }
}

/// Whether any line starts with `prefix` followed by a non-empty value.
fn has_value_line(lines: &[&str], prefix: &str) -> bool {
    lines.iter().any(|line| {
        line.trim()
            .strip_prefix(prefix)
            .is_some_and(|rest| !rest.trim().is_empty())
    })
}

/// Rejects phrasing that labels covering counts as full reachable states.
fn check_no_state_mislabeling(
    lower: &str,
    claims: &[&str],
    run: &[&str],
    problems: &mut Vec<String>,
) {
    if lower.contains("every reachable state") {
        problems.push("it claims to explore every reachable state".to_owned());
    }
    let checked = claims.iter().chain(run.iter()).copied();
    let mut bare_label = false;
    let mut numbered = false;
    for line in checked {
        let stripped = strip_list_marker(line);
        let normalized = stripped.replace(['*', '`'], "");
        let norm = normalized.trim();
        if norm.starts_with("states:") || norm.starts_with("states |") {
            bare_label = true;
        }
        if has_number_before(line, "states") {
            numbered = true;
        }
    }
    if bare_label {
        problems.push("it labels a count as bare `states:`".to_owned());
    }
    if numbered {
        problems.push("it labels a count as `<N> states`".to_owned());
    }
}

/// Strips markdown list/table prefixes (`-`, `*`, `1.`, `|`) from the start of a line.
fn strip_list_marker(line: &str) -> &str {
    let trimmed = line.trim_start();
    if let Some(rest) = trimmed
        .strip_prefix("- ")
        .or_else(|| trimmed.strip_prefix("* "))
        .or_else(|| trimmed.strip_prefix('|'))
    {
        return rest.trim_start();
    }
    let digits = trimmed.bytes().take_while(u8::is_ascii_digit).count();
    if digits > 0 {
        if let Some(rest) = trimmed[digits..].strip_prefix(". ") {
            return rest.trim_start();
        }
    }
    trimmed
}

/// Whether `text` holds a numeric token immediately before `word`.
fn has_number_before(text: &str, word: &str) -> bool {
    let tokens: Vec<&str> = text.split_whitespace().collect();
    tokens.windows(2).any(|pair| {
        let count = clean_token(pair[0]);
        let next = clean_token(pair[1]);
        is_number(count) && next == word
    })
}

/// Whether `text` holds `word` immediately before a numeric token.
fn has_number_after(text: &str, word: &str) -> bool {
    let tokens: Vec<&str> = text.split_whitespace().collect();
    tokens.windows(2).any(|pair| {
        let first = clean_token(pair[0]);
        let count = clean_token(pair[1]);
        first == word && is_number(count)
    })
}

/// Trims markdown emphasis, backticks, and outer punctuation from a token while preserving
/// internal separators (such as `,` and `_` in numbers).
fn clean_token(token: &str) -> &str {
    token.trim_matches(|c: char| !c.is_alphanumeric())
}

/// Whether `token` is a non-empty decimal count (allowing `,` and `_` separators).
fn is_number(token: &str) -> bool {
    !token.is_empty()
        && token.bytes().any(|b| b.is_ascii_digit())
        && token
            .bytes()
            .all(|b| b.is_ascii_digit() || b == b',' || b == b'_')
}

/// Ensures `## Not claimed` states each covering limitation within one line.
fn check_not_claimed(not_claimed: Option<&[&str]>, problems: &mut Vec<String>) {
    let Some(lines) = not_claimed else {
        problems.push("it has no `## Not claimed` section".to_owned());
        return;
    };
    for (label, needles) in [
        ("liveness/fairness", &["liveness", "fairness"][..]),
        ("edges against tla-rs", &["edges", "tla-rs"][..]),
        ("shortest counterexamples", &["shortest counterexample"][..]),
    ] {
        if !lines
            .iter()
            .any(|line| needles.iter().all(|needle| line.contains(needle)))
        {
            problems.push(format!(
                "its `## Not claimed` section does not state that covering omits {label}"
            ));
        }
    }
}
