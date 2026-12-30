// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Display and Error checks for [`NetError`].

use ultrastate_sim::NetError;

#[test]
fn all_net_errors_display_unique_non_empty_messages() {
    let all = [
        NetError::BadSocket,
        NetError::Invalid,
        NetError::WouldBlock,
        NetError::ConnectionRefused,
        NetError::ConnectionReset,
        NetError::BrokenPipe,
        NetError::NotConnected,
        NetError::AddrInUse,
        NetError::NameTooLong,
        NetError::NotFound,
        NetError::NoFileSlots,
        NetError::NoSpace,
        NetError::Io,
    ];
    let mut texts: Vec<String> = all.iter().map(ToString::to_string).collect();
    assert!(texts.iter().all(|t| !t.is_empty()));
    let err: &dyn std::error::Error = &NetError::WouldBlock;
    assert_eq!(err.to_string(), NetError::WouldBlock.to_string());
    texts.sort();
    texts.dedup();
    assert_eq!(texts.len(), all.len());
}
