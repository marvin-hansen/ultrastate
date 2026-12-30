// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use tla_tools_resolve::{Builtin, DefId, Expr, ExprKind, Scope, VarId};

use crate::utils::patterns::{binary, dot, is_local, unary, variable};

/// Whether `expr` leaves the history variable `var` unchanged whenever `r.node = nodes[p]`.
///
/// Matches `var` itself and `IF` trees whose branch under `r.node = nodes[p]` reduces to `var`.
/// Under `H := (r.node = nodes[p])`, `THEN` is taken when `implies_true(cond)` holds and
/// `ELSE` is taken when `implies_false(cond)` holds; otherwise both branches must reduce to `var`.
pub(super) fn is_stuttering_unchanged(
    expr: &Expr,
    var: VarId,
    nodes: VarId,
    result: DefId,
) -> bool {
    if variable(expr) == Some(var) {
        return true;
    }
    let ExprKind::If {
        cond,
        then,
        otherwise,
    } = &expr.kind
    else {
        return false;
    };
    if implies_true(cond, nodes, result) {
        is_stuttering_unchanged(then, var, nodes, result)
    } else if implies_false(cond, nodes, result) {
        is_stuttering_unchanged(otherwise, var, nodes, result)
    } else {
        is_stuttering_unchanged(then, var, nodes, result)
            && is_stuttering_unchanged(otherwise, var, nodes, result)
    }
}

/// Whether `r.node = nodes[p]` syntactically implies `cond`.
fn implies_true(cond: &Expr, nodes: VarId, result: DefId) -> bool {
    if matches!(cond.kind, ExprKind::Bool(true)) {
        return true;
    }
    if let Some((a, b)) = binary(cond, Builtin::Eq) {
        return matching_projection(a, b, nodes, result);
    }
    if let Some(items) = as_and(cond) {
        return !items.is_empty() && items.iter().all(|c| implies_true(c, nodes, result));
    }
    if let Some(items) = as_or(cond) {
        return items.iter().any(|c| implies_true(c, nodes, result));
    }
    if let Some(inner) = unary(cond, Builtin::Not) {
        return implies_false(inner, nodes, result);
    }
    false
}

/// Whether `r.node = nodes[p]` syntactically implies `~cond`.
fn implies_false(cond: &Expr, nodes: VarId, result: DefId) -> bool {
    if matches!(cond.kind, ExprKind::Bool(false)) {
        return true;
    }
    if let Some((a, b)) = binary(cond, Builtin::Neq) {
        return matching_projection(a, b, nodes, result);
    }
    if let Some(items) = as_or(cond) {
        return !items.is_empty() && items.iter().all(|c| implies_false(c, nodes, result));
    }
    if let Some(items) = as_and(cond) {
        return items.iter().any(|c| implies_false(c, nodes, result));
    }
    if let Some(inner) = unary(cond, Builtin::Not) {
        return implies_true(inner, nodes, result);
    }
    false
}

/// Whether `a` and `b` select the same field path (possibly empty) from `r.node` and `nodes[p]`,
/// in either operand order.
fn matching_projection(a: &Expr, b: &Expr, nodes: VarId, result: DefId) -> bool {
    if (is_result_node(a, result) && is_nodes_of_p(b, nodes))
        || (is_result_node(b, result) && is_nodes_of_p(a, nodes))
    {
        return true;
    }
    matches!(
        (&a.kind, &b.kind),
        (
            ExprKind::Dot {
                record: ra,
                field: fa,
            },
            ExprKind::Dot {
                record: rb,
                field: fb,
            },
        ) if fa == fb && matching_projection(ra, rb, nodes, result)
    )
}

/// Whether `expr` is `r.node` in the action's frame.
fn is_result_node(expr: &Expr, result: DefId) -> bool {
    dot(expr, "node").is_some_and(|inner| {
        matches!(
            &inner.kind,
            ExprKind::Call {
                def,
                scope: Scope::Up(0),
                args,
            } if *def == result && args.is_empty()
        )
    })
}

/// Whether `expr` is `nodes[p]` in the action's frame.
fn is_nodes_of_p(expr: &Expr, nodes: VarId) -> bool {
    let ExprKind::FuncApp { func, args } = &expr.kind else {
        return false;
    };
    matches!(args.as_slice(), [p] if is_local(p, 0, 0)) && variable(func) == Some(nodes)
}

/// The operands of a conjunction node, or `None` for any other expression.
fn as_and(expr: &Expr) -> Option<&[Expr]> {
    if let ExprKind::And(items)
    | ExprKind::Builtin {
        op: Builtin::And,
        args: items,
    } = &expr.kind
    {
        Some(items)
    } else {
        None
    }
}

/// The operands of a disjunction node, or `None` for any other expression.
fn as_or(expr: &Expr) -> Option<&[Expr]> {
    if let ExprKind::Or(items)
    | ExprKind::Builtin {
        op: Builtin::Or,
        args: items,
    } = &expr.kind
    {
        Some(items)
    } else {
        None
    }
}
