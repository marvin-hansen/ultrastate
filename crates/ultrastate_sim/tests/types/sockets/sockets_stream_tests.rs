// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! IP and Unix stream socket lifecycle tests for [`Sockets`].

use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use ultrastate_sim::{Chooser, NetAddr, NetConfig, NetError, Shut, Sockets};

const ADDR: SocketAddr = SocketAddr::new(IpAddr::V4(Ipv4Addr::new(192, 0, 2, 10)), 8080);

#[test]
fn ip_stream_connect_accept_send_recv_shutdown_and_close() {
    let mut s = Sockets::new(NetConfig::BASE.with_sockets_max(4).with_rx_buf_bytes(64));
    let mut c = Chooser::seeded(1);
    assert_eq!(s.listen(0, ADDR, false), Ok(()));
    assert_eq!(s.listen(1, ADDR, false), Err(NetError::AddrInUse));
    assert_eq!(s.listen(1, ADDR, true), Err(NetError::AddrInUse));
    assert_eq!(s.connect(2, ADDR, 0, &mut c), Err(NetError::WouldBlock));
    assert!(s.is_connecting(2));
    assert_eq!(s.accept(0, 1), Ok(()));
    assert!(!s.is_connecting(2));
    assert_eq!(
        s.connect(2, ADDR, 0, &mut c)
            .map(|o| (o.segment(), o.path_limit())),
        Ok((0, 0))
    );
    assert!(s.peer_addr(1).is_some());
    assert_eq!(s.peer_addr(2), None);
    assert!(!s.is_udp(1) && !s.is_unix(1));

    let out = s.send(2, b"hello", 0, &mut c).expect("send");
    assert_eq!((out.bytes(), out.woken_peer()), (5, Some(1)));
    let mut buf = [0u8; 16];
    assert_eq!(s.recv(1, &mut buf, 0, &mut c), Ok(5));
    assert_eq!(&buf[..5], b"hello");
    assert_eq!(s.recv(1, &mut buf, 0, &mut c), Err(NetError::WouldBlock));

    assert_eq!(s.shutdown(2, Shut::Write), Ok(()));
    assert_eq!(s.send(2, b"x", 0, &mut c), Err(NetError::BrokenPipe));
    assert_eq!(s.recv(1, &mut buf, 0, &mut c), Ok(0));
    assert_eq!(s.shutdown(1, Shut::Read), Ok(()));
    assert_eq!(s.recv(1, &mut buf, 0, &mut c), Ok(0));
    assert_eq!(s.close(1), Ok(()));
    assert_eq!(s.close(2), Ok(()));
    assert_eq!(s.shutdown(2, Shut::Both), Err(NetError::NotConnected));
}

#[test]
fn reuse_port_unix_streams_and_validation() {
    let mut s = Sockets::new(NetConfig::BASE.with_sockets_max(4));
    let mut c = Chooser::seeded(2);
    assert_eq!(s.listen(0, ADDR, true), Ok(()));
    assert_eq!(s.listen(1, ADDR, true), Ok(()));
    assert_eq!(s.listen(99, ADDR, false), Err(NetError::BadSocket));

    assert_eq!(NetAddr::unix(b""), Err(NetError::Invalid));
    assert_eq!(NetAddr::unix(b"a\0b"), Err(NetError::Invalid));
    assert_eq!(NetAddr::unix(&[b'x'; 108]), Err(NetError::NameTooLong));
    let u = NetAddr::unix(b"/tmp/s").expect("unix");
    assert_eq!(u.as_unix(), Some(&b"/tmp/s"[..]));
    assert_eq!(u.as_ip(), None);
    assert!(u.is_unix());

    assert_eq!(s.listen_unix(0, b"/tmp/usock"), Ok(()));
    assert_eq!(s.listen_unix(1, b"/tmp/usock"), Err(NetError::AddrInUse));
    assert_eq!(
        s.connect_unix(2, b"/tmp/missing\0", 0, &mut c),
        Err(NetError::NotFound)
    );
    assert_eq!(
        s.connect_unix(2, b"/tmp/usock\0", 0, &mut c),
        Err(NetError::WouldBlock)
    );
    assert_eq!(s.accept(0, 1), Ok(()));
    assert_eq!(s.connect_unix(2, b"/tmp/usock\0", 0, &mut c), Ok(()));
    assert!(s.is_unix(1) && s.is_unix(2));
    s.drop_process();
    assert!(!s.is_connecting(2) && !s.is_unix(2));
}

