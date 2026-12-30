// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from longshore's simulator (`longshore_sim`), Apache-2.0;
// see NOTICE.

//! Fixed-capacity ring queue of packet slot indices.

pub(super) struct Ring {
    slots: Box<[u32]>,
    head: usize,
    len: usize,
}

impl Ring {
    pub(super) fn new(room: u32) -> Self {
        Self {
            slots: vec![0; room as usize].into_boxed_slice(),
            head: 0,
            len: 0,
        }
    }

    pub(super) const fn len(&self) -> usize {
        self.len
    }

    pub(super) const fn is_full(&self) -> bool {
        self.len == self.slots.len()
    }

    pub(super) fn push(&mut self, slot: u32) {
        let at = (self.head + self.len) % self.slots.len();
        self.slots[at] = slot;
        self.len += 1;
    }

    pub(super) fn front(&self) -> Option<u32> {
        (self.len > 0).then(|| self.slots[self.head])
    }

    pub(super) fn pop(&mut self) -> Option<u32> {
        if self.len == 0 {
            return None;
        }
        let slot = self.slots[self.head];
        self.head = (self.head + 1) % self.slots.len();
        self.len -= 1;
        Some(slot)
    }

    pub(super) fn at(&self, offset: usize) -> u32 {
        self.slots[(self.head + offset) % self.slots.len()]
    }
}
