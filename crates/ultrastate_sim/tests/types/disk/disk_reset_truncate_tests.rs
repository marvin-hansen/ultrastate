// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Tests for [`Disk::reset`], [`Disk::restore_from_contents`], and
//! [`Disk::truncate`].

use ultrastate_sim::{
    Chooser, Contents, Digest, Digester, Disk, DiskConfig, DiskError, OpenFlags, PlacedFault,
};

const RW: OpenFlags = OpenFlags::NONE.with_read(true).with_write(true);

fn disk_cfg() -> DiskConfig {
    DiskConfig::BASE
        .with_max_files(3)
        .with_max_dirs(2)
        .with_max_bytes_per_file(1024)
        .with_max_name_len(32)
        .with_write_log_entries(8)
        .with_write_log_bytes(2048)
        .with_handles(3)
        .with_placed_faults(4)
}

fn seeded_disk(cfg: DiskConfig) -> (Disk, Contents) {
    let mut disk = Disk::new(cfg);
    let mut chooser = Chooser::seeded(1);
    disk.make_dir(b"/d", 0).unwrap();
    disk.open(0, b"/d/f", RW.with_create(true), 0).unwrap();
    assert_eq!(
        disk.write(0, 0, b"hello world", 0, &mut chooser).unwrap(),
        11
    );
    disk.sync(0, 0, &mut chooser).unwrap();
    disk.open(
        1,
        b"/",
        OpenFlags::NONE.with_read(true).with_directory(true),
        0,
    )
    .unwrap();
    disk.sync(1, 0, &mut chooser).unwrap();
    disk.close(1, 0).unwrap();
    disk.open(
        1,
        b"/d",
        OpenFlags::NONE.with_read(true).with_directory(true),
        0,
    )
    .unwrap();
    disk.sync(1, 0, &mut chooser).unwrap();
    let snap = disk.contents();
    (disk, snap)
}

fn disk_digest(d: &Disk) -> u128 {
    let mut h = Digester::new();
    d.digest(&mut h);
    h.digest()
}

#[test]
fn truncate_errors_placed_faults_and_power_loss() {
    let (mut disk, _snap) = seeded_disk(disk_cfg());
    let mut chooser = Chooser::seeded(2);
    assert_eq!(disk.truncate(1, 0), Err(DiskError::IsDirectory));
    assert_eq!(disk.truncate(9, 0), Err(DiskError::BadHandle));
    disk.open(2, b"/d/f", OpenFlags::NONE.with_read(true), 0)
        .unwrap();
    assert_eq!(disk.truncate(2, 0), Err(DiskError::BadHandle));

    disk.place(10, PlacedFault::Fail);
    assert_eq!(disk.truncate(0, 10), Err(DiskError::Io));
    assert_eq!(disk.counters().placed_fail(), 1);
    let mut buf = [0u8; 11];
    assert_eq!(disk.read(0, 0, &mut buf, 0, &mut chooser).unwrap(), 11);

    disk.place(11, PlacedFault::FailAfter);
    assert_eq!(disk.truncate(0, 11), Err(DiskError::Io));
    assert_eq!(disk.counters().placed_fail_after(), 1);
    assert!(!disk.is_durable());
    assert_eq!(disk.read(0, 0, &mut buf, 0, &mut chooser).unwrap(), 0);

    // Sync then truncate without syncing, then settle via power_loss (drop branch).
    disk.sync(0, 0, &mut chooser).unwrap();
    assert_eq!(disk.write(0, 0, b"xyz", 0, &mut chooser).unwrap(), 3);
    disk.sync(0, 0, &mut chooser).unwrap();
    disk.truncate(0, 0).unwrap();
    assert!(!disk.is_durable());
    let mut drop_chooser = Chooser::scripted(ultrastate_sim::Script::new(&[0], 0));
    disk.power_loss(&mut drop_chooser);
    assert_eq!(disk.contents().file(b"/d/f"), Some(&b"xyz"[..]));
}

#[test]
fn reset_matches_fresh_disk_digest_after_dir_history() {
    let cfg = disk_cfg();
    let fresh = Disk::new(cfg);
    let (mut dirty, _snap) = seeded_disk(cfg);
    assert_ne!(disk_digest(&dirty), disk_digest(&fresh));
    dirty.reset();
    assert!(dirty.contents().is_empty());
    assert!(dirty.is_durable());
    assert_eq!(disk_digest(&dirty), disk_digest(&fresh));
    let mut nameless = Disk::new(DiskConfig::BASE);
    nameless.reset();
    assert!(nameless.contents().is_empty());
}

#[test]
fn restore_errors_preserve_disk_and_exact_boundaries_succeed() {
    let cfg = disk_cfg();
    let (mut disk, snap) = seeded_disk(cfg);

    let mut bad_parent = Contents::new(cfg);
    bad_parent.add_file(b"/missing/x", b"1").unwrap();
    assert_eq!(
        disk.restore_from_contents(&bad_parent),
        Err(DiskError::NotFound)
    );
    let mut file_parent = Contents::new(cfg);
    file_parent.add_file(b"/f", b"1").unwrap();
    file_parent.add_file(b"/f/x", b"2").unwrap();
    assert_eq!(
        disk.restore_from_contents(&file_parent),
        Err(DiskError::NotDirectory)
    );
    let too_big_cfg = DiskConfig::BASE
        .with_max_files(1)
        .with_max_dirs(0)
        .with_max_bytes_per_file(4)
        .with_max_name_len(64);
    let mut big = Contents::new(too_big_cfg);
    big.add_file(b"/abcdefghijklmnopqrstuvwxyz0123456789", b"x")
        .unwrap();
    assert_eq!(
        disk.restore_from_contents(&big),
        Err(DiskError::NameTooLong)
    );
    let mut wide = Contents::new(too_big_cfg.with_max_bytes_per_file(2048));
    wide.add_file(b"/big", &[1u8; 2048]).unwrap();
    assert_eq!(disk.restore_from_contents(&wide), Err(DiskError::NoSpace));
    let mut many = Contents::new(
        DiskConfig::BASE
            .with_max_files(4)
            .with_max_dirs(2)
            .with_max_bytes_per_file(16)
            .with_max_name_len(16),
    );
    for p in [&b"/a"[..], &b"/b"[..], &b"/c"[..], &b"/d"[..]] {
        many.add_file(p, b"1").unwrap();
    }
    assert_eq!(disk.restore_from_contents(&many), Err(DiskError::NoSpace));
    assert_eq!(disk.contents().file(b"/d/f"), Some(&b"hello world"[..]));
    let mut buf = [0u8; 11];
    assert_eq!(
        disk.read(0, 0, &mut buf, 0, &mut Chooser::seeded(9))
            .unwrap(),
        11
    );

    // Exact capacity boundaries succeed (dirs can use free file inodes too).
    let mut exact = Contents::new(cfg);
    let exact_name = [b'/'; 1].into_iter().chain([b'a'; 31]).collect::<Vec<u8>>();
    assert_eq!(exact_name.len(), cfg.max_name_len());
    exact.add_file(&exact_name, &[7u8; 1024]).unwrap();
    for p in [&b"/d1"[..], &b"/d2"[..], &b"/d3"[..], &b"/d4"[..]] {
        exact.add_dir(p).unwrap();
    }
    disk.restore_from_contents(&exact).unwrap();
    assert_eq!(disk.contents().len(), 5);

    disk.restore_from_contents(&snap).unwrap();
    assert_eq!(disk.contents().file(b"/d/f"), Some(&b"hello world"[..]));
    assert!(disk.is_durable());
}
