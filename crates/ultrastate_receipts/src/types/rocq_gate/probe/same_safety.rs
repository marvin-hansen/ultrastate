// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Checks whether a property in a generated `Spec.v` indexes state function variables only by
//! variables bound by enclosing quantifiers with matching domains.

use std::collections::{BTreeMap, BTreeSet};

use super::spec_text::{arrows, groups, SpecText};

type DefMap<'a> = BTreeMap<&'a str, (Vec<&'a str>, &'a str)>;
type FunVarMap<'a> = BTreeMap<&'a str, Vec<Option<String>>>;
type BoundEnv<'a> = BTreeMap<&'a str, Vec<Option<String>>>;

/// Whether `property` (and definitions over `State` that it calls) indexes state function
/// variables only by variables bound with matching index domains in `Spec.v`.
/// Returns `true` for a single machine or when `Definition <property>` is absent.
pub(super) fn is_safe(spec: &SpecText, property: &str) -> bool {
    if spec.is_single() {
        return true;
    }
    let fun_vars = function_var_domains(spec);
    if fun_vars.is_empty() {
        return true;
    }
    let defs = state_defs(spec.raw());
    if !defs.contains_key(property) {
        return true;
    }
    let mut visiting = BTreeSet::new();
    check_def(property, &BTreeMap::new(), &defs, &fun_vars, &mut visiting)
}

fn function_var_domains(spec: &SpecText) -> FunVarMap<'_> {
    let init = spec.between("Definition Init (st : State) : Prop := ", ". ");
    let mut out = BTreeMap::new();
    for (name, ty) in spec.variables() {
        let arity = if ty.ends_with("-> Prop") {
            arrows(ty).saturating_sub(1)
        } else {
            arrows(ty)
        };
        if arity == 0 {
            continue;
        }
        let dom = init.and_then(|text| init_var_domain(text, name, arity));
        let _prev = out.insert(name, dom.unwrap_or_else(|| vec![None; arity]));
    }
    out
}

fn state_defs(text: &str) -> DefMap<'_> {
    let mut defs = BTreeMap::new();
    let mut rest = text;
    while let Some((_, after)) = rest.split_once("Definition ") {
        let Some((decl, tail)) = after
            .split_once(". ")
            .or_else(|| after.strip_suffix('.').map(|d| (d, "")))
        else {
            break;
        };
        rest = tail;
        if let Some((sig, body)) = decl.split_once(" : Prop := ") {
            if let Some((name, after_name)) = sig.split_once(" (st : State)") {
                if !name.contains(' ') {
                    let params: Vec<&str> = groups(after_name)
                        .into_iter()
                        .filter_map(|group| group.split_once(" : "))
                        .flat_map(|(names, _)| names.split(' '))
                        .collect();
                    let _prev = defs.insert(name, (params, body));
                }
            }
        }
    }
    defs
}

fn init_var_domain(init: &str, var: &str, arity: usize) -> Option<Vec<Option<String>>> {
    let marker = format!(" {var} st ");
    for part in init.split(" /\\ ") {
        let trimmed = part.trim().trim_start_matches('(').trim_end_matches(')');
        let Some(rest) = trimmed.strip_prefix("forall ") else {
            continue;
        };
        if !trimmed.contains(&marker) {
            continue;
        }
        let (vars_text, cond_text) = rest.split_once(", ")?;
        let vars: Vec<&str> = vars_text.split(' ').collect();
        let mut guards = BTreeMap::new();
        // Walk every chained `->` segment so multi-index guards like
        // `Legislator q -> 0 <= q0 <= MaxNumber -> ~ votes st q q0 x` all register.
        let mut segments: Vec<&str> = cond_text.split(" -> ").collect();
        let _body = segments.pop();
        for segment in segments {
            for atom in segment.split(" /\\ ") {
                if let Some((v, dom)) = parse_guard(atom) {
                    let _prev = guards.insert(v, dom);
                }
            }
        }
        let out: Vec<Option<String>> = vars
            .into_iter()
            .take(arity)
            .map(|idx| guards.get(idx).cloned())
            .collect();
        if out.len() == arity {
            return Some(out);
        }
    }
    None
}

/// Parses `Pred v` or `lo <= v <= hi` into `(v, canonical_domain_key)`.
fn parse_guard(text: &str) -> Option<(&str, String)> {
    let trimmed = text.trim().trim_start_matches('(').trim_end_matches(')');
    let words: Vec<&str> = trimmed.split(' ').filter(|w| !w.is_empty()).collect();
    if words.len() == 2 && is_ident(words[0]) && is_ident(words[1]) {
        return Some((words[1], format!("pred:{}", words[0])));
    }
    if words.len() == 5 && words[1] == "<=" && words[3] == "<=" && is_ident(words[2]) {
        return Some((words[2], format!("range:{}..{}", words[0], words[4])));
    }
    None
}

