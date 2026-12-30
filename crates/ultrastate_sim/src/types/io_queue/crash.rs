// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Process-exit and power-loss settlement for [`IoQueue`].

use super::IoQueue;
use crate::{Chooser, Disk, Kind, Sockets};

impl IoQueue {
    /// Settles a process exit over queued operations: in canonical order, each
    /// pending network `Send`/`UdpSend` escapes onto `sockets` when
    /// `chooser.below(Kind::Odds, 2) == 0`; pending disk operations are
    /// dropped, the queue is cleared, and [`Disk::process_exit`] runs.
    pub fn process_exit(&mut self, disk: &mut Disk, sockets: &mut Sockets, chooser: &mut Chooser) {
        let n = self.fill_canonical_order();
        for pos in 0..n {
            let idx = self.order_buf[pos];
            let slot = self.slots[idx];
            if slot.is_network_send() && chooser.below(Kind::Odds, 2) == 0 {
                let _res = self.execute_slot(idx, slot, disk, sockets, &mut [], chooser);
            }
        }
        self.clear_all();
        disk.process_exit();
    }

    /// Settles a power loss over queued operations before invoking
    /// [`Disk::power_loss`]:
    ///
    /// 1. In canonical order, each pending network `Send`/`UdpSend` escapes
    ///    onto `sockets` when `chooser.below(Kind::Odds, 2) == 0`.
    /// 2. Pending disk mutations (`Write`, `WriteGather`, `Rename`, `Remove`,
    ///    `MakeDir`, `Truncate`, `Punch`, `Reserve`) are ordered via
    ///    [`Kind::Pick`] (when more than one remains) and each reaches `disk`
    ///    when `chooser.below(Kind::Odds, 2) == 0`.
    /// 3. In canonical order, each pending `Sync`/`Datasync` runs on `disk`
    ///    when `chooser.below(Kind::Odds, 2) == 0`.
    /// 4. The queue is cleared and `disk.power_loss(chooser)` runs.
    pub fn power_loss(&mut self, disk: &mut Disk, sockets: &mut Sockets, chooser: &mut Chooser) {
        let n = self.fill_canonical_order();
        let mut mut_len = 0usize;
        for pos in 0..n {
            let idx = self.order_buf[pos];
            let slot = self.slots[idx];
            if slot.is_network_send() && chooser.below(Kind::Odds, 2) == 0 {
                let _res = self.execute_slot(idx, slot, disk, sockets, &mut [], chooser);
            }
            if slot.is_disk_mutation() {
                self.phase_buf[mut_len] = idx;
                mut_len += 1;
            }
        }
        while mut_len > 0 {
            let pick = if mut_len > 1 {
                chooser.below(Kind::Pick, mut_len as u64) as usize
            } else {
                0
            };
            let idx = self.phase_buf[pick];
            self.phase_buf.copy_within(pick + 1..mut_len, pick);
            mut_len -= 1;
            let slot = self.slots[idx];
            if chooser.below(Kind::Odds, 2) == 0 {
                let _res = self.execute_slot(idx, slot, disk, sockets, &mut [], chooser);
            }
        }
        for pos in 0..n {
            let idx = self.order_buf[pos];
            let slot = self.slots[idx];
            if slot.is_disk_sync() && chooser.below(Kind::Odds, 2) == 0 {
                let _res = self.execute_slot(idx, slot, disk, sockets, &mut [], chooser);
            }
        }
        self.clear_all();
        disk.power_loss(chooser);
    }
}
