// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! `<Property>_same` and `<Property>_explored` emission, omitting non-bound-index properties.

use std::collections::{BTreeMap, BTreeSet};

use super::decided;
use super::same::split_named;
use super::same_safety::SafetyChecker;
use crate::types::ir::Term;
use crate::types::schema::{Body, Definition};
use crate::types::translation::{Translation, Variable};

/// Emits `<Property>_same` and `<Property>_explored` for each `Same`-safe property, or an
/// explanatory comment when a property indexes a state function by a non-bound variable.
pub(super) fn text(translation: &Translation) -> String {
    let used = decided::used(translation);
    let defs: BTreeMap<&str, &Definition> = translation
        .schema
        .definitions
        .iter()
        .map(|d| (d.name.as_str(), d))
        .collect();
    let fun_vars: BTreeMap<&str, &Variable> = translation
        .variables
        .iter()
        .filter(|v| !v.indices.is_empty())
        .map(|v| (v.name.as_str(), v))
        .collect();
    let mut out = String::new();
    for definition in translation
        .schema
        .definitions
        .iter()
        .filter(|item| used.contains(&item.name) && translation.properties.contains(&item.name))
    {
        let name = &definition.name;
        let is_safe = translation.cluster.is_none()
            || SafetyChecker::new(&defs, &fun_vars).check_def(definition, BTreeMap::new());
        if !is_safe {
            out.push_str(&format!(
                "(* {name}_same and {name}_explored are omitted: {name} reads a function of \
                 the state at an index that is no bound variable. *)\n"
            ));
            continue;
        }
        let mut params = String::new();
        for (p, _) in &definition.parameters {
            params.push_str(&format!(" {p}"));
        }
        if let Body::Set(x, _) = &definition.body {
            params.push(' ');
            params.push_str(x);
        }
        let helpers = helpers_of(definition, &defs);
        out.push_str(&emit_prop_same(translation, name, &params, &helpers));
        out.push_str(&emit_prop_explored(name, &params));
    }
    out
}

fn helpers_of(definition: &Definition, defs: &BTreeMap<&str, &Definition>) -> Vec<String> {
    let mut found = Vec::new();
    let mut seen = BTreeSet::new();
    collect_helpers(definition, defs, &mut seen, &mut found);
    found
}

fn collect_helpers(
    definition: &Definition,
    defs: &BTreeMap<&str, &Definition>,
    seen: &mut BTreeSet<String>,
    found: &mut Vec<String>,
) {
    let mut direct = Vec::new();
    let mut walk = |term: &Term| {
        if let Term::OfState(name, _) = term {
            direct.push(name.clone());
        }
    };
    match &definition.body {
        Body::Term(term) => walk_all(term, &mut walk),
        Body::Set(_, set) => set.each(&mut |term| walk_all(term, &mut walk)),
    }
    for name in direct {
        if seen.insert(name.clone()) {
            found.push(name.clone());
            if let Some(inner) = defs.get(name.as_str()) {
                collect_helpers(inner, defs, seen, found);
            }
        }
    }
}

fn walk_all(term: &Term, f: &mut impl FnMut(&Term)) {
    f(term);
    term.each(&mut |inner| walk_all(inner, f));
}

fn emit_prop_same(
    translation: &Translation,
    name: &str,
    params: &str,
    helpers: &[String],
) -> String {
    if translation.cluster.is_none() {
        return format!(
            "Theorem {name}_same : forall a b{params}, Same a b -> {name} a{params} -> {name} b{params}.\n\
             Proof. intros. unfold Same in *. unfold {name} in *. rewrite <- H. assumption. Qed.\n"
        );
    }
    let hs: Vec<String> = (0..translation.variables.len())
        .map(|n| format!("HS{n}"))
        .collect();
    let hs_args = hs.join(" ");
    let mut unfold = name.to_owned();
    for h in helpers {
        unfold.push_str(", ");
        unfold.push_str(h);
    }
    format!(
        "Theorem {name}_same : forall a b{params}, Same a b -> {name} a{params} -> {name} b{params}.\n\
         Proof.\n  intros a b{params} HS Ha. unfold Same in HS. {} unfold {unfold} in *.\n  \
         same_transfer_prop b {hs_args} Ha.\nQed.\n",
        split_named("HS", &hs),
    )
}

fn emit_prop_explored(name: &str, params: &str) -> String {
    format!(
        "Theorem {name}_explored : (forall sx{params}, ReachableX sx -> {name}X sx{params} = true) -> \
         forall st{params}, Reachable Init Next st -> {name} st{params}.\n\
         Proof.\n  intros Hall st{params} HR. destruct (reachable_exec st HR) as [sx [HX HS]].\n  \
         eapply {name}_same; [exact (Same_sym st (den sx) HS)|].\n  \
         apply {name}_ok. apply Hall. exact HX.\nQed.\n"
    )
}
