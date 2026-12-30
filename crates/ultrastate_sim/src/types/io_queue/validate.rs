// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Limit validation and payload copying for [`IoQueue`].

use super::slot::SlotKind;
use super::{IoOp, IoQueue};
use crate::QueueError;

impl IoQueue {
    pub(super) fn validate_op(&self, op: IoOp<'_>) -> Result<(SlotKind, usize), QueueError> {
        let max_op = self.config.max_op_bytes();
        let max_path = self.config.max_path_bytes();
        match op {
            IoOp::Send { sock, data } => {
                check_len(data.len(), max_op).map(|n| (SlotKind::Send { sock }, n))
            }
            IoOp::Recv { sock, len } => {
                check_len(len, max_op).map(|_| (SlotKind::Recv { sock, len }, 0))
            }
            IoOp::UdpSend { sock, data } => {
                check_len(data.len(), max_op).map(|n| (SlotKind::UdpSend { sock }, n))
            }
            IoOp::UdpRecv { sock, len } => {
                check_len(len, max_op).map(|_| (SlotKind::UdpRecv { sock, len }, 0))
            }
            IoOp::CloseSock { sock } => Ok((SlotKind::CloseSock { sock }, 0)),
            disk_op @ (IoOp::Open { .. }
            | IoOp::Close { .. }
            | IoOp::Read { .. }
            | IoOp::Write { .. }
            | IoOp::WriteGather { .. }
            | IoOp::Sync { .. }
            | IoOp::Datasync { .. }
            | IoOp::Reserve { .. }
            | IoOp::Punch { .. }
            | IoOp::Rename { .. }
            | IoOp::Remove { .. }
            | IoOp::MakeDir { .. }
            | IoOp::Truncate { .. }) => validate_disk_op(
                disk_op,
                max_op,
                max_path,
                self.config.max_gather_pieces() as usize,
            ),
        }
    }

    pub(super) fn copy_op_data(&mut self, slot_idx: usize, off: usize, op: IoOp<'_>) {
        match op {
            IoOp::Open { path, .. } | IoOp::Remove { path } | IoOp::MakeDir { path } => {
                self.arena[off..off + path.len()].copy_from_slice(path);
            }
            IoOp::Write { data, .. } | IoOp::Send { data, .. } | IoOp::UdpSend { data, .. } => {
                self.arena[off..off + data.len()].copy_from_slice(data);
            }
            IoOp::WriteGather { pieces, .. } => {
                let g_base = slot_idx * self.config.max_gather_pieces() as usize;
                let mut dst = off;
                for (i, piece) in pieces.iter().enumerate() {
                    self.gather_lens[g_base + i] = piece.len();
                    self.arena[dst..dst + piece.len()].copy_from_slice(piece);
                    dst += piece.len();
                }
            }
            IoOp::Rename { from, to } => {
                self.arena[off..off + from.len()].copy_from_slice(from);
                let to_off = off + from.len();
                self.arena[to_off..to_off + to.len()].copy_from_slice(to);
            }
            IoOp::Close { .. }
            | IoOp::Read { .. }
            | IoOp::Sync { .. }
            | IoOp::Datasync { .. }
            | IoOp::Reserve { .. }
            | IoOp::Punch { .. }
            | IoOp::Truncate { .. }
            | IoOp::Recv { .. }
            | IoOp::UdpRecv { .. }
            | IoOp::CloseSock { .. } => {}
        }
    }
}

const fn check_len(len: usize, max: usize) -> Result<usize, QueueError> {
    if len > max {
        Err(QueueError::TooLong)
    } else {
        Ok(len)
    }
}

fn validate_disk_op(
    op: IoOp<'_>,
    max_op: usize,
    max_path: usize,
    max_pieces: usize,
) -> Result<(SlotKind, usize), QueueError> {
    match op {
        IoOp::Open {
            handle,
            path,
            flags,
        } => check_len(path.len(), max_path).map(|n| (SlotKind::Open { handle, flags }, n)),
        IoOp::Close { handle } => Ok((SlotKind::Close { handle }, 0)),
        IoOp::Read { handle, at, len } => {
            check_len(len, max_op).map(|_| (SlotKind::Read { handle, at, len }, 0))
        }
        IoOp::Write { handle, at, data } => {
            check_len(data.len(), max_op).map(|n| (SlotKind::Write { handle, at }, n))
        }
        IoOp::WriteGather { handle, at, pieces } => {
            let _p = check_len(pieces.len(), max_pieces)?;
            let mut total = 0usize;
            for piece in pieces {
                total = total.checked_add(piece.len()).ok_or(QueueError::TooLong)?;
            }
            let n = check_len(total, max_op)?;
            Ok((
                SlotKind::WriteGather {
                    handle,
                    at,
                    pieces: pieces.len() as u32,
                },
                n,
            ))
        }
        IoOp::Sync { handle } => Ok((SlotKind::Sync { handle }, 0)),
        IoOp::Datasync { handle } => Ok((SlotKind::Datasync { handle }, 0)),
        IoOp::Reserve {
            handle,
            at,
            len,
            keep_size,
        } => Ok((
            SlotKind::Reserve {
                handle,
                at,
                len,
                keep_size,
            },
            0,
        )),
        IoOp::Punch { handle, at, len } => Ok((SlotKind::Punch { handle, at, len }, 0)),
        IoOp::Rename { from, to } => {
            let a = check_len(from.len(), max_path)?;
            let b = check_len(to.len(), max_path)?;
            let total = a.checked_add(b).ok_or(QueueError::TooLong)?;
            Ok((SlotKind::Rename { from_len: a }, total))
        }
        IoOp::Remove { path } => check_len(path.len(), max_path).map(|n| (SlotKind::Remove, n)),
        IoOp::MakeDir { path } => check_len(path.len(), max_path).map(|n| (SlotKind::MakeDir, n)),
        IoOp::Truncate { handle } => Ok((SlotKind::Truncate { handle }, 0)),
        IoOp::Send { .. }
        | IoOp::Recv { .. }
        | IoOp::UdpSend { .. }
        | IoOp::UdpRecv { .. }
        | IoOp::CloseSock { .. } => Err(QueueError::BadOpId),
    }
}
