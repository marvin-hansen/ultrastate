// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Defaults, builders, and validation tests for [`QueueConfig`].

use ultrastate_sim::{IoQueue, QueueConfig};

#[test]
fn defaults_getters_and_builders() {
    let cfg = QueueConfig::default();
    assert_eq!(cfg, QueueConfig::BASE);
    assert_eq!(cfg.max_slots(), 16);
    assert_eq!(cfg.payload_arena_bytes(), 64 * 1024);
    assert_eq!(cfg.max_op_bytes(), 4096);
    assert_eq!(cfg.max_path_bytes(), 256);
    assert_eq!(cfg.max_gather_pieces(), 4);

    let custom = cfg
        .with_max_slots(3)
        .with_payload_arena_bytes(1024)
        .with_max_op_bytes(128)
        .with_max_path_bytes(64)
        .with_max_gather_pieces(2);
    assert_eq!(custom.max_slots(), 3);
    assert_eq!(custom.payload_arena_bytes(), 1024);
    assert_eq!(custom.max_op_bytes(), 128);
    assert_eq!(custom.max_path_bytes(), 64);
    assert_eq!(custom.max_gather_pieces(), 2);
    assert_eq!(IoQueue::new(custom).config(), custom);
}

#[test]
#[should_panic(expected = "max_slots must be positive")]
fn zero_max_slots_panics() {
    let _q = IoQueue::new(QueueConfig::BASE.with_max_slots(0));
}

#[test]
#[should_panic(expected = "payload_arena_bytes must be positive")]
fn zero_arena_panics() {
    let _q = IoQueue::new(QueueConfig::BASE.with_payload_arena_bytes(0));
}

#[test]
#[should_panic(expected = "max_op_bytes must be positive")]
fn zero_op_bytes_panics() {
    let _q = IoQueue::new(QueueConfig::BASE.with_max_op_bytes(0));
}

#[test]
#[should_panic(expected = "max_path_bytes must be positive")]
fn zero_path_bytes_panics() {
    let _q = IoQueue::new(QueueConfig::BASE.with_max_path_bytes(0));
}

#[test]
#[should_panic(expected = "max_gather_pieces must be positive")]
fn zero_gather_pieces_panics() {
    let _q = IoQueue::new(QueueConfig::BASE.with_max_gather_pieces(0));
}

#[cfg(target_pointer_width = "64")]
#[test]
#[should_panic(expected = "max_slots * max_gather_pieces overflow")]
fn gather_table_overflow_panics() {
    let _q = IoQueue::new(
        QueueConfig::BASE
            .with_max_slots(u32::MAX)
            .with_max_gather_pieces(u32::MAX),
    );
}
