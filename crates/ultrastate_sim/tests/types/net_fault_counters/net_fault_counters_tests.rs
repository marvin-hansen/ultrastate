// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Default and populated getters for [`NetFaultCounters`].

use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use ultrastate_sim::{Chooser, NetConfig, NetFaultCounters, PlacedNetFault, Sockets};

const ADDR: SocketAddr = SocketAddr::new(IpAddr::V4(Ipv4Addr::new(192, 0, 2, 40)), 5000);

#[test]
fn default_is_zero_and_each_counter_reads_its_own_slot() {
    let z = NetFaultCounters::default();
    assert_eq!(
        [
            z.connect_refused(),
            z.reset(),
            z.short_send(),
            z.partial_recv(),
            z.bit_flip(),
            z.udp_drop(),
            z.placed_fail(),
        ],
        [0; 7]
    );

    let mut s = Sockets::new(NetConfig::BASE.with_sockets_max(4));
    let mut c = Chooser::seeded(1);
    assert_eq!(s.listen(0, ADDR, false), Ok(()));
    assert_eq!(s.place(1, PlacedNetFault::ConnectRefused), Ok(()));
    assert!(s.connect(2, ADDR, 1, &mut c).is_err());
    assert_eq!(s.counters().connect_refused(), 1);
    assert_eq!(s.counters().placed_fail(), 0);
}
