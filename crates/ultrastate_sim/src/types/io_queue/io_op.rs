// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Operation identifiers, submitted operation descriptions, and completion
//! values for [`IoQueue`](crate::IoQueue).

use crate::{OpenFlags, SendOutcome};

/// Identifier returned by [`IoQueue::submit`](crate::IoQueue::submit) and
/// forwarded to [`Disk`](crate::Disk) and [`Sockets`](crate::Sockets) as the
/// caller-numbered operation ID for placed faults.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct OpId {
    raw: u64,
}

impl OpId {
    /// Wraps a raw operation identifier.
    #[must_use]
    pub const fn new(raw: u64) -> Self {
        Self { raw }
    }

    /// Underlying numeric identifier.
    #[must_use]
    pub const fn raw(self) -> u64 {
        self.raw
    }
}

/// A borrowed disk or socket operation submitted to
/// [`IoQueue::submit`](crate::IoQueue::submit).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IoOp<'a> {
    /// Open `path` under `handle`.
    Open {
        /// File handle slot.
        handle: u32,
        /// File or directory path bytes.
        path: &'a [u8],
        /// Open flags.
        flags: OpenFlags,
    },
    /// Close `handle`.
    Close {
        /// File handle slot.
        handle: u32,
    },
    /// Read up to `len` bytes from `handle` at offset `at`.
    Read {
        /// File handle slot.
        handle: u32,
        /// Byte offset inside the file.
        at: u64,
        /// Maximum bytes to read.
        len: usize,
    },
    /// Write `data` to `handle` at offset `at`.
    Write {
        /// File handle slot.
        handle: u32,
        /// Byte offset inside the file.
        at: u64,
        /// Bytes to write.
        data: &'a [u8],
    },
    /// Gathered write of `pieces` to `handle` at offset `at`.
    WriteGather {
        /// File handle slot.
        handle: u32,
        /// Byte offset inside the file.
        at: u64,
        /// Ordered slices copied into the queue arena.
        pieces: &'a [&'a [u8]],
    },
    /// Sync file or directory `handle`.
    Sync {
        /// File or directory handle slot.
        handle: u32,
    },
    /// Data-only sync of regular file `handle`.
    Datasync {
        /// Regular file handle slot.
        handle: u32,
    },
    /// Reserve `len` bytes at `at` on `handle`.
    Reserve {
        /// File handle slot.
        handle: u32,
        /// Starting byte offset.
        at: u64,
        /// Number of bytes to reserve.
        len: u64,
        /// Keep the logical file size unchanged when true.
        keep_size: bool,
    },
    /// Punch a hole of `len` bytes at `at` on `handle`.
    Punch {
        /// File handle slot.
        handle: u32,
        /// Starting byte offset.
        at: u64,
        /// Number of bytes to punch.
        len: u64,
    },
    /// Rename `from` to `to`.
    Rename {
        /// Source path bytes.
        from: &'a [u8],
        /// Destination path bytes.
        to: &'a [u8],
    },
    /// Remove file `path`.
    Remove {
        /// File path bytes.
        path: &'a [u8],
    },
    /// Create directory `path`.
    MakeDir {
        /// Directory path bytes.
        path: &'a [u8],
    },
    /// Truncate regular file `handle` to zero bytes.
    Truncate {
        /// File handle slot.
        handle: u32,
    },
    /// Send stream bytes `data` on `sock`.
    Send {
        /// Socket slot.
        sock: u32,
        /// Bytes to send.
        data: &'a [u8],
    },
    /// Receive up to `len` stream bytes from `sock`.
    Recv {
        /// Socket slot.
        sock: u32,
        /// Maximum bytes to receive.
        len: usize,
    },
    /// Send datagram bytes `data` on `sock`.
    UdpSend {
        /// Socket slot.
        sock: u32,
        /// Datagram bytes to send.
        data: &'a [u8],
    },
    /// Receive one datagram of up to `len` bytes from `sock`.
    UdpRecv {
        /// Socket slot.
        sock: u32,
        /// Maximum bytes to copy into the caller buffer.
        len: usize,
    },
    /// Close socket slot `sock`.
    CloseSock {
        /// Socket slot.
        sock: u32,
    },
}

/// Completion value produced by [`IoQueue::poll`](crate::IoQueue::poll).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IoResult {
    /// Operation succeeded with no byte count.
    Unit,
    /// Bytes read, written, sent (UDP), or received.
    Bytes(usize),
    /// Stream send outcome including the peer socket woken, if any.
    Sent(SendOutcome),
}
