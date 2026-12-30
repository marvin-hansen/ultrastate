// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Display and Error checks for [`PacketError`].

use ultrastate_sim::PacketError;

#[test]
fn packet_error_displays_meaningful_messages() {
    let full = PacketError::Full.to_string();
    let too_long = PacketError::TooLong.to_string();
    assert!(!full.is_empty() && !too_long.is_empty());
    assert_ne!(full, too_long);
    let err: &dyn std::error::Error = &PacketError::Full;
    assert_eq!(err.to_string(), full);
}
