All implementation work stays inside `crates/ultrastate_sim` (zero external dependencies,
`#![deny(unsafe_code)]`, `publish = false`, `rust-version = "1.89"`, files under ~400 lines,
Apache-2.0 headers, private fields, static dispatch, mirrored `tests/` and `tests/sealed/`).
Multi-machine `Cluster`, `Clock`, `ScriptedPeer`, and `IoQueue` live in the follow-on change
`add-cluster-sim-and-io-queue`. Longshore's relocation (`move-network-simulator-to-ultrastate`)
depends only on this change landing on UltraState `main`.

## 1. `PacketLink`, shared `Fault` constants, `Disk` extensions, MSRV `1.89`, and `NOTICE`

- [ ] 1.1 Set `rust-version = "1.89"` explicitly in `crates/ultrastate_sim/Cargo.toml` (matching
  Longshore's MSRV) and add the 11 shared network/packet `Fault` constants (`CONNECT_REFUSED`,
  `RESET`, `SHORT_SEND`, `PARTIAL_RECV`, `DELAY`, `UDP_DROP`, `REORDER`, `LOSS`, `DUPLICATE`,
  `POWER_LOSS`, `PLACED`) in `src/types/fault/` with unit tests.
- [ ] 1.2 Port `PacketError`, `End`, `PacketSizes`, `PacketFaults`, `PacketCounts`, and
  `PacketLink` (`mod.rs`, `ring.rs`, `flight.rs`, `digest.rs`) from Longshore's
  `crates/longshore_sim/src/packet.rs` and `packet/link.rs`, preserving Carver Automation
  Corporation provenance comments, adding `with_chooser` and canonical free-list-independent
  `Digest`, and adding mirrored unit tests plus `tests/sealed/` zero-allocation checks.
- [ ] 1.3 Extend `Disk` (Gap 9):
  - opt-in `byte_short_write` rate + `PlacedFault::ByteShortWrite` (`len >= 2`; disabled inside
    sectors on `OpenFlags::direct` handles),
  - `short_read` rate + `PlacedFault::ShortRead` (`avail >= 2`; `Fail` on non-reads),
  - `OpenFlags::direct` (default `false`): check `file_off`, `len`, and buffer pointer alignment on
    `read`/`write`, per-piece length and pointer on `write_gather`, and `file_off`/`len` on `punch`,
    returning `DiskError::Invalid` on mismatch,
  - `Disk::datasync`: refuse directory handles with `DiskError::Invalid`; on regular files flush
    file data/size, fail identically to `Disk::sync`, and document the metadata-free model.
  Confirm zero-rate calls draw nothing and add unit + aligned-buffer + sealed tests.
- [ ] 1.4 Update root `NOTICE` and `crates/ultrastate_sim/src/lib.rs` exports and crate docs.

## 2. Plain-call `Sockets`, `PacketMarks`, cuts, faults, and two-phase hooks

- [ ] 2.1 Add `NetError` (including `WouldBlock`, `NoFileSlots`, `ConnectionReset`,
  `ConnectionRefused`, `Io`), `NetConfig`, `NetFaults`, `NetFaultCounters`, `NetAddr`, `Shut`, and
  `PlacedNetFault` (`Fail`, `ConnectRefused`, `Reset`, `ShortSend`, `PartialRecv`, `BitFlip`,
  `UdpDrop`) under `src/{errors,types}`, pre-allocating capacities for sockets, routes, cuts, and
  placed faults.
- [ ] 2.2 Implement `Sockets` (`mod.rs`, `stream.rs`, `datagram.rs`, `routes.rs`, `cuts.rs`,
  `packet_marks.rs`, `hooks.rs`, `digest.rs`): IP and Unix listen/connect/accept (`SO_REUSEPORT`,
  derived peer address), stream send/recv/shutdown/close, UDP bind/connect/send/recv, routes with
  segment sizes and path limits, `cut_reset`, TCP-stall / UDP-drop `cut_silent`, `heal`,
  `PacketMarks` (diagnostic packet-length log gated under `#[cfg(not(ultrastate_explore))]`),
  canonical history-free `Digest`, and the 6 two-phase hooks (`accept_into_range`, `recv_state`,
  `maybe_reset`, `packet_marks_ahead`, `take_rx`, woken-peer reporting on `send`).
- [ ] 2.3 Add mirrored unit tests covering every socket op, fault rate, placed fault (including
  mismatched ops and 1-byte transfers), `cut_reset` vs. TCP/UDP `cut_silent`, packet-boundary
  marks, two-phase hooks, and canonical digest equality/inequality, plus `tests/sealed/` coverage.

## 3. Verification, mutation testing, and Longshore scratch parity check

- [ ] 3.1 Verify `scripts/license-headers.py --check`, `make format`, `make fix`,
  `cargo test -p ultrastate_sim` (`ultrastate_sim_tests` and `ultrastate_sim_sealed_tests`),
  `cargo tree -p ultrastate_sim -e normal` (zero external deps), and Rust `1.89` build compatibility.
- [ ] 3.2 Run `scripts/mutants.sh --crate ultrastate_sim`; kill every surviving mutant with a test
  or record verified equivalent mutants in `.cargo/mutants.toml` (confirmed with `comm`).
- [ ] 3.3 Run Longshore's `longshore_sim` suites (`sim_traces`, `sim_packet`, `sim_sockets`,
  `sim_packets`, `sim_recv_zc`, `sim_send_zc`, `sim_armed_faults`, `sim_disk`, `sim_storage`) in a
  scratch copy path-patched to this working copy's `ultrastate_sim` and confirm identical trace
  hashes and outcomes before pushing `main`.
- [ ] 3.4 Record final LOC counts, update `openspec/notes/transition_rocq.md` Phase 4 status, and
  unblock Longshore's `move-network-simulator-to-ultrastate` once UltraState `main` is updated.
