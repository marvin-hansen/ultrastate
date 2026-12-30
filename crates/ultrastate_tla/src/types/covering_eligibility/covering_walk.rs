// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::collections::HashSet;

use tla_tools_resolve::{DefBody, DefId, Expr, ExprKind, Local, OpRef, Scope, VarId};

use crate::utils::tree::children;
use crate::{Location, TlaModule};

/// The first reference to `net` reached from `def`, with the operator name and location.
pub(super) fn find_net_read_in_def(
    module: &TlaModule,
    net: VarId,
    def: DefId,
) -> Option<(String, Location)> {
    let mut walk = NetWalk {
        module,
        net,
        visited: HashSet::new(),
    };
    walk.definition(def)
}

/// The first reference to `net` reached from `expr` (written in `ctx`), with the operator name
/// and location.
pub(super) fn find_net_read_in_expr(
    module: &TlaModule,
    net: VarId,
    ctx: DefId,
    expr: &Expr,
) -> Option<(String, Location)> {
    let mut walk = NetWalk {
        module,
        net,
        visited: HashSet::new(),
    };
    walk.expr(ctx, expr)
}

/// What a non-`Always` history update read that prevents state-only `is_still` checking.
pub(super) struct EventRead {
    pub(super) what: &'static str,
    pub(super) operator: String,
    pub(super) location: Location,
}

/// The first read of the action's event parameter `e`, `r.out`, or bare `r` reached from `expr`
/// (written in `action`). Reads of `r.node` alone are ignored; any other reference to `r` is
/// reported as reading the step result `r`.
pub(super) fn find_event_or_out_read(
    module: &TlaModule,
    action: DefId,
    result: DefId,
    expr: &Expr,
) -> Option<EventRead> {
    let mut walk = EventWalk {
        module,
        result,
        visited: HashSet::new(),
    };
    walk.expr(action, expr, Some(0))
}

struct NetWalk<'m> {
    module: &'m TlaModule,
    net: VarId,
    visited: HashSet<DefId>,
}

impl<'m> NetWalk<'m> {
    fn definition(&mut self, def: DefId) -> Option<(String, Location)> {
        if self.module.is_standard(def) || !self.visited.insert(def) {
            return None;
        }
        match &self.module.spec().def(def).body {
            DefBody::Expr(body) => self.expr(def, body),
            DefBody::Function { bounds, body } => bounds
                .iter()
                .find_map(|bound| self.expr(def, &bound.set))
                .or_else(|| self.expr(def, body)),
        }
    }

    fn scope(&mut self, ctx: DefId, scope: &Scope) -> Option<(String, Location)> {
        match scope {
            Scope::Global | Scope::Up(_) => None,
            Scope::Instance { parent, args } => args
                .iter()
                .find_map(|arg| self.expr(ctx, arg))
                .or_else(|| self.scope(ctx, parent)),
        }
    }

    fn expr(&mut self, ctx: DefId, expr: &Expr) -> Option<(String, Location)> {
        if let ExprKind::Var(var) = &expr.kind
            && *var == self.net
        {
            let name = self.module.definition_name(ctx).to_owned();
            let location = self.module.expr_location(ctx, expr);
            return Some((name, location));
        }
        if let ExprKind::Call { def, scope, .. } | ExprKind::OpArg(OpRef::Def { def, scope }) =
            &expr.kind
            && let Some(found) = self.scope(ctx, scope).or_else(|| self.definition(*def))
        {
            return Some(found);
        }
        children(expr)
            .into_iter()
            .find_map(|child| self.expr(ctx, child))
    }
}

struct EventWalk<'m> {
    module: &'m TlaModule,
    result: DefId,
    visited: HashSet<(DefId, usize)>,
}

impl<'m> EventWalk<'m> {
    fn definition(&mut self, def: DefId, action_hops: Option<usize>) -> Option<EventRead> {
        let hops = action_hops?;
        if self.module.is_standard(def) || !self.visited.insert((def, hops)) {
            return None;
        }
        match &self.module.spec().def(def).body {
            DefBody::Expr(body) => self.expr(def, body, Some(hops)),
            DefBody::Function { bounds, body } => bounds
                .iter()
                .find_map(|bound| self.expr(def, &bound.set, Some(hops)))
                .or_else(|| self.expr(def, body, Some(hops))),
        }
    }

    fn scope(
        &mut self,
        ctx: DefId,
        scope: &Scope,
        action_hops: Option<usize>,
    ) -> Option<EventRead> {
        match scope {
            Scope::Global | Scope::Up(_) => None,
            Scope::Instance { parent, args } => args
                .iter()
                .find_map(|arg| self.expr(ctx, arg, action_hops))
                .or_else(|| self.scope(ctx, parent, action_hops)),
        }
    }

    fn expr(&mut self, ctx: DefId, expr: &Expr, action_hops: Option<usize>) -> Option<EventRead> {
        if let ExprKind::Local(Local { hops, slot: 1 }) = &expr.kind
            && action_hops == Some(*hops)
        {
            return Some(self.found(ctx, expr, "the action's event parameter"));
        }
        if let ExprKind::Dot { record, field } = &expr.kind
            && is_result_call(record, self.result, action_hops)
        {
            if field.as_str() == "node" {
                return None;
            }
            if field.as_str() == "out" {
                return Some(self.found(ctx, expr, "r.out"));
            }
        }
        if let ExprKind::Call { def, scope, args } = &expr.kind {
            if is_result_call(expr, self.result, action_hops) {
                return Some(self.found(ctx, expr, "the step result r"));
            }
            return self
                .scope(ctx, scope, action_hops)
                .or_else(|| args.iter().find_map(|arg| self.expr(ctx, arg, action_hops)))
                .or_else(|| self.definition(*def, callee_action_hops(scope, action_hops)));
        }
        if let ExprKind::OpArg(OpRef::Def { def, scope }) = &expr.kind {
            return self
                .scope(ctx, scope, action_hops)
                .or_else(|| self.definition(*def, callee_action_hops(scope, action_hops)));
        }
        children(expr)
            .into_iter()
            .find_map(|child| self.expr(ctx, child, action_hops))
    }

    fn found(&self, ctx: DefId, expr: &Expr, what: &'static str) -> EventRead {
        EventRead {
            what,
            operator: self.module.definition_name(ctx).to_owned(),
            location: self.module.expr_location(ctx, expr),
        }
    }
}

/// Whether `expr` calls the action's `LET r == Step(nodes[p], e)` definition from `action_hops`
/// frames below the action's frame.
fn is_result_call(expr: &Expr, result: DefId, action_hops: Option<usize>) -> bool {
    matches!(
        (&expr.kind, action_hops),
        (
            ExprKind::Call {
                def,
                scope: Scope::Up(up),
                args,
            },
            Some(h),
        ) if *def == result && *up == h && args.is_empty()
    )
}

/// How many frames above a callee's frame the action's frame sits.
fn callee_action_hops(scope: &Scope, current: Option<usize>) -> Option<usize> {
    match scope {
        Scope::Global => None,
        Scope::Up(up) => current.and_then(|h| h.checked_sub(*up)).map(|d| d + 1),
        Scope::Instance { parent, .. } => callee_action_hops(parent, current).map(|d| d + 1),
    }
}
