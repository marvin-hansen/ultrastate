// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Why an [`IoQueue`](crate::IoQueue) call failed.

mod queue_error_display;

use crate::{DiskError, NetError};

/// Why a call to [`IoQueue`](crate::IoQueue) failed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum QueueError {
    /// The slot table, gather piece table, or payload arena has no room.
    Full,
    /// A payload, path, read/receive length, or gather piece list exceeds
    /// [`QueueConfig`](crate::QueueConfig) limits or the caller's buffer.
    TooLong,
    /// The supplied [`OpId`](crate::OpId) is not pending in the queue.
    BadOpId,
    /// The underlying [`Disk`](crate::Disk) returned an error.
    Disk(DiskError),
    /// The underlying [`Sockets`](crate::Sockets) returned an error.
    Net(NetError),
}

impl From<DiskError> for QueueError {
    fn from(err: DiskError) -> Self {
        Self::Disk(err)
    }
}

impl From<NetError> for QueueError {
    fn from(err: NetError) -> Self {
        Self::Net(err)
    }
}
