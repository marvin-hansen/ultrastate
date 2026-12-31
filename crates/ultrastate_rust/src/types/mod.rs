// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

mod core_list;
mod domains;
mod rocq_reader;
mod shape;

pub use core_list::{CoreList, InstanceArg};
pub use domains::{
    to_pascal_case, to_snake_case, CoreDomains, FieldDomain, IntWidth, RustNames, SetWidth,
};
pub use rocq_reader::{
    Arg, AstTerm, Binder, MatchBranch, PrintedDef, PrintedField, PrintedInductive, PrintedRecord,
    PrintedSpec, PrintedVariant, RocqReader, RocqTool,
};
pub use shape::{is_named_rocq_function, CoreShape, NAMED_ROCQ_FUNCTIONS};
