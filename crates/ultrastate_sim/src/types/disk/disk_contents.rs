// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! What the disk holds, as a value, and a disk started from it.

use super::inode::Inode;
use super::name::Name;
use super::Disk;
use crate::{Contents, DiskConfig, DiskError};

impl Disk {
    /// A disk of the sizes `config` states that holds `contents`, all of it
    /// durable, with no faults. Its inode numbers follow the order of the
    /// paths.
    ///
    /// # Errors
    ///
    /// [`DiskError::NotFound`] or [`DiskError::NotDirectory`] for an entry
    /// whose directory is missing or a file; [`DiskError::NoSpace`] if the
    /// disk has no room for an entry; [`DiskError::NameTooLong`] for a path
    /// longer than the disk's longest.
    ///
    /// # Panics
    ///
    /// As [`Disk::new`].
    pub fn from_contents(config: DiskConfig, contents: &Contents) -> Result<Self, DiskError> {
        let mut disk = Self::new(config);
        disk.restore_from_contents(contents)?;
        Ok(disk)
    }

    /// Wipes every file, directory, handle, unsynced log, fault counter, and
    /// placed fault in place without allocating. Preserves [`config`](Self::config)
    /// and [`faults`](Self::faults).
    pub fn reset(&mut self) {
        self.placed_len = 0;
        self.counters = crate::DiskFaultCounters::default();
        self.forced_writes = 0;
        self.forced_dir_changes = 0;
        self.inodes.fill(Inode::EMPTY);
        self.data_used.fill(false);
        self.durable_data.fill(0);
        self.poisoned_data.fill(0);
        self.poisoned_mask.fill(0);
        self.poisoned_eof.fill(None);
        self.stale_all();
        self.names.fill(Name::EMPTY);
        self.name_bytes.fill(0);
        self.durable_names.fill(Name::EMPTY);
        self.durable_name_bytes.fill(0);
        self.open_slots.fill(None);
        self.log_len = 0;
        self.log_bytes_used = 0;
        self.log_arena_tail = 0;
        self.dir_log_len = 0;
        self.dir_arena_used.fill(false);
        self.dir_name_arena.fill(0);
        self.read_errors
            .fill(super::read_error_sector::ReadErrorSector::EMPTY);
        self.misdirected_writes = super::misplaced::Misplaced::NONE;
        self.misdirected_reads = super::misplaced::Misplaced::NONE;
        self.next_ino = 1;
        if self.max_name_len > 0 {
            self.make_root();
        }
    }

    /// Replaces every file and directory in place from `contents` (all
    /// durable) without allocating. Validates capacities and parent
    /// directories before wiping existing state, so an error leaves the disk
    /// unchanged.
    ///
    /// # Errors
    ///
    /// [`DiskError::NotFound`] or [`DiskError::NotDirectory`] for an entry
    /// whose parent directory is missing or a file; [`DiskError::NoSpace`] if
    /// `contents` exceeds this disk's file, directory, entry, or byte
    /// capacities; [`DiskError::NameTooLong`] if a path exceeds
    /// [`DiskConfig::max_name_len`].
    pub fn restore_from_contents(&mut self, contents: &Contents) -> Result<(), DiskError> {
        self.validate_contents_fit(contents)?;
        self.reset();
        for i in 0..contents.len() {
            self.install(contents.path(i), contents.bytes(i))?;
        }
        Ok(())
    }

    fn validate_contents_fit(&self, contents: &Contents) -> Result<(), DiskError> {
        let max_files = self.config.max_files() as usize;
        let max_inodes = max_files + self.config.max_dirs() as usize;
        if contents.len() > max_inodes {
            return Err(DiskError::NoSpace);
        }
        let mut files = 0usize;
        for i in 0..contents.len() {
            let path = contents.path(i);
            if path.len() > self.max_name_len {
                return Err(DiskError::NameTooLong);
            }
            if let Some(b) = contents.bytes(i) {
                if b.len() > self.max_bytes_per_file {
                    return Err(DiskError::NoSpace);
                }
                files += 1;
            }
            if let Some(slash) = path.iter().rposition(|&b| b == b'/') {
                if slash > 0 {
                    let parent = &path[..slash];
                    let found = (0..contents.len()).find(|&j| contents.path(j) == parent);
                    match found {
                        None => return Err(DiskError::NotFound),
                        Some(j) if contents.bytes(j).is_some() => {
                            return Err(DiskError::NotDirectory);
                        }
                        Some(_) => {}
                    }
                }
            }
        }
        if files > max_files {
            return Err(DiskError::NoSpace);
        }
        Ok(())
    }