#[test]
fn release_connecting_only_frees_connecting_sockets() {
    let mut s = Sockets::new(NetConfig::BASE.with_sockets_max(4));
    let mut c = Chooser::seeded(3);
    assert_eq!(s.listen(0, ADDR, false), Ok(()));
    assert_eq!(s.connect(2, ADDR, 0, &mut c), Err(NetError::WouldBlock));
    assert!(s.is_connecting(2));
    assert_eq!(s.accept(0, 1), Ok(()));

    // Releasing an open socket or listening socket must leave both intact.
    s.release_connecting(0);
    s.release_connecting(1);
    s.release_connecting(2);
    assert_eq!(s.send(2, b"hi", 0, &mut c).expect("still open").bytes(), 2);

    // Releasing a connecting socket clears it so accept sees WouldBlock.
    assert_eq!(s.connect(3, ADDR, 0, &mut c), Err(NetError::WouldBlock));
    assert!(s.is_connecting(3));
    s.release_connecting(3);
    assert!(!s.is_connecting(3));
    assert_eq!(s.accept(0, 3), Err(NetError::WouldBlock));
}

#[test]
fn stream_connect_filters_port_full_ring_wrap_shutdown_and_close_edges() {
    let other = SocketAddr::new(IpAddr::V4(Ipv4Addr::new(192, 0, 2, 11)), 8081);
    let mut s = Sockets::new(NetConfig::BASE.with_sockets_max(4).with_rx_buf_bytes(8));
    let mut c = Chooser::seeded(9);
    s.set_faults(ultrastate_sim::NetFaults::NONE.with_connect_refused(1_000_000));
    assert_eq!(s.bind_udp(0, ADDR), Ok(()));
    assert_eq!(s.listen(3, other, false), Ok(()));
    assert_eq!(
        s.connect(2, ADDR, 0, &mut c),
        Err(NetError::ConnectionRefused)
    );
    assert_eq!(s.counters().connect_refused(), 0);

    s.set_faults(ultrastate_sim::NetFaults::NONE);
    assert_eq!(s.listen(0, ADDR, false), Ok(()));
    assert_eq!(s.connect(2, ADDR, 0, &mut c), Err(NetError::WouldBlock));
    assert_eq!(s.accept(0, 1), Ok(()));
    assert_eq!(s.peer_addr(1).map(|a| a.port()), Some(49_154));

    // Full buffer rejects non-empty send with WouldBlock; empty send returns (0, None).
    let out = s.send(2, b"12345678", 0, &mut c).expect("fill");
    assert_eq!((out.bytes(), out.woken_peer()), (8, Some(1)));
    assert_eq!(s.send(2, b"x", 0, &mut c), Err(NetError::WouldBlock));
    let empty = s.send(2, b"", 0, &mut c).expect("empty full");
    assert_eq!((empty.bytes(), empty.woken_peer()), (0, None));
    let mut buf = [0u8; 8];
    assert_eq!(s.recv(1, &mut buf[..5], 0, &mut c), Ok(5));
    let wrapped = s.send(2, b"abcde", 0, &mut c).expect("wrap send");
    assert_eq!((wrapped.bytes(), wrapped.woken_peer()), (5, Some(1)));
    assert_eq!(s.recv(1, &mut buf, 0, &mut c), Ok(8));
    assert_eq!(&buf, b"678abcde");
    assert_eq!(
        s.send(1, b"z", 0, &mut c).expect("to 2").woken_peer(),
        Some(2)
    );
    assert_eq!(
        s.send(1, b"", 0, &mut c).expect("empty open").woken_peer(),
        None
    );

    // Shutdown Write twice, Read only, close listening, and close after peer close.
    assert_eq!(s.shutdown(2, Shut::Write), Ok(()));
    assert_eq!(s.shutdown(2, Shut::Write), Ok(()));
    assert_eq!(s.shutdown(1, Shut::Read), Ok(()));
    assert_eq!(
        s.send(1, b"ok", 0, &mut c).expect("wr still open").bytes(),
        2
    );
    assert_eq!(s.close(0), Ok(()));
    assert_eq!(s.close(1), Ok(()));
    assert_eq!(s.send(2, b"x", 0, &mut c), Err(NetError::BrokenPipe));
    assert_eq!(s.shutdown(2, Shut::Write), Ok(()));
    assert_eq!(s.close(2), Ok(()));
    assert_eq!(s.send(2, b"x", 0, &mut c), Err(NetError::BrokenPipe));
}

