// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! A fault by any name, and the disk's.

use ultrastate_sim::Fault;

#[test]
fn a_fault_is_its_name() {
    let dropped = Fault::new("PacketDropped");
    assert_eq!(dropped.name(), "PacketDropped");
    assert_eq!(dropped, Fault::new("PacketDropped"));
    assert_eq!(Fault::new("SyncFail"), Fault::SYNC_FAIL);
    assert_eq!(Fault::new("ConnectRefused"), Fault::CONNECT_REFUSED);
    assert_eq!(Fault::new("Reset"), Fault::RESET);
    assert_eq!(Fault::new("ShortSend"), Fault::SHORT_SEND);
    assert_eq!(Fault::new("PartialRecv"), Fault::PARTIAL_RECV);
    assert_eq!(Fault::new("Delay"), Fault::DELAY);
    assert_eq!(Fault::new("UdpDrop"), Fault::UDP_DROP);
    assert_eq!(Fault::new("Reorder"), Fault::REORDER);
    assert_eq!(Fault::new("Loss"), Fault::LOSS);
    assert_eq!(Fault::new("Duplicate"), Fault::DUPLICATE);
    assert_eq!(Fault::new("PowerLoss"), Fault::POWER_LOSS);
    assert_eq!(Fault::new("Placed"), Fault::PLACED);
    assert_eq!(Fault::new("ByteShortWrite"), Fault::BYTE_SHORT_WRITE);
    assert_eq!(Fault::new("ShortRead"), Fault::SHORT_READ);
    let known = [
        Fault::SHORT_WRITE,
        Fault::TORN_REPORTED,
        Fault::TORN_SILENT,
        Fault::LOST_REPORTED,
        Fault::LOST_SILENT,
        Fault::MISDIRECTED,
        Fault::READ_ERROR,
        Fault::BIT_FLIP,
        Fault::SYNC_FAIL,
        Fault::RESERVE_REFUSED,
        Fault::PUNCH_REFUSED,
        Fault::BYTE_SHORT_WRITE,
        Fault::SHORT_READ,
        Fault::CONNECT_REFUSED,
        Fault::RESET,
        Fault::SHORT_SEND,
        Fault::PARTIAL_RECV,
        Fault::DELAY,
        Fault::UDP_DROP,
        Fault::REORDER,
        Fault::LOSS,
        Fault::DUPLICATE,
        Fault::POWER_LOSS,
        Fault::PLACED,
    ];
    let mut names: Vec<&str> = known.iter().map(|f| f.name()).collect();
    names.sort_unstable();
    names.dedup();
    assert_eq!(names.len(), known.len());
}