    /// What the files and directories hold now, as a read shows it, and
    /// whether all of it is durable. Allocates the value; see
    /// [`contents_into`](Self::contents_into).
    #[must_use]
    pub fn contents(&self) -> Contents {
        let mut out = Contents::new(self.config);
        self.fill(&mut out);
        out
    }

    /// As [`contents`](Self::contents), into `out`, without allocating.
    ///
    /// # Errors
    ///
    /// [`DiskError::NoSpace`] unless `out` was made by [`Contents::new`]
    /// for sizes at least as large as this disk's.
    pub fn contents_into(&self, out: &mut Contents) -> Result<(), DiskError> {
        if !out.fits(self.config) {
            return Err(DiskError::NoSpace);
        }
        self.fill(out);
        Ok(())
    }

    /// Whether everything a read shows is durable: no change waits for a
    /// sync, no failed sync left bytes readable that are not durable, and
    /// every name is durable as it is.
    #[must_use]
    pub fn is_durable(&self) -> bool {
        let used = |names: &[Name]| names.iter().filter(|n| n.used).count();
        self.log_len == 0
            && self.dir_log_len == 0
            && self.poisoned_eof.iter().all(Option::is_none)
            && used(&self.names) == used(&self.durable_names)
            && (0..self.names.len())
                .all(|i| !self.names[i].used || self.has_durable(self.names[i], self.name_slice(i)))
    }

    /// Whether `name`, with the path `path`, is also durable.
    fn has_durable(&self, name: Name, path: &[u8]) -> bool {
        (0..self.durable_names.len()).any(|j| {
            let d = self.durable_names[j];
            let at = j * self.max_name_len;
            d.used
                && d.inode == name.inode
                && self.durable_name_bytes[at..at + d.len as usize] == *path
        })
    }

    /// Fill `out`, which has room for all this disk can hold.
    fn fill(&self, out: &mut Contents) {
        out.clear(self.is_durable());
        for i in 0..self.names.len() {
            let name = self.names[i];
            if !name.used || name.inode == 0 {
                continue;
            }
            let ii = name.inode as usize;
            let path = self.name_slice(i);
            let size = (!self.inodes[ii].is_dir).then(|| self.live_size(ii) as usize);
            if let Ok(into) = out.insert(path, size) {
                self.read_overlay(ii, into, 0);
            }
        }
    }

    /// Make `path` durable, a directory or a file of `bytes`.
    fn install(&mut self, path: &[u8], bytes: Option<&[u8]>) -> Result<(), DiskError> {
        let len = super::disk_paths::normalize_into(path, &mut self.scratch_a)?;
        if self.find_name(&self.scratch_a[..len]).is_some() {
            return Err(DiskError::Exists);
        }
        let _: u32 = self.check_parent(&self.scratch_a[..len])?;
        let ni = self
            .names
            .iter()
            .position(|n| !n.used)
            .ok_or(DiskError::NoSpace)?;
        let ii = match bytes {
            Some(b) if b.len() > self.max_bytes_per_file => return Err(DiskError::NoSpace),
            Some(_) => self.alloc_file_inode()?,
            None => self.alloc_dir_inode()?,
        };
        let inode: &mut Inode = &mut self.inodes[ii];
        inode.durable_links = 1;
        if let Some(b) = bytes {
            inode.durable_size = b.len() as u64;
            let di = inode.data_idx as usize;
            let at = di * self.max_bytes_per_file;
            self.durable_data[at..at + b.len()].copy_from_slice(b);
            self.stale(di);
        }
        let name = Name {
            used: true,
            len: len as u16,
            inode: ii as u32,
        };
        let at = ni * self.max_name_len;
        self.name_bytes[at..at + len].copy_from_slice(&self.scratch_a[..len]);
        self.durable_name_bytes[at..at + len].copy_from_slice(&self.scratch_a[..len]);
        self.names[ni] = name;
        self.durable_names[ni] = name;
        Ok(())
    }
}