struct Scope<'a, 'b> {
    defs: &'b DefMap<'a>,
    fun_vars: &'b FunVarMap<'a>,
    local: BoundEnv<'a>,
    visiting: &'b mut BTreeSet<&'a str>,
    frames: Vec<Vec<&'a str>>,
}

impl<'a, 'b> Scope<'a, 'b> {
    fn push_var(&mut self, name: &'a str, dom: Option<String>) {
        self.local.entry(name).or_default().push(dom);
        if let Some(frame) = self.frames.last_mut() {
            frame.push(name);
        }
    }

    fn pop_frame(&mut self) {
        if let Some(names) = self.frames.pop() {
            for name in names.into_iter().rev() {
                if let Some(stack) = self.local.get_mut(name) {
                    let _last = stack.pop();
                    if stack.is_empty() {
                        let _empty = self.local.remove(name);
                    }
                }
            }
        }
    }

    fn current(&self, name: &str) -> Option<&Option<String>> {
        self.local.get(name).and_then(|stack| stack.last())
    }

    fn check_slice(&mut self, tokens: &[&'a str], start: usize, end: usize) -> bool {
        let mut i = start;
        let base_frames = self.frames.len();
        self.frames.push(Vec::new());
        let mut ok = true;
        while i < end && ok {
            let tok = tokens[i];
            if tok == "forall" || tok == "exists" {
                if let Some(next_i) = self.bind_quantifier(tokens, i, end, tok == "forall") {
                    i = next_i;
                    continue;
                }
            }
            if tok == "let" {
                if let Some(next_i) = self.bind_let(tokens, i, end) {
                    i = next_i;
                    continue;
                }
            }
            if tok == "fun" {
                if let Some(next_i) = self.bind_fun(tokens, i, end) {
                    i = next_i;
                    continue;
                }
            }
            if tok == "(" {
                self.frames.push(Vec::new());
                i += 1;
                continue;
            }
            if tok == ")" {
                if self.frames.len() > base_frames + 1 {
                    self.pop_frame();
                }
                i += 1;
                continue;
            }
            if let Some(domains) = self.fun_vars.get(tok) {
                let (call_ok, next_i) = self.check_fun_call(tokens, i, end, domains);
                ok = call_ok;
                i = next_i;
                continue;
            }
            if self.defs.contains_key(tok) && tokens.get(i + 1) == Some(&"st") {
                let (call_ok, next_i) = self.check_helper_call(tokens, i, end, tok);
                ok = call_ok;
                i = next_i;
                continue;
            }
            i += 1;
        }
        while self.frames.len() > base_frames {
            self.pop_frame();
        }
        ok
    }

    fn bind_quantifier(
        &mut self,
        tokens: &[&'a str],
        start: usize,
        end: usize,
        is_forall: bool,
    ) -> Option<usize> {
        let comma = (start + 1..end).find(|&at| tokens[at] == ",")?;
        let names = collect_binder_names(&tokens[start + 1..comma]);
        let guards = extract_quant_guards(&tokens[comma + 1..end], is_forall);
        for var_name in names {
            self.push_var(var_name, guards.get(var_name).cloned());
        }
        Some(comma + 1)
    }

    fn bind_let(&mut self, tokens: &[&'a str], start: usize, end: usize) -> Option<usize> {
        let name = tokens.get(start + 1).copied().filter(|t| is_ident(t))?;
        let eq_pos = (start + 2..end).find(|&at| tokens[at] == ":=")?;
        let in_pos = (eq_pos + 1..end).find(|&at| tokens[at] == "in")?;
        if !self.check_slice(tokens, eq_pos + 1, in_pos) {
            return None;
        }
        self.push_var(name, None);
        Some(in_pos + 1)
    }

    fn bind_fun(&mut self, tokens: &[&'a str], start: usize, end: usize) -> Option<usize> {
        let arrow = (start + 1..end).find(|&at| tokens[at] == "=>")?;
        let names = collect_binder_names(&tokens[start + 1..arrow]);
        for var_name in names {
            self.push_var(var_name, None);
        }
        Some(arrow + 1)
    }

    fn check_fun_call(
        &mut self,
        tokens: &[&'a str],
        at: usize,
        end: usize,
        domains: &[Option<String>],
    ) -> (bool, usize) {
        if tokens.get(at + 1) != Some(&"st") {
            return (false, at + 1);
        }
        let mut cursor = at + 2;
        for expected in domains {
            let Some((arg_start, arg_end)) = next_arg(tokens, cursor, end) else {
                return (false, cursor);
            };
            cursor = arg_end;
            let Some(expected) = expected else {
                return (false, cursor);
            };
            let Some(arg_name) = single_ident(&tokens[arg_start..arg_end]) else {
                return (false, cursor);
            };
            let matches = self
                .current(arg_name)
                .and_then(Option::as_ref)
                .is_some_and(|actual| actual == expected);
            if !matches {
                return (false, cursor);
            }
        }
        (true, cursor)
    }

    fn check_helper_call(
        &mut self,
        tokens: &[&'a str],
        at: usize,
        end: usize,
        callee: &'a str,
    ) -> (bool, usize) {
        let callee_params = &self.defs[callee].0;
        let mut cursor = at + 2;
        let mut sub_bound = BTreeMap::new();
        for param in callee_params {
            let Some((arg_start, arg_end)) = next_arg(tokens, cursor, end) else {
                return (false, cursor);
            };
            if !self.check_slice(tokens, arg_start, arg_end) {
                return (false, arg_end);
            }
            if let Some(arg_name) = single_ident(&tokens[arg_start..arg_end]) {
                if let Some(dom) = self.current(arg_name).cloned() {
                    let _prev = sub_bound.insert(*param, vec![dom]);
                }
            }
            cursor = arg_end;
        }
        let ok = check_def(callee, &sub_bound, self.defs, self.fun_vars, self.visiting);
        (ok, cursor)
    }
}

fn check_def<'a>(
    name: &'a str,
    bound: &BoundEnv<'a>,
    defs: &DefMap<'a>,
    fun_vars: &FunVarMap<'a>,
    visiting: &mut BTreeSet<&'a str>,
) -> bool {
    let Some((_, body)) = defs.get(name) else {
        return true;
    };
    if !visiting.insert(name) {
        return false;
    }
    let tokens = tokenize(body);
    let mut scope = Scope {
        defs,
        fun_vars,
        local: bound.clone(),
        visiting,
        frames: Vec::new(),
    };
    let ok = scope.check_slice(&tokens, 0, tokens.len());
    let _done = scope.visiting.remove(name);
    ok
}

fn next_arg(tokens: &[&str], start: usize, end: usize) -> Option<(usize, usize)> {
    if start >= end {
        return None;
    }
    if tokens[start] != "(" {
        return Some((start, start + 1));
    }
    let mut depth = 0_usize;
    for (at, tok) in tokens.iter().enumerate().take(end).skip(start) {
        if *tok == "(" {
            depth += 1;
        } else if *tok == ")" {
            depth = depth.saturating_sub(1);
            if depth == 0 {
                return Some((start, at + 1));
            }
        }
    }
    None
}

fn single_ident<'a>(slice: &[&'a str]) -> Option<&'a str> {
    let mut inner = slice;
    while inner.len() >= 2 && inner.first() == Some(&"(") && inner.last() == Some(&")") {
        inner = &inner[1..inner.len() - 1];
    }
    (inner.len() == 1 && is_ident(inner[0])).then_some(inner[0])
}

fn collect_binder_names<'a>(tokens: &[&'a str]) -> Vec<&'a str> {
    let mut names = Vec::new();
    let mut in_type = false;
    for tok in tokens {
        if *tok == ":" {
            in_type = true;
        } else if *tok == ")" || *tok == "(" {
            in_type = false;
        } else if !in_type && is_ident(tok) {
            names.push(*tok);
        }
    }
    names
}

fn extract_quant_guards(tokens: &[&str], is_forall: bool) -> BTreeMap<String, String> {
    let mut guards = BTreeMap::new();
    let joined = tokens.join(" ");
    let sep = if is_forall { " -> " } else { " /\\ " };
    if let Some((prefix, _)) = joined.split_once(sep) {
        for atom in prefix.split(" /\\ ") {
            if let Some((v, dom)) = parse_guard(atom) {
                let _prev = guards.insert(v.to_owned(), dom);
            }
        }
    }
    guards
}

fn tokenize(text: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let bytes = text.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        let b = bytes[i];
        if b.is_ascii_whitespace() {
            i += 1;
        } else if matches!(b, b'(' | b')' | b',' | b';') {
            out.push(&text[i..=i]);
            i += 1;
        } else {
            let start = i;
            while i < bytes.len()
                && !bytes[i].is_ascii_whitespace()
                && !matches!(bytes[i], b'(' | b')' | b',' | b';')
            {
                i += 1;
            }
            out.push(&text[start..i]);
        }
    }
    out
}

fn is_ident(tok: &str) -> bool {
    let mut chars = tok.chars();
    chars
        .next()
        .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '\'')
}
