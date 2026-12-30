// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Wire-frame and durable-state encoding helpers for `rules_tests`.

pub(super) fn encode_state(node_id: u32, ballot: u16, val: u16) -> [u8; 8] {
    let mut b = [0u8; 8];
    b[..4].copy_from_slice(&node_id.to_le_bytes());
    b[4..6].copy_from_slice(&ballot.to_le_bytes());
    b[6..8].copy_from_slice(&val.to_le_bytes());
    b
}

pub(super) fn decode_state(bytes: &[u8]) -> Option<(u32, u16, u16)> {
    if bytes.len() < 8 {
        return None;
    }
    Some((
        u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]),
        u16::from_le_bytes([bytes[4], bytes[5]]),
        u16::from_le_bytes([bytes[6], bytes[7]]),
    ))
}

fn frame_csum(head: [u8; 8]) -> u8 {
    head.iter().fold(0x5au8, |acc, &x| acc ^ x.rotate_left(1))
}

pub(super) fn encode_frame(ballot: u16, val: u16, from: u8, seq: u8) -> [u8; 9] {
    let mut out = [0u8; 9];
    out[0..2].copy_from_slice(b"U1");
    out[2..4].copy_from_slice(&ballot.to_le_bytes());
    out[4..6].copy_from_slice(&val.to_le_bytes());
    out[6] = from;
    out[7] = seq;
    out[8] = frame_csum([
        out[0], out[1], out[2], out[3], out[4], out[5], out[6], out[7],
    ]);
    out
}

pub(super) fn decode_valid_frame(bytes: &[u8], last_seq: u8) -> Option<(u16, u16, u8)> {
    if bytes.len() != 9 || &bytes[0..2] != b"U1" {
        return None;
    }
    let head = [
        bytes[0], bytes[1], bytes[2], bytes[3], bytes[4], bytes[5], bytes[6], bytes[7],
    ];
    if bytes[8] != frame_csum(head) || bytes[7] <= last_seq {
        return None;
    }
    Some((
        u16::from_le_bytes([bytes[2], bytes[3]]),
        u16::from_le_bytes([bytes[4], bytes[5]]),
        bytes[7],
    ))
}

pub(super) const fn step_node(ballot: u16, val: u16, next_b: u16, next_v: u16) -> (u16, u16) {
    if next_b > ballot {
        (next_b, next_v)
    } else {
        (ballot, val)
    }
}
