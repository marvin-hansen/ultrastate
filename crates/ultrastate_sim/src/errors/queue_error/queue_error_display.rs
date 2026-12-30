// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Display and `Error` implementations for [`QueueError`].

use crate::QueueError;
use std::fmt;

impl fmt::Display for QueueError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Full => f.write_str("io queue capacity exhausted"),
            Self::TooLong => f.write_str("io operation exceeds configured limit"),
            Self::BadOpId => f.write_str("operation id is not pending"),
            Self::Disk(err) => write!(f, "disk error: {err}"),
            Self::Net(err) => write!(f, "network error: {err}"),
        }
    }
}

impl std::error::Error for QueueError {}
