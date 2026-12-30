// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Tests for Gap 9 disk extensions: `byte_short_write`, `short_read`,
//! `OpenFlags::direct` alignment enforcement, and `Disk::datasync`.

use crate::utils_tests::disk::{config, read_all, DIR, NEW, RW};
use ultrastate_sim::{Chooser, Disk, DiskError, DiskFaults, PlacedFault, Script};

#[repr(align(4096))]
struct AlignedBuf([u8; 4096]);

#[test]
fn byte_short_write_rate_placed_single_byte_and_direct_guard() {
    let mut d = Disk::new(config());
    let mut c = Chooser::seeded(1);
    d.open(0, b"/f", NEW, 0).expect("open");
    d.set_faults(DiskFaults::NONE.with_byte_short_write(1_000_000));
    assert_eq!(d.faults().byte_short_write(), 1_000_000);
    let n = d.write(0, 0, b"abcdef", 0, &mut c).expect("write");
    assert!((1..6).contains(&n), "cut was {n}");
    assert_eq!(d.counters().byte_short_write(), 1);
    // Single byte is never cut shorter.
    let one = d.write(0, 0, b"z", 0, &mut c).expect("single byte");
    assert_eq!(one, 1);

    // Placed ByteShortWrite cuts strictly inside len >= 2, and leaves 1 byte whole.
    d.set_faults(DiskFaults::NONE);
    d.place(1, PlacedFault::ByteShortWrite);
    let p = d.write(0, 10, b"0123456789", 1, &mut c).expect("placed");
    assert!((1..10).contains(&p), "placed cut was {p}");
    d.place(2, PlacedFault::ByteShortWrite);
    assert_eq!(d.write(0, 20, b"q", 2, &mut c).expect("one"), 1);

    // Direct handle disables intra-sector byte-granular short writes.
    let mut aligned = AlignedBuf([0xaa; 4096]);
    aligned.0[0] = 0x11;
    d.open(1, b"/d", NEW.with_direct(true), 0)
        .expect("open direct");
    d.set_faults(DiskFaults::NONE.with_byte_short_write(1_000_000));
    assert_eq!(d.write(1, 0, &aligned.0[..512], 0, &mut c), Ok(512));
    d.place(3, PlacedFault::ByteShortWrite);
    assert_eq!(d.write(1, 512, &aligned.0[..512], 3, &mut c), Ok(512));
}

#[test]
fn short_read_rate_placed_single_byte_and_non_read_fail() {
    let mut d = Disk::new(config());
    let mut c = Chooser::seeded(2);
    d.open(0, b"/f", NEW, 0).expect("open");
    assert_eq!(d.write(0, 0, b"0123456789abcdef", 0, &mut c), Ok(16));

    d.set_faults(DiskFaults::NONE.with_short_read(1_000_000));
    assert_eq!(d.faults().short_read(), 1_000_000);
    let mut buf = [0u8; 16];
    let n = d.read(0, 0, &mut buf, 0, &mut c).expect("short read");
    assert!((1..16).contains(&n), "cut was {n}");
    assert_eq!(&buf[..n], &b"0123456789abcdef"[..n]);
    assert_eq!(d.counters().short_read(), 1);

    // Single available byte at EOF is read whole.
    let one = d.read(0, 15, &mut buf, 0, &mut c).expect("single byte");
    assert_eq!(one, 1);
    assert_eq!(buf[0], b'f');

    // Placed ShortRead on read cuts strictly inside avail >= 2 and keeps 1 byte whole.
    d.set_faults(DiskFaults::NONE);
    d.place(1, PlacedFault::ShortRead);
    let p = d.read(0, 0, &mut buf, 1, &mut c).expect("placed read");
    assert!((1..16).contains(&p));
    d.place(2, PlacedFault::ShortRead);
    assert_eq!(d.read(0, 15, &mut buf, 2, &mut c), Ok(1));

    // Placed ShortRead on write fails as PlacedFault::Fail; ByteShortWrite on read fails.
    d.place(3, PlacedFault::ShortRead);
    assert_eq!(d.write(0, 0, b"xx", 3, &mut c), Err(DiskError::Io));
    d.place(4, PlacedFault::ByteShortWrite);
    assert_eq!(d.read(0, 0, &mut buf, 4, &mut c), Err(DiskError::Io));
}