#[test]
fn free_send_and_last_slot_wrap() {
    let cfg = NetConfig::BASE.with_sockets_max(4).with_rx_buf_bytes(8);
    let mut s = Sockets::new(cfg);
    let mut c = Chooser::seeded(1);
    assert_eq!(s.send(3, b"x", 0, &mut c), Err(NetError::BrokenPipe));
    assert_eq!(s.listen(0, ADDR, false), Ok(()));
    assert_eq!(s.connect(2, ADDR, 0, &mut c), Err(NetError::WouldBlock));
    assert_eq!(s.accept(0, 3), Ok(()));
    assert_eq!(s.send(2, b"12345", 0, &mut c).expect("fill").bytes(), 5);
    let mut buf = [0u8; 8];
    assert_eq!(s.recv(3, &mut buf[..5], 0, &mut c), Ok(5));
    assert_eq!(s.send(2, b"abcdef", 0, &mut c).expect("wrap").bytes(), 6);
    assert_eq!(s.recv(3, &mut buf[..6], 0, &mut c), Ok(6));
    assert_eq!(&buf[..6], b"abcdef");
}

#[test]
fn overwritten_peer_guards_in_send_reset_shutdown_and_close() {
    use ultrastate_sim::{Digest, Digester, NetFaults, RecvState};
    let other = SocketAddr::new(IpAddr::V4(Ipv4Addr::new(192, 0, 2, 12)), 8082);
    let other2 = SocketAddr::new(IpAddr::V4(Ipv4Addr::new(192, 0, 2, 13)), 8083);
    let cfg = NetConfig::BASE.with_sockets_max(4).with_rx_buf_bytes(8);
    let mut c = Chooser::seeded(1);
    let digest_of = |sock: &Sockets| {
        let mut d = Digester::new();
        sock.digest(&mut d);
        d.digest()
    };
    let setup = |rebind: bool| {
        let mut x = Sockets::new(cfg);
        assert_eq!(x.listen(0, ADDR, false), Ok(()));
        assert_eq!(
            x.connect(2, ADDR, 0, &mut Chooser::seeded(1)),
            Err(NetError::WouldBlock)
        );
        assert_eq!(x.accept(0, 1), Ok(()));
        if rebind {
            assert_eq!(
                x.connect(3, ADDR, 0, &mut Chooser::seeded(1)),
                Err(NetError::WouldBlock)
            );
            assert_eq!(x.accept(0, 1), Ok(()));
        } else {
            assert_eq!(x.listen(1, other, false), Ok(()));
        }
        x
    };

    // Overwrite open peer 1 with listen (state != Open): kills send/reset_pair.
    let mut ov = setup(false);
    assert_eq!(ov.send(2, b"x", 0, &mut c), Err(NetError::BrokenPipe));
    assert_eq!(ov.send(1, b"x", 0, &mut c), Err(NetError::BrokenPipe));
    ov.set_faults(NetFaults::NONE.with_reset(1_000_000));
    assert!(ov.maybe_reset(2, &mut c));
    assert_eq!(ov.recv_state(1), RecvState::NotOpen);

    // shutdown/close must not mutate peer when peer.state != Open or peer.peer != s.
    for rebind in [false, true] {
        let (mut a, mut b) = (setup(rebind), setup(rebind));
        assert_eq!(a.shutdown(2, Shut::Write), Ok(()));
        for x in [&mut a, &mut b] {
            assert_eq!(x.close(2), Ok(()));
            assert_eq!(x.connect(2, ADDR, 0, &mut c), Err(NetError::WouldBlock));
            assert_eq!(x.accept(0, 3), Ok(()));
        }
        assert_eq!(digest_of(&a), digest_of(&b));

        let (mut p, mut q) = (setup(rebind), setup(rebind));
        assert_eq!(q.listen(2, other2, false), Ok(()));
        assert_eq!(p.close(2), Ok(()));
        assert_eq!(q.close(2), Ok(()));
        assert_eq!(digest_of(&p), digest_of(&q));
    }
}
