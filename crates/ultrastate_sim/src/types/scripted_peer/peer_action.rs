// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Scripted raw-byte actions and step outcomes for [`ScriptedPeer`](crate::ScriptedPeer).

/// One protocol-agnostic action executed by [`ScriptedPeer`](crate::ScriptedPeer).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PeerAction {
    /// Produces no I/O this step and advances the script.
    Stall,
    /// Closes the attached socket (or marks a packet-link peer closed).
    Close,
    /// Receives one message/chunk into internal scratch, then closes.
    RecvThenClose,
    /// Sends `count` copies of `byte` across one or more chunks sized by the
    /// peer's scratch buffer.
    Flood {
        /// Byte value repeated in every chunk.
        byte: u8,
        /// Total number of bytes to emit.
        count: u32,
    },
    /// Sends raw bytes `payload[offset..offset + len]` supplied by the caller.
    SendBytes {
        /// Starting byte offset inside the peer's payload buffer.
        offset: u32,
        /// Number of bytes to send.
        len: u32,
    },
    /// Receives raw bytes, flips `bit` (`0..8`) at `offset` if within bounds,
    /// and sends the modified bytes back.
    FlipBit {
        /// Byte offset inside the received frame to flip.
        offset: u32,
        /// Bit index (`0..8`) to XOR.
        bit: u8,
    },
    /// Replays the last received bytes (receiving one frame first if none has
    /// been buffered yet).
    ReplayLast,
}

/// Outcome of one call to [`ScriptedPeer::step_sockets`](crate::ScriptedPeer::step_sockets)
/// or [`ScriptedPeer::step_link`](crate::ScriptedPeer::step_link).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PeerStep {
    /// All scripted actions finished or the peer is closed.
    Done,
    /// Executed [`PeerAction::Stall`].
    Stalled,
    /// Closed the transport or marked the link peer closed.
    Closed,
    /// Received `n` bytes (for example, stream EOF `0` while awaiting input).
    Received(usize),
    /// Sent `n` bytes.
    Sent(usize),
    /// Transport had no data or buffer space available; cursor did not advance.
    Waiting,
}
