// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Placed network faults keyed by caller-supplied operation numbers.

use crate::{NetError, PlacedNetFault};

#[derive(Clone, Copy, Hash)]
pub(super) struct PlacedEntry {
    pub(super) op: u64,
    pub(super) fault: PlacedNetFault,
    pub(super) used: bool,
}

impl PlacedEntry {
    pub(super) const EMPTY: Self = Self {
        op: 0,
        fault: PlacedNetFault::Fail,
        used: true,
    };
}

#[derive(Clone)]
pub(super) struct PlacedTable {
    entries: Box<[PlacedEntry]>,
    len: usize,
}

impl PlacedTable {
    pub(super) fn new(cap: usize) -> Self {
        Self {
            entries: vec![PlacedEntry::EMPTY; cap].into_boxed_slice(),
            len: 0,
        }
    }

    pub(super) fn place(&mut self, op: u64, fault: PlacedNetFault) -> Result<(), NetError> {
        if op == 0 {
            return Err(NetError::Invalid);
        }
        if let Some(existing) = self.entries[..self.len]
            .iter_mut()
            .find(|e| !e.used && e.op == op)
        {
            existing.fault = fault;
            return Ok(());
        }
        let entry = PlacedEntry {
            op,
            fault,
            used: false,
        };
        if let Some(reuse) = self.entries[..self.len].iter_mut().find(|e| e.used) {
            *reuse = entry;
            return Ok(());
        }
        if self.len >= self.entries.len() {
            return Err(NetError::NoSpace);
        }
        self.entries[self.len] = entry;
        self.len += 1;
        Ok(())
    }

    pub(super) fn take(&mut self, op: u64) -> Option<PlacedNetFault> {
        if op == 0 {
            return None;
        }
        let mut found = None;
        for entry in &mut self.entries[..self.len] {
            if !entry.used && entry.op == op {
                entry.used = true;
                found = Some(entry.fault);
            }
        }
        found
    }

    pub(super) fn waiting(&self) -> impl Iterator<Item = (u64, PlacedNetFault)> + '_ {
        self.entries[..self.len]
            .iter()
            .filter(|e| !e.used)
            .map(|e| (e.op, e.fault))
    }
}
