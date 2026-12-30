// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from longshore's simulator (`longshore_sim`), Apache-2.0;
// see NOTICE.

//! An IP or Unix-domain socket address.

use crate::NetError;
use std::net::SocketAddr;

/// Maximum length of a Unix socket path in bytes (excluding trailing NUL).
pub(crate) const UNIX_PATH_MAX: usize = 107;

/// Address of a simulated IP or Unix-domain socket.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum NetAddr {
    /// An IPv4 or IPv6 socket address.
    Ip(SocketAddr),
    /// A Unix-domain socket path stored inline without allocation.
    Unix {
        /// Path bytes followed by a trailing NUL byte and zeros.
        bytes: [u8; 108],
        /// Length including the trailing NUL byte.
        len: u8,
    },
}

impl NetAddr {
    /// Creates an IP address.
    #[must_use]
    pub const fn ip(addr: SocketAddr) -> Self {
        Self::Ip(addr)
    }

    /// Creates a Unix-domain socket address from `path` (without trailing NUL).
    ///
    /// # Errors
    ///
    /// [`NetError::Invalid`] if `path` is empty or contains a NUL byte;
    /// [`NetError::NameTooLong`] if `path` exceeds 107 bytes.
    pub fn unix(path: &[u8]) -> Result<Self, NetError> {
        if path.is_empty() || path.contains(&0) {
            return Err(NetError::Invalid);
        }
        if path.len() > UNIX_PATH_MAX {
            return Err(NetError::NameTooLong);
        }
        let mut bytes = [0u8; 108];
        bytes[..path.len()].copy_from_slice(path);
        Ok(Self::Unix {
            bytes,
            len: (path.len() + 1) as u8,
        })
    }

    /// Creates a Unix-domain socket address from a slice already ending in NUL.
    pub(crate) fn unix_with_nul(path_with_nul: &[u8]) -> Result<Self, NetError> {
        let Some((&0, body)) = path_with_nul.split_last() else {
            return Err(NetError::Invalid);
        };
        Self::unix(body)
    }

    /// Returns the IP address if this is [`NetAddr::Ip`].
    #[must_use]
    pub const fn as_ip(&self) -> Option<SocketAddr> {
        match *self {
            Self::Ip(addr) => Some(addr),
            Self::Unix { .. } => None,
        }
    }

    /// Returns the Unix path bytes (without trailing NUL) if this is
    /// [`NetAddr::Unix`].
    #[must_use]
    pub fn as_unix(&self) -> Option<&[u8]> {
        match self {
            Self::Ip(_) => None,
            Self::Unix { bytes, len } => {
                let n = usize::from(*len).saturating_sub(1);
                Some(&bytes[..n])
            }
        }
    }

    /// Returns `true` if this is a Unix-domain address.
    #[must_use]
    pub const fn is_unix(&self) -> bool {
        matches!(self, Self::Unix { .. })
    }
}
