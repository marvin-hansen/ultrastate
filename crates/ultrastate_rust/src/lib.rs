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
    Arg, AstTerm, Binder, CoreList, InstanceArg, MatchBranch, PrintedDef, PrintedField,
    PrintedInductive, PrintedRecord, PrintedSpec, PrintedVariant, RocqReader, RocqTool,
};
