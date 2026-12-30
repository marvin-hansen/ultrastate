// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Display, `Error`, and `From` tests for [`QueueError`].

use ultrastate_sim::{DiskError, NetError, QueueError};

fn assert_is_error<E: std::error::Error>(_: E) {}

#[test]
fn queue_error_display_and_conversions() {
    assert_eq!(QueueError::Full.to_string(), "io queue capacity exhausted");
    assert_eq!(
        QueueError::TooLong.to_string(),
        "io operation exceeds configured limit"
    );
    assert_eq!(
        QueueError::BadOpId.to_string(),
        "operation id is not pending"
    );
    let disk_err = DiskError::NotFound;
    assert_eq!(
        QueueError::from(disk_err).to_string(),
        format!("disk error: {disk_err}")
    );
    let net_err = NetError::WouldBlock;
    assert_eq!(
        QueueError::from(net_err).to_string(),
        format!("network error: {net_err}")
    );
    assert_is_error(QueueError::Full);
    assert_is_error(QueueError::TooLong);
    assert_is_error(QueueError::BadOpId);
    assert_is_error(QueueError::from(DiskError::Io));
    assert_is_error(QueueError::from(NetError::ConnectionReset));
}
