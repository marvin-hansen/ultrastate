// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from longshore's simulator (`longshore_sim`), Apache-2.0;
// see NOTICE.

//! Why a packet link refused a packet.

mod packet_error_display;

/// Why a packet was not taken by [`PacketLink::send`](crate::PacketLink::send).
/// Nothing changed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PacketError {
    /// No slot is free, or the sender's queue is full: try after the next
    /// [`PacketLink::turn`](crate::PacketLink::turn), or once the other end
    /// has received.
    Full,
    /// Longer than the longest packet the link was built for.
    TooLong,
}
