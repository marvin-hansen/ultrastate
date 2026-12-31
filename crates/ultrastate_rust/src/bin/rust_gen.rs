// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Placeholder `rust_gen` binary; CLI dispatch is completed in Task Group 3.

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        eprintln!(
            "usage: rust_gen [--check] [--files=DIR] [--manifest=standalone] [--root DIR] [--library DIR] <folder>/rocq"
        );
        std::process::exit(2);
    }
    eprintln!("rust_gen: code emission is not implemented yet");
    std::process::exit(2);
}
