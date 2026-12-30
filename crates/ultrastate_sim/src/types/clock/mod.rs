// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Per-machine clock derived from global monotonic simulation time.

mod digest;

/// A machine's local clock backed by a single global monotonic simulation clock
/// (`global_now_ns`).
///
/// The local monotonic reading scales `global_now_ns` by a fixed drift offset
/// in parts per million (`-500_000..=500_000`). The wall clock adds an
/// independent signed offset that supports forward and backward jumps without
/// altering `global_now_ns` or `local_mono_ns`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Clock {
    global_now_ns: u64,
    drift_ppm: i32,
    mono_base_ns: u64,
    wall_base_ns: u64,
    wall_offset_ns: i128,
}

impl Clock {
    /// Default wall-clock epoch: 2026-01-01T00:00:00Z in nanoseconds.
    pub const DEFAULT_WALL_EPOCH_NS: u64 = 1_767_225_600_000_000_000;
    /// Maximum supported magnitude of [`drift_ppm`](Self::drift_ppm).
    pub const MAX_DRIFT_PPM: i32 = 500_000;

    /// A clock at `global_now_ns = 0` with zero drift, zero monotonic base,
    /// and [`DEFAULT_WALL_EPOCH_NS`](Self::DEFAULT_WALL_EPOCH_NS).
    #[must_use]
    pub const fn new() -> Self {
        Self {
            global_now_ns: 0,
            drift_ppm: 0,
            mono_base_ns: 0,
            wall_base_ns: Self::DEFAULT_WALL_EPOCH_NS,
            wall_offset_ns: 0,
        }
    }

    /// Returns this clock with `drift_ppm` applied.
    ///
    /// # Panics
    ///
    /// If `drift_ppm` is outside `-500_000..=500_000`.
    #[must_use]
    pub const fn with_drift_ppm(mut self, drift_ppm: i32) -> Self {
        assert!(
            drift_ppm >= -Self::MAX_DRIFT_PPM && drift_ppm <= Self::MAX_DRIFT_PPM,
            "drift_ppm out of range"
        );
        self.drift_ppm = drift_ppm;
        self
    }

    /// Returns this clock with `mono_base_ns` as its starting monotonic reading.
    #[must_use]
    pub const fn with_mono_base_ns(mut self, mono_base_ns: u64) -> Self {
        self.mono_base_ns = mono_base_ns;
        self
    }

    /// Returns this clock with `wall_base_ns` as its starting wall epoch.
    #[must_use]
    pub const fn with_wall_base_ns(mut self, wall_base_ns: u64) -> Self {
        self.wall_base_ns = wall_base_ns;
        self
    }

    /// Replaces `drift_ppm` retroactively for `global_now_ns` readings. Changing
    /// to a smaller drift rate can move [`local_mono_ns`](Self::local_mono_ns)
    /// backward.
    ///
    /// # Panics
    ///
    /// If `drift_ppm` is outside `-500_000..=500_000`.
    pub fn set_drift_ppm(&mut self, drift_ppm: i32) {
        assert!(
            (-Self::MAX_DRIFT_PPM..=Self::MAX_DRIFT_PPM).contains(&drift_ppm),
            "drift_ppm out of range: {drift_ppm}"
        );
        self.drift_ppm = drift_ppm;
    }

    /// Global monotonic simulation time observed by this clock.
    #[must_use]
    pub const fn global_now_ns(&self) -> u64 {
        self.global_now_ns
    }

    /// Fixed monotonic drift offset in parts per million.
    #[must_use]
    pub const fn drift_ppm(&self) -> i32 {
        self.drift_ppm
    }

    /// Cumulative wall-clock jump offset in nanoseconds.
    #[must_use]
    pub const fn wall_offset_ns(&self) -> i128 {
        self.wall_offset_ns
    }

    /// Monotonically advances `global_now_ns` to at least `now_ns`.
    pub fn set_global_now_ns(&mut self, now_ns: u64) {
        self.global_now_ns = self.global_now_ns.max(now_ns);
    }

    /// Advances `global_now_ns` by `delta_ns`, saturating at `u64::MAX`.
    pub const fn advance_ns(&mut self, delta_ns: u64) {
        self.global_now_ns = self.global_now_ns.saturating_add(delta_ns);
    }

    /// Local drifted monotonic reading in nanoseconds.
    #[must_use]
    pub fn local_mono_ns(&self) -> u64 {
        let factor = if self.drift_ppm >= 0 {
            1_000_000u128 + u128::from(self.drift_ppm.unsigned_abs())
        } else {
            1_000_000u128 - u128::from(self.drift_ppm.unsigned_abs())
        };
        let scaled = u128::from(self.global_now_ns).saturating_mul(factor) / 1_000_000;
        let total = scaled.saturating_add(u128::from(self.mono_base_ns));
        u64::try_from(total.min(u128::from(u64::MAX))).unwrap_or(u64::MAX)
    }

    /// Local jumpable wall-clock reading in nanoseconds, clamped to
    /// `0..=u64::MAX`.
    #[must_use]
    pub fn wall_ns(&self) -> u64 {
        let raw = i128::from(self.wall_base_ns)
            .saturating_add(i128::from(self.local_mono_ns()))
            .saturating_add(self.wall_offset_ns);
        u64::try_from(raw.clamp(0, i128::from(u64::MAX))).unwrap_or(0)
    }

    /// Local wall-clock time in whole seconds.
    #[must_use]
    pub fn unix_secs(&self) -> u64 {
        self.wall_ns() / 1_000_000_000
    }

    /// Jumps the wall clock forward or backward by `delta_ns` without altering
    /// `global_now_ns` or [`local_mono_ns`](Self::local_mono_ns).
    pub fn jump_wall_ns(&mut self, delta_ns: i64) {
        self.wall_offset_ns = self.wall_offset_ns.saturating_add(i128::from(delta_ns));
    }
}

impl Default for Clock {
    fn default() -> Self {
        Self::new()
    }
}
