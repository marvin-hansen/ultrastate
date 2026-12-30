// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! A packet error as text.

use crate::PacketError;
use std::fmt;

impl fmt::Display for PacketError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Full => "the packet link or transmit queue is full",
            Self::TooLong => "the packet exceeds the link's maximum packet size",
        })
    }
}

impl std::error::Error for PacketError {}
