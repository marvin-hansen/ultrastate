// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Tests for [`Clock`].

use ultrastate_sim::{Clock, Digest, Digester};

fn timed(c: &Clock) -> u128 {
    let mut d = Digester::new();
    c.digest(&mut d);
    d.digest()
}

fn untimed(c: &Clock) -> u128 {
    let mut d = Digester::new();
    c.digest_untimed(&mut d);
    d.digest()
}

#[test]
fn defaults_and_monotonic_advance() {
    let mut c = Clock::default();
    assert_eq!(c.global_now_ns(), 0);
    assert_eq!(c.drift_ppm(), 0);
    assert_eq!(c.wall_offset_ns(), 0);
    assert_eq!(c.local_mono_ns(), 0);
    assert_eq!(c.wall_ns(), Clock::DEFAULT_WALL_EPOCH_NS);
    assert_eq!(c.unix_secs(), Clock::DEFAULT_WALL_EPOCH_NS / 1_000_000_000);

    c.advance_ns(2_500_000_000);
    assert_eq!(c.global_now_ns(), 2_500_000_000);
    assert_eq!(c.local_mono_ns(), 2_500_000_000);
    assert_eq!(c.wall_ns(), Clock::DEFAULT_WALL_EPOCH_NS + 2_500_000_000);

    // set_global_now_ns never moves backward.
    c.set_global_now_ns(1_000);
    assert_eq!(c.global_now_ns(), 2_500_000_000);
    c.set_global_now_ns(5_000_000_000);
    assert_eq!(c.global_now_ns(), 5_000_000_000);
    c.advance_ns(u64::MAX);
    assert_eq!(c.global_now_ns(), u64::MAX);
}

#[test]
fn positive_and_negative_drift_and_bases() {
    let mut fast = Clock::new()
        .with_drift_ppm(100_000)
        .with_mono_base_ns(500)
        .with_wall_base_ns(10_000_000_000);
    fast.advance_ns(1_000_000);
    assert_eq!(fast.drift_ppm(), 100_000);
    assert_eq!(fast.local_mono_ns(), 1_100_500);
    assert_eq!(fast.wall_ns(), 10_001_100_500);

    fast.set_drift_ppm(-250_000);
    assert_eq!(fast.drift_ppm(), -250_000);
    assert_eq!(fast.local_mono_ns(), 750_500);

    fast.set_drift_ppm(0);
    assert_eq!(fast.local_mono_ns(), 1_000_500);

    let mut sat = Clock::new().with_drift_ppm(Clock::MAX_DRIFT_PPM);
    sat.advance_ns(u64::MAX);
    assert_eq!(sat.local_mono_ns(), u64::MAX);

    let mut min_drift = Clock::new().with_drift_ppm(-Clock::MAX_DRIFT_PPM);
    min_drift.advance_ns(1_000_000);
    assert_eq!(min_drift.local_mono_ns(), 500_000);
    min_drift.set_drift_ppm(Clock::MAX_DRIFT_PPM);
    assert_eq!(min_drift.local_mono_ns(), 1_500_000);
    min_drift.set_drift_ppm(-Clock::MAX_DRIFT_PPM);
    assert_eq!(min_drift.local_mono_ns(), 500_000);
}

#[test]
fn wall_clock_jumps_do_not_alter_global_or_monotonic() {
    let mut c = Clock::new().with_wall_base_ns(5_000_000_000);
    c.advance_ns(1_000_000_000);
    c.jump_wall_ns(3_000_000_000);
    assert_eq!(c.global_now_ns(), 1_000_000_000);
    assert_eq!(c.local_mono_ns(), 1_000_000_000);
    assert_eq!(c.wall_ns(), 9_000_000_000);
    assert_eq!(c.unix_secs(), 9);
    assert_eq!(c.wall_offset_ns(), 3_000_000_000);

    c.jump_wall_ns(-20_000_000_000);
    assert_eq!(c.global_now_ns(), 1_000_000_000);
    assert_eq!(c.local_mono_ns(), 1_000_000_000);
    assert_eq!(c.wall_ns(), 0);
    assert_eq!(c.unix_secs(), 0);
    assert_eq!(c.wall_offset_ns(), -17_000_000_000);

    let mut high = Clock::new().with_wall_base_ns(u64::MAX - 5);
    high.jump_wall_ns(100);
    assert_eq!(high.wall_ns(), u64::MAX);
}

#[test]
fn timed_and_untimed_digest_modes() {
    let a = Clock::new();
    let mut b = Clock::new();
    b.advance_ns(99_999);
    assert_ne!(timed(&a), timed(&b));
    assert_eq!(untimed(&a), untimed(&b));

    let drifted = Clock::new().with_drift_ppm(1);
    assert_ne!(untimed(&a), untimed(&drifted));

    let jumped = {
        let mut c = Clock::new();
        c.jump_wall_ns(-5);
        c
    };
    assert_ne!(untimed(&a), untimed(&jumped));

    let mono = Clock::new().with_mono_base_ns(1);
    assert_ne!(untimed(&a), untimed(&mono));

    let wall = Clock::new().with_wall_base_ns(1);
    assert_ne!(untimed(&a), untimed(&wall));
}

#[test]
#[should_panic(expected = "drift_ppm out of range")]
fn with_drift_above_limit_panics() {
    let _c = Clock::new().with_drift_ppm(Clock::MAX_DRIFT_PPM + 1);
}

#[test]
#[should_panic(expected = "drift_ppm out of range")]
fn with_drift_below_limit_panics() {
    let _c = Clock::new().with_drift_ppm(-Clock::MAX_DRIFT_PPM - 1);
}

#[test]
#[should_panic(expected = "drift_ppm out of range")]
fn set_drift_above_range_panics() {
    let mut c = Clock::new();
    c.set_drift_ppm(500_001);
}

#[test]
#[should_panic(expected = "drift_ppm out of range")]
fn set_drift_below_range_panics() {
    let mut c = Clock::new();
    c.set_drift_ppm(-500_001);
}
