// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from longshore's simulator (`longshore_sim`), Apache-2.0;
// see NOTICE.

//! Which direction of a stream socket to shut down.

/// Direction passed to [`Sockets::shutdown`](crate::Sockets::shutdown).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Shut {
    /// Stop receiving; pending bytes are discarded and future reads return 0.
    Read,
    /// Stop sending; peer sees EOF once queued bytes drain.
    Write,
    /// Shut down both directions.
    Both,
}
