// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Packet-boundary mark tracking, wrap-around, `forget`, and `reset` tests.

use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use ultrastate_sim::{Chooser, NetConfig, NetError, Sockets};

const ADDR: SocketAddr = SocketAddr::new(IpAddr::V4(Ipv4Addr::new(192, 0, 2, 50)), 7000);

#[test]
fn packet_marks_ahead_forget_reset_and_capacity_edges() {
    let cfg = NetConfig::BASE
        .with_sockets_max(4)
        .with_rx_buf_bytes(64)
        .with_packet_marks(2);
    let mut s = Sockets::new(cfg);
    let mut c = Chooser::seeded(1);
    assert_eq!(s.listen(0, ADDR, false), Ok(()));
    assert_eq!(s.connect(2, ADDR, 0, &mut c), Err(NetError::WouldBlock));
    assert_eq!(s.accept(0, 1), Ok(()));

    // end_sends=false marks firm=false; partial read advances `read > 0`.
    assert_eq!(s.send(2, b"hello", 0, &mut c).expect("p1").bytes(), 5);
    assert_eq!(s.send(2, b"world", 0, &mut c).expect("p2").bytes(), 5);
    assert_eq!(
        s.send(2, b"!!!", 0, &mut c)
            .expect("p3 exceeds cap 2")
            .bytes(),
        3
    );
    assert_eq!(s.packet_marks_ahead(1), (true, false, 5));
    let mut buf = [0u8; 16];
    assert_eq!(s.recv(1, &mut buf[..2], 0, &mut c), Ok(2));
    // Now mid-packet (3 bytes left before second mark at offset 5 -> 5 - 2 = 3).
    assert_eq!(s.packet_marks_ahead(1), (false, false, 3));
    assert_eq!(s.recv(1, &mut buf[..3], 0, &mut c), Ok(3));
    // Now at second mark (8 bytes before EOF of unread 10 bytes).
    s.end_sends(2, true);
    assert_eq!(s.send(2, b"zz", 0, &mut c).expect("p4").bytes(), 2);
    assert_eq!(s.packet_marks_ahead(1), (true, false, 8));
    assert_eq!(s.recv(1, &mut buf[..8], 0, &mut c), Ok(8));
    assert_eq!(s.packet_marks_ahead(1), (true, true, 2));

    // close(1) forgets socket 1's marks without touching socket 2 or panicking OOB.
    assert_eq!(s.send(1, b"q", 0, &mut c).expect("to 2").bytes(), 1);
    assert_eq!(s.packet_marks_ahead(2), (true, false, 1));
    assert_eq!(s.close(1), Ok(()));
    assert_eq!(s.packet_marks_ahead(1), (false, false, 2));
    assert_eq!(s.packet_marks_ahead(2), (true, false, 1));

    // Out-of-bounds end_sends and drop_process reset both marks and log.
    s.end_sends(99, true);
    #[cfg(not(ultrastate_explore))]
    {
        let mut lens = [0u32; 4];
        assert!(s.last_packets(&mut lens).1 > 0);
    }
    s.drop_process();
    assert_eq!(s.packet_marks_ahead(1), (false, false, 0));
    let mut lens = [0u32; 4];
    assert_eq!(s.last_packets(&mut lens), (0, 0));

    // marks_per_socket=0 stores no marks without panicking.
    let mut z = Sockets::new(cfg.with_packet_marks(0));
    assert_eq!(z.listen(0, ADDR, false), Ok(()));
    assert_eq!(z.connect(2, ADDR, 0, &mut c), Err(NetError::WouldBlock));
    assert_eq!(z.accept(0, 1), Ok(()));
    assert_eq!(z.send(2, b"abc", 0, &mut c).expect("z").bytes(), 3);
    assert_eq!(z.packet_marks_ahead(1), (false, false, 3));
}
