// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! A fault placed on one numbered socket operation.

/// A fault placed on the operation of a given caller-supplied number
/// ([`Sockets::place`](crate::Sockets::place)), whatever the rates are.
///
/// Any variant that does not match the operation it strikes acts as
/// [`PlacedNetFault::Fail`]. [`ShortSend`](Self::ShortSend) and
/// [`PartialRecv`](Self::PartialRecv) deliver 1 byte whole when only 1 byte
/// is requested or available.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PlacedNetFault {
    /// Fail the operation with [`NetError::Io`](crate::NetError::Io).
    Fail,
    /// Refuse a connect with
    /// [`NetError::ConnectionRefused`](crate::NetError::ConnectionRefused).
    ConnectRefused,
    /// Reset an open stream connection with
    /// [`NetError::ConnectionReset`](crate::NetError::ConnectionReset).
    Reset,
    /// Shorten a stream send to `1..n` bytes when `n >= 2`.
    ShortSend,
    /// Shorten a stream receive to `1..n` bytes when `n >= 2`.
    PartialRecv,
    /// Flip one bit of a stream send, or discard a UDP datagram.
    BitFlip,
    /// Drop a UDP datagram while reporting success.
    UdpDrop,
}
