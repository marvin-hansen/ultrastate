// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from longshore's simulator (`longshore_sim`), Apache-2.0;
// see NOTICE.

//! Why a call to simulated sockets failed.

mod net_error_display;

/// Why a call to [`Sockets`](crate::Sockets) failed. Each variant corresponds
/// to a POSIX error condition that an adapter maps back to its own error
/// codes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum NetError {
    /// No valid socket exists under this slot, or it is in the wrong state
    /// (`EBADF`).
    BadSocket,
    /// An argument is out of range or invalid (`EINVAL`).
    Invalid,
    /// The operation cannot complete immediately (`EAGAIN` / `WouldBlock`).
    WouldBlock,
    /// Connection refused by peer or fault injection (`ECONNREFUSED`).
    ConnectionRefused,
    /// Connection reset by peer, cut, or fault injection (`ECONNRESET`).
    ConnectionReset,
    /// Peer closed or direction is shut down (`EPIPE`).
    BrokenPipe,
    /// Socket is not connected (`ENOTCONN`).
    NotConnected,
    /// Address is already bound by an incompatible listener (`EADDRINUSE`).
    AddrInUse,
    /// Unix socket path exceeds 107 bytes (`ENAMETOOLONG`).
    NameTooLong,
    /// No Unix listener exists at this path (`ENOENT`).
    NotFound,
    /// No free socket slot exists in the supplied accept range (`ENFILE`).
    NoFileSlots,
    /// A pre-allocated route, cut, or placed-fault table is full (`ENOSPC`).
    NoSpace,
    /// Operation failed due to an injected fault (`EIO`).
    Io,
}
