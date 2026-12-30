// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Validation and accessors for [`NetAddr`].

use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use ultrastate_sim::{NetAddr, NetError};

const IP: SocketAddr = SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), 4242);

#[test]
fn ip_and_unix_boundary_lengths_and_accessors() {
    let ip = NetAddr::ip(IP);
    assert_eq!(ip.as_ip(), Some(IP));
    assert_eq!(ip.as_unix(), None);
    assert!(!ip.is_unix());

    let max_path = [b'a'; 107];
    let unix = NetAddr::unix(&max_path).expect("max length accepted");
    assert_eq!(unix.as_ip(), None);
    assert_eq!(unix.as_unix(), Some(&max_path[..]));
    assert!(unix.is_unix());

    assert_eq!(NetAddr::unix(&[b'a'; 108]), Err(NetError::NameTooLong));
    assert_eq!(NetAddr::unix(b""), Err(NetError::Invalid));
    assert_eq!(NetAddr::unix(b"ab\0cd"), Err(NetError::Invalid));
}
