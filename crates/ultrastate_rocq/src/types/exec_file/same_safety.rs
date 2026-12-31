// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Non-bound-index safety check for `Same`-preservation of properties.

use std::collections::{BTreeMap, BTreeSet};

use crate::types::ir::{Arm, Set, Term};
use crate::types::schema::{Body, Definition};
use crate::types::translation::Variable;

/// Checks whether a definition (and every `OfState` definition it calls) indexes state function
/// variables only by variables bound by enclosing quantifiers over those variables' domains.
pub(super) struct SafetyChecker<'a> {
    defs: &'a BTreeMap<&'a str, &'a Definition>,
    fun_vars: &'a BTreeMap<&'a str, &'a Variable>,
    bound: BTreeMap<String, Vec<Option<Set>>>,
    visiting: BTreeSet<String>,
}

impl<'a> SafetyChecker<'a> {
    pub(super) fn new(
        defs: &'a BTreeMap<&'a str, &'a Definition>,
        fun_vars: &'a BTreeMap<&'a str, &'a Variable>,
    ) -> Self {
        Self {
            defs,
            fun_vars,
            bound: BTreeMap::new(),
            visiting: BTreeSet::new(),
        }
    }

    pub(super) fn check_def(
        &mut self,
        definition: &Definition,
        caller_bound: BTreeMap<String, Vec<Option<Set>>>,
    ) -> bool {
        if !self.visiting.insert(definition.name.clone()) {
            return false;
        }
        let saved = std::mem::replace(&mut self.bound, caller_bound);
        let ok = match &definition.body {
            Body::Term(term) => self.check_term(term),
            Body::Set(_, set) => self.check_set(set),
        };
        self.bound = saved;
        let _done = self.visiting.remove(&definition.name);
        ok
    }

    fn check_term(&mut self, term: &Term) -> bool {
        match term {
            Term::All(x, set, body) | Term::Exists(x, set, body) => {
                self.check_quant(x, &[], set, body)
            }
            Term::Choose(x, set, body) => {
                if !self.check_set(set) {
                    return false;
                }
                self.with_shadow(std::slice::from_ref(x), |this| this.check_term(body))
            }
            Term::AllOf(x, binders, set, body) | Term::ExistsOf(x, binders, set, body) => {
                self.check_quant(x, binders, set, body)
            }
            Term::Index(..) => self.check_state_index(term),
            Term::Var(name) => !self.fun_vars.contains_key(name.as_str()),
            Term::OfState(name, args) => self.check_of_state(name, args),
            Term::Let(x, value, body) | Term::SequenceOf(x, value, body) => {
                self.check_bound_term(x, value, body)
            }
            Term::Lambda(x, body) => {
                self.with_shadow(std::slice::from_ref(x), |this| this.check_term(body))
            }
            Term::Match(on, arms, other) => self.check_match_term(on, arms, other.as_deref()),
            Term::Int(_)
            | Term::Bool(_)
            | Term::Str(_)
            | Term::Name(_)
            | Term::LetRef(_)
            | Term::Call(..)
            | Term::Arith(..)
            | Term::Neg(_)
            | Term::Lt(..)
            | Term::Le(..)
            | Term::Eq(..)
            | Term::Not(_)
            | Term::And(_)
            | Term::Or(_)
            | Term::Implies(..)
            | Term::If(..)
            | Term::Field(..)
            | Term::Make(..)
            | Term::Tagged(..)
            | Term::OfMessage(_)
            | Term::Update(..)
            | Term::Characteristic(_)
            | Term::In(..)
            | Term::Subset(..)
            | Term::Card(..)
            | Term::Majority(..)
            | Term::Sequence(_)
            | Term::Len(_)
            | Term::Concat(..)
            | Term::At(..)
            | Term::Tabulate(..)
            | Term::Look(..)
            | Term::Tuple(_)
            | Term::Component(..) => self.check_term_children(term),
        }
    }

    fn check_term_children(&mut self, term: &Term) -> bool {
        let mut ok = true;
        term.each(&mut |inner| {
            if ok {
                ok = self.check_term(inner);
            }
        });
        ok
    }

    fn check_quant(&mut self, x: &str, binders: &[String], set: &Set, body: &Term) -> bool {
        if !self.check_set(set) {
            return false;
        }
        self.push_bound(x, Some(set.clone()));
        let ok = self.with_shadow(binders, |this| this.check_term(body));
        self.pop_bound(x);
        ok
    }

    fn check_bound_term(&mut self, x: &str, value: &Term, body: &Term) -> bool {
        if !self.check_term(value) {
            return false;
        }
        self.with_shadow(&[x.to_owned()], |this| this.check_term(body))
    }