#[test]
fn direct_enforces_offset_length_pointer_gather_and_punch_alignment() {
    let mut d = Disk::new(config());
    let mut c = Chooser::seeded(3);
    let mut aligned = AlignedBuf([0x3c; 4096]);
    let flags = NEW.with_direct(true);
    assert!(flags.direct());
    d.open(0, b"/dirfile", flags, 0).expect("open direct");

    // Aligned read/write/write_gather/punch succeed.
    assert_eq!(d.write(0, 0, &aligned.0[..1024], 0, &mut c), Ok(1024));
    let good_pieces: [&[u8]; 2] = [&aligned.0[..512], &aligned.0[512..1024]];
    assert_eq!(d.write_gather(0, 1024, &good_pieces, 0, &mut c), Ok(1024));
    assert_eq!(d.read(0, 0, &mut aligned.0[..512], 0, &mut c), Ok(512));
    assert_eq!(d.punch(0, 512, 512, 0, &mut c), Ok(()));

    // Misaligned offset, length, and buffer pointer are refused with Invalid.
    assert_eq!(
        d.write(0, 1, &aligned.0[..512], 0, &mut c),
        Err(DiskError::Invalid)
    );
    assert_eq!(
        d.write(0, 0, &aligned.0[..511], 0, &mut c),
        Err(DiskError::Invalid)
    );
    assert_eq!(
        d.write(0, 0, &aligned.0[1..513], 0, &mut c),
        Err(DiskError::Invalid)
    );
    assert_eq!(
        d.read(0, 1, &mut aligned.0[..512], 0, &mut c),
        Err(DiskError::Invalid)
    );
    assert_eq!(
        d.read(0, 0, &mut aligned.0[..511], 0, &mut c),
        Err(DiskError::Invalid)
    );
    assert_eq!(
        d.read(0, 0, &mut aligned.0[1..513], 0, &mut c),
        Err(DiskError::Invalid)
    );
    // Gather refuses when a single piece is misaligned in length or pointer.
    let bad_len: [&[u8]; 2] = [&aligned.0[..512], &aligned.0[512..768]];
    assert_eq!(
        d.write_gather(0, 0, &bad_len, 0, &mut c),
        Err(DiskError::Invalid)
    );
    let bad_ptr: [&[u8]; 2] = [&aligned.0[..512], &aligned.0[1..513]];
    assert_eq!(
        d.write_gather(0, 0, &bad_ptr, 0, &mut c),
        Err(DiskError::Invalid)
    );
    // Punch refuses misaligned offset or length.
    assert_eq!(d.punch(0, 1, 512, 0, &mut c), Err(DiskError::Invalid));
    assert_eq!(d.punch(0, 0, 100, 0, &mut c), Err(DiskError::Invalid));
}

