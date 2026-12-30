// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! A socket error as text.

use crate::NetError;
use std::fmt;

impl fmt::Display for NetError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::BadSocket => "invalid socket slot or state",
            Self::Invalid => "an argument is out of range",
            Self::WouldBlock => "operation would block",
            Self::ConnectionRefused => "connection refused",
            Self::ConnectionReset => "connection reset",
            Self::BrokenPipe => "broken pipe",
            Self::NotConnected => "socket is not connected",
            Self::AddrInUse => "address already in use",
            Self::NameTooLong => "unix socket path is too long",
            Self::NotFound => "no listener at this path",
            Self::NoFileSlots => "no free socket slot in accept range",
            Self::NoSpace => "socket table capacity exhausted",
            Self::Io => "simulated network fault",
        })
    }
}

impl std::error::Error for NetError {}
