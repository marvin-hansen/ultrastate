// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! How a file is opened.

use ultrastate_sim::OpenFlags;

#[test]
fn each_flag_is_set_and_read() {
    let all = OpenFlags::NONE
        .with_read(true)
        .with_write(true)
        .with_create(true)
        .with_exclusive(true)
        .with_truncate(true)
        .with_directory(true)
        .with_durable(true)
        .with_direct(true);
    let set = [
        all.read(),
        all.write(),
        all.create(),
        all.exclusive(),
        all.truncate(),
        all.directory(),
        all.durable(),
        all.direct(),
    ];
    assert_eq!(set, [true; 8]);
    let none = OpenFlags::NONE;
    let unset = [
        none.read(),
        none.write(),
        none.create(),
        none.exclusive(),
        none.truncate(),
        none.directory(),
        none.durable(),
        none.direct(),
    ];
    assert_eq!(unset, [false; 8]);
    assert_eq!(OpenFlags::default(), none);
    assert!(!all.with_durable(false).durable());
    assert!(!all.with_direct(false).direct());
}