#[test]
fn datasync_refuses_directories_and_syncs_files_like_sync() {
    let mut d = Disk::new(config());
    let mut c = Chooser::seeded(4);
    d.make_dir(b"/sub", 0).expect("mkdir");
    d.open(0, b"/sub", DIR, 0).expect("open dir");
    assert_eq!(d.datasync(0, 0, &mut c), Err(DiskError::Invalid));
    assert_eq!(d.sync(0, 0, &mut c), Ok(()));
    d.close(0, 0).expect("close dir");

    // Regular file: datasync makes writes durable (directory still separate).
    d.open(1, b"/sub/f", NEW, 0).expect("open");
    assert_eq!(d.write(1, 0, b"payload", 0, &mut c), Ok(7));
    assert_eq!(d.datasync(1, 0, &mut c), Ok(()));
    d.open(0, b"/sub", DIR, 0).expect("open dir");
    assert_eq!(d.sync(0, 0, &mut c), Ok(()));
    d.open(2, b"/", DIR, 0).expect("open root");
    assert_eq!(d.sync(2, 0, &mut c), Ok(()));
    d.power_loss(&mut c);
    assert_eq!(read_all(&mut d, b"/sub/f"), Ok(b"payload".to_vec()));

    // FailAfter persists then errors; SYNC_FAIL poisons.
    d.open(1, b"/sub/f", RW, 0).expect("reopen");
    assert_eq!(d.write(1, 0, b"durable", 0, &mut c), Ok(7));
    d.place(1, PlacedFault::FailAfter);
    assert_eq!(d.datasync(1, 1, &mut c), Err(DiskError::Io));
    d.power_loss(&mut c);
    assert_eq!(read_all(&mut d, b"/sub/f"), Ok(b"durable".to_vec()));

    d.open(1, b"/sub/f", RW, 0).expect("reopen2");
    assert_eq!(d.write(1, 0, b"lost!!!", 0, &mut c), Ok(7));
    d.place(2, PlacedFault::Fail);
    assert_eq!(d.datasync(1, 2, &mut c), Err(DiskError::Io));
    assert_eq!(d.datasync(1, 0, &mut c), Ok(()));
    d.power_loss(&mut c);
    assert_eq!(read_all(&mut d, b"/sub/f"), Ok(b"durable".to_vec()));

    d.open(1, b"/sub/f", RW, 0).expect("reopen3");
    assert_eq!(d.write(1, 0, b"rated!!", 0, &mut c), Ok(7));
    d.set_faults(DiskFaults::NONE.with_sync_fail(1_000_000));
    assert_eq!(d.datasync(1, 0, &mut c), Err(DiskError::Io));
    assert_eq!(d.counters().sync_fail(), 1);
    d.set_faults(DiskFaults::NONE);
    assert_eq!(d.datasync(1, 0, &mut c), Ok(()));
    d.power_loss(&mut c);
    assert_eq!(read_all(&mut d, b"/sub/f"), Ok(b"durable".to_vec()));
}

#[test]
fn zero_rates_for_new_disk_faults_draw_nothing() {
    let mut d = Disk::new(config());
    let mut c = Chooser::scripted(Script::new(&[], 0));
    d.open(0, b"/f", NEW, 0).expect("open");
    assert_eq!(d.write(0, 0, b"abcdef", 0, &mut c), Ok(6));
    let mut buf = [0u8; 6];
    assert_eq!(d.read(0, 0, &mut buf, 0, &mut c), Ok(6));
    assert_eq!(c.script().map(|s| s.asked().len()), Some(0));
}

#[test]
fn scripted_byte_short_write_and_short_read_pin_cut_formula() {
    let mut d = Disk::new(config());
    d.open(0, b"/f", NEW, 0).expect("open");
    let mut buf = [0u8; 10];

    // ByteShortWrite on len=10 draws from 0..9 (Kind::Size: 0 -> 0, 1 -> 8, 2 -> 4).
    let mut c = Chooser::scripted(Script::new(&[0], 0));
    d.place(1, PlacedFault::ByteShortWrite);
    assert_eq!(d.write(0, 0, &[1u8; 10], 1, &mut c), Ok(1));
    c = Chooser::scripted(Script::new(&[1], 0));
    d.place(2, PlacedFault::ByteShortWrite);
    assert_eq!(d.write(0, 0, &[2u8; 10], 2, &mut c), Ok(9));

    // Placed ShortRead on avail=10 draws from 0..9 and returns 1 + pick.
    assert_eq!(d.write(0, 0, &[3u8; 10], 0, &mut c), Ok(10));
    c = Chooser::scripted(Script::new(&[0], 0));
    d.place(3, PlacedFault::ShortRead);
    assert_eq!(d.read(0, 0, &mut buf, 3, &mut c), Ok(1));
    c = Chooser::scripted(Script::new(&[1], 0));
    d.place(4, PlacedFault::ShortRead);
    assert_eq!(d.read(0, 0, &mut buf, 4, &mut c), Ok(9));

    // Rate-based ShortRead on avail=10 draws chance then 0..9.
    d.set_faults(DiskFaults::NONE.with_short_read(500_000));
    c = Chooser::scripted(Script::new(&[1, 0], 1));
    assert_eq!(d.read(0, 0, &mut buf, 0, &mut c), Ok(1));
    c = Chooser::scripted(Script::new(&[1, 1], 1));
    assert_eq!(d.read(0, 0, &mut buf, 0, &mut c), Ok(9));
}
