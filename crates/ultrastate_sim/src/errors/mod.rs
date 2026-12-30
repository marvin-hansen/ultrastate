// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The errors.

mod disk_error;
mod net_error;
mod packet_error;
mod queue_error;

pub use disk_error::DiskError;
pub use net_error::NetError;
pub use packet_error::PacketError;
pub use queue_error::QueueError;