    fn check_match_term(&mut self, on: &Term, arms: &[Arm<Term>], other: Option<&Term>) -> bool {
        let mut ok = self.check_term(on);
        for arm in arms {
            if !ok {
                return false;
            }
            ok = self.with_shadow(&arm.binders, |this| this.check_term(&arm.body));
        }
        ok && other.is_none_or(|else_term| self.check_term(else_term))
    }

    fn check_of_state(&mut self, name: &str, args: &[Term]) -> bool {
        if !args.iter().all(|arg| self.check_term(arg)) {
            return false;
        }
        let Some(def) = self.defs.get(name) else {
            return true;
        };
        let mut param_bound = BTreeMap::new();
        for ((param, _), arg) in def.parameters.iter().zip(args) {
            if let Term::Name(arg_name) = arg
                && let Some(domain) = self.bound.get(arg_name).and_then(|s| s.last()).cloned()
            {
                let _prev = param_bound.insert(param.clone(), vec![domain]);
            }
        }
        self.check_def(def, param_bound)
    }

    fn check_state_index(&mut self, term: &Term) -> bool {
        let mut indices = Vec::new();
        let mut base = term;
        while let Term::Index(inner, idx) = base {
            indices.push(idx.as_ref());
            base = inner.as_ref();
        }
        indices.reverse();
        let Term::Var(var_name) = base else {
            return self.check_term(base) && indices.iter().all(|idx| self.check_term(idx));
        };
        let Some(variable) = self.fun_vars.get(var_name.as_str()) else {
            return indices.iter().all(|idx| self.check_term(idx));
        };
        if indices.len() < variable.domains.len() {
            return false;
        }
        for (idx, domain) in indices.iter().zip(&variable.domains) {
            let Term::Name(name) = idx else {
                return false;
            };
            let has_domain = self
                .bound
                .get(name)
                .and_then(|domains| domains.last())
                .and_then(Option::as_ref)
                .is_some_and(|known| known.alike(domain));
            if !has_domain {
                return false;
            }
        }
        indices[variable.domains.len()..]
            .iter()
            .all(|idx| self.check_term(idx))
    }

    fn check_set(&mut self, set: &Set) -> bool {
        match set {
            Set::Filter(x, base, cond) => {
                if !self.check_set(base) {
                    return false;
                }
                self.push_bound(x, Some((**base).clone()));
                let ok = self.check_term(cond);
                self.pop_bound(x);
                ok
            }
            Set::Image(pairs, body, _) => self.check_image(pairs, body),
            Set::Match(on, arms, other) => self.check_match_set(on, arms, other.as_deref()),
            Set::Members(..)
            | Set::Range(..)
            | Set::Nat
            | Set::Int
            | Set::Booleans
            | Set::Enum(_)
            | Set::Values(..)
            | Set::Union(..)
            | Set::Intersection(..)
            | Set::Minus(..)
            | Set::Data(..)
            | Set::State(..)
            | Set::Subsets(_)
            | Set::Product(_)
            | Set::Record(_)
            | Set::Cases(..)
            | Set::Functions(..)
            | Set::Sequences(..)
            | Set::Elements(..)
            | Set::If(..)
            | Set::Defined(..) => {
                let mut ok = true;
                set.each(&mut |inner| {
                    if ok {
                        ok = self.check_term(inner);
                    }
                });
                ok
            }
        }
    }

    fn check_image(&mut self, pairs: &[(String, Set)], body: &Term) -> bool {
        let mut pushed = Vec::new();
        let mut ok = true;
        for (x, dom) in pairs {
            if !self.check_set(dom) {
                ok = false;
                break;
            }
            self.push_bound(x, Some(dom.clone()));
            pushed.push(x.as_str());
        }
        if ok {
            ok = self.check_term(body);
        }
        for x in pushed.into_iter().rev() {
            self.pop_bound(x);
        }
        ok
    }

    fn check_match_set(&mut self, on: &Term, arms: &[Arm<Set>], other: Option<&Set>) -> bool {
        let mut ok = self.check_term(on);
        for arm in arms {
            if !ok {
                return false;
            }
            ok = self.with_shadow(&arm.binders, |this| this.check_set(&arm.body));
        }
        ok && other.is_none_or(|else_set| self.check_set(else_set))
    }

    fn with_shadow(&mut self, names: &[String], body: impl FnOnce(&mut Self) -> bool) -> bool {
        for name in names {
            self.push_bound(name, None);
        }
        let ok = body(self);
        for name in names.iter().rev() {
            self.pop_bound(name);
        }
        ok
    }

    fn push_bound(&mut self, name: &str, domain: Option<Set>) {
        self.bound.entry(name.to_owned()).or_default().push(domain);
    }

    fn pop_bound(&mut self, name: &str) {
        if let Some(stack) = self.bound.get_mut(name) {
            let _last = stack.pop();
            if stack.is_empty() {
                let _empty = self.bound.remove(name);
            }
        }
    }
}
