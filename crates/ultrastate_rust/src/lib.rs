// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Generates `no_std`, zero-allocation Rust cores, single-crate case emitters, and `UltraStep`
//! lemma files from Rocq-printed `Spec.v` specifications.

#![forbid(unsafe_code)]

mod errors;
mod types;

pub use errors::RustGenError;
pub use types::{
    is_named_rocq_function, to_pascal_case, to_snake_case, Arg, AstTerm, Binder, CoreDomains,
    CoreList, CoreShape, FieldDomain, InstanceArg, IntWidth, MatchBranch, PrintedDef, PrintedField,
    PrintedInductive, PrintedRecord, PrintedSpec, PrintedVariant, RocqReader, RocqTool, RustNames,
    SetWidth, NAMED_ROCQ_FUNCTIONS,
};
