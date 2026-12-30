// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use crate::types::ir::{Set, Term, Ty, UnionTy};

/// The records of one tag as a constructor of the messages or the events.
#[derive(Clone, Debug)]
pub(crate) struct Constructor {
    pub(crate) union: UnionTy,
    pub(crate) tag: String,
    pub(crate) name: String,
    /// Each field but the tag with its domain, in order.
    pub(crate) fields: Vec<(String, Set)>,
    /// Whether this is the event of a message's arrival.
    pub(crate) is_arrival: bool,
}

impl Constructor {
    /// Whether this constructor stores function and subset fields on ranges as lists (rule R24).
    pub(crate) fn is_table_holder(&self) -> bool {
        self.union == UnionTy::Message || self.is_arrival
    }

    /// The bounds `(a, b)` and element set of a function or subset on a range (rule R24).
    pub(crate) fn table_of(set: &Set) -> Option<(Term, Term, Set)> {
        match set {
            Set::Functions(domain, range) => domain
                .range_bounds()
                .map(|(a, b)| (a, b, (**range).clone())),
            Set::Subsets(base) => base.range_bounds().map(|(a, b)| (a, b, Set::Booleans)),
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
            | Set::Filter(..)
            | Set::Image(..)
            | Set::Data(..)
            | Set::State(..)
            | Set::Product(_)
            | Set::Record(_)
            | Set::Cases(..)
            | Set::Sequences(..)
            | Set::Elements(..)
            | Set::If(..)
            | Set::Match(..)
            | Set::Defined(..) => None,
        }
    }

    /// The Rocq type stored for a field whose domain is `set`.
    pub(crate) fn field_ty(&self, set: &Set) -> Ty {
        if self.is_table_holder()
            && let Some((_, _, element)) = Self::table_of(set)
        {
            return Ty::Seq(Box::new(element.element()));
        }
        set.element()
    }
}
