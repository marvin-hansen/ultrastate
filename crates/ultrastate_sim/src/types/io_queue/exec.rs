// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Executing a stored [`IoQueue`] slot against [`Disk`] and [`Sockets`].

use super::slot::{ArenaGather, Slot, SlotKind};
use super::{IoQueue, IoResult};
use crate::{Chooser, Disk, QueueError, Sockets};

impl IoQueue {
    pub(super) fn execute_slot(
        &self,
        slot_idx: usize,
        slot: Slot,
        disk: &mut Disk,
        sockets: &mut Sockets,
        rx_buf: &mut [u8],
        chooser: &mut Chooser,
    ) -> Result<IoResult, QueueError> {
        let bytes = &self.arena[slot.arena_off..slot.arena_off + slot.arena_len];
        match slot.kind {
            SlotKind::Send { .. }
            | SlotKind::Recv { .. }
            | SlotKind::UdpSend { .. }
            | SlotKind::UdpRecv { .. }
            | SlotKind::CloseSock { .. } => exec_net(slot, bytes, sockets, rx_buf, chooser),
            SlotKind::Open { .. }
            | SlotKind::Close { .. }
            | SlotKind::Read { .. }
            | SlotKind::Write { .. }
            | SlotKind::WriteGather { .. }
            | SlotKind::Sync { .. }
            | SlotKind::Datasync { .. }
            | SlotKind::Reserve { .. }
            | SlotKind::Punch { .. }
            | SlotKind::Rename { .. }
            | SlotKind::Remove
            | SlotKind::MakeDir
            | SlotKind::Truncate { .. } => {
                let g_base = slot_idx * self.config.max_gather_pieces() as usize;
                let lens = &self.gather_lens[g_base..];
                exec_disk(slot, bytes, lens, disk, rx_buf, chooser)
            }
        }
    }
}

fn exec_disk(
    slot: Slot,
    bytes: &[u8],
    gather_lens: &[usize],
    disk: &mut Disk,
    rx_buf: &mut [u8],
    chooser: &mut Chooser,
) -> Result<IoResult, QueueError> {
    let op_id = slot.op_id;
    match slot.kind {
        SlotKind::Open { handle, flags } => unit(disk.open(handle, bytes, flags, op_id)),
        SlotKind::Close { handle } => unit(disk.close(handle, op_id)),
        SlotKind::Read { handle, at, len } => {
            let dst = rx_buf.get_mut(..len).ok_or(QueueError::TooLong)?;
            Ok(IoResult::Bytes(disk.read(handle, at, dst, op_id, chooser)?))
        }
        SlotKind::Write { handle, at } => Ok(IoResult::Bytes(
            disk.write(handle, at, bytes, op_id, chooser)?,
        )),
        SlotKind::WriteGather { handle, at, pieces } => {
            let gather = ArenaGather::new(bytes, &gather_lens[..pieces as usize]);
            Ok(IoResult::Bytes(
                disk.write_gather(handle, at, &gather, op_id, chooser)?,
            ))
        }
        SlotKind::Sync { handle } => unit(disk.sync(handle, op_id, chooser)),
        SlotKind::Datasync { handle } => unit(disk.datasync(handle, op_id, chooser)),
        SlotKind::Reserve {
            handle,
            at,
            len,
            keep_size,
        } => unit(disk.reserve(handle, at, len, keep_size, op_id, chooser)),
        SlotKind::Punch { handle, at, len } => unit(disk.punch(handle, at, len, op_id, chooser)),
        SlotKind::Rename { from_len } => {
            unit(disk.rename(&bytes[..from_len], &bytes[from_len..], op_id))
        }
        SlotKind::Remove => unit(disk.remove(bytes, op_id)),
        SlotKind::MakeDir => unit(disk.make_dir(bytes, op_id)),
        SlotKind::Truncate { handle } => unit(disk.truncate(handle, op_id)),
        SlotKind::Send { .. }
        | SlotKind::Recv { .. }
        | SlotKind::UdpSend { .. }
        | SlotKind::UdpRecv { .. }
        | SlotKind::CloseSock { .. } => Ok(IoResult::Unit),
    }
}

fn unit<E: Into<QueueError>>(res: Result<(), E>) -> Result<IoResult, QueueError> {
    res.map(|()| IoResult::Unit).map_err(Into::into)
}

fn exec_net(
    slot: Slot,
    bytes: &[u8],
    sockets: &mut Sockets,
    rx_buf: &mut [u8],
    chooser: &mut Chooser,
) -> Result<IoResult, QueueError> {
    let op_id = slot.op_id;
    match slot.kind {
        SlotKind::Send { sock } => Ok(IoResult::Sent(sockets.send(sock, bytes, op_id, chooser)?)),
        SlotKind::Recv { sock, len } => {
            let dst = rx_buf.get_mut(..len).ok_or(QueueError::TooLong)?;
            Ok(IoResult::Bytes(sockets.recv(sock, dst, op_id, chooser)?))
        }
        SlotKind::UdpSend { sock } => Ok(IoResult::Bytes(
            sockets.udp_send(sock, bytes, op_id, chooser)?,
        )),
        SlotKind::UdpRecv { sock, len } => {
            let dst = rx_buf.get_mut(..len).ok_or(QueueError::TooLong)?;
            Ok(IoResult::Bytes(sockets.udp_recv(sock, dst, op_id)?))
        }
        SlotKind::CloseSock { sock } => sockets
            .close(sock)
            .map(|()| IoResult::Unit)
            .map_err(QueueError::from),
        SlotKind::Open { .. }
        | SlotKind::Close { .. }
        | SlotKind::Read { .. }
        | SlotKind::Write { .. }
        | SlotKind::WriteGather { .. }
        | SlotKind::Sync { .. }
        | SlotKind::Datasync { .. }
        | SlotKind::Reserve { .. }
        | SlotKind::Punch { .. }
        | SlotKind::Rename { .. }
        | SlotKind::Remove
        | SlotKind::MakeDir
        | SlotKind::Truncate { .. } => Ok(IoResult::Unit),
    }
}
