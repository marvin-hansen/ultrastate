All implementation work stays inside `crates/ultrastate_sim` (zero external dependencies,
`#![deny(unsafe_code)]`, `publish = false`, files under ~400 lines, Apache-2.0 headers, private
fields, static dispatch, mirrored `tests/` and `tests/sealed/`). Longshore's relocation runs in its
own change, `move-network-simulator-to-ultrastate`, in the adjacent `longshore` repository. Binding
`<name>_node`'s generated I/O trait to `IoQueue` and `Cluster` waits for Phase 2 (`rust_gen`).

## 1. Step 4.1 — `PacketLink`, network `Fault` constants, `Disk` extensions, and `NOTICE`

- [ ] 1.1 Add shared network and packet `Fault` constants (`CONNECT_REFUSED`, `RESET`,
  `SHORT_SEND`, `PARTIAL_RECV`, `DELAY`, `UDP_DROP`, `REORDER`, `LOSS`, `DUPLICATE`, `POWER_LOSS`,
  `PLACED`) in `crates/ultrastate_sim/src/types/fault/` with unit tests.
- [ ] 1.2 Port `PacketError`, `End`, `PacketSizes`, `PacketFaults`, `PacketCounts`, and
  `PacketLink` (`mod.rs`, `ring.rs`, `flight.rs`, `digest.rs`) from Longshore's
  `crates/longshore_sim/src/packet.rs` and `packet/link.rs`, preserving Carver Automation
  Corporation provenance comments, adding `with_chooser` and `Digest`, and adding mirrored unit
  tests plus `tests/sealed/` zero-allocation checks.
- [ ] 1.3 Extend `Disk` (Gap 9) with opt-in byte-granular short writes, mid-file short reads (rate
  and placed fault), `OpenFlags::direct` sector-alignment refusal (`DiskError::Invalid`, defaulting
  to `false`), and `Disk::datasync` (`fdatasync` semantics), confirming zero-rate calls draw nothing
  and adding unit + sealed tests.
- [ ] 1.4 Update root `NOTICE` and `crates/ultrastate_sim/src/lib.rs` exports and crate docs.

## 2. Step 4.2 — Plain-call `Sockets`, `PacketMarks`, routes, and cuts

- [ ] 2.1 Add `NetError` (including `WouldBlock`), `NetConfig`, `NetFaults`, `NetAddr`, `Shut`, and
  `PlacedNetFault` under `crates/ultrastate_sim/src/{errors,types}`, pre-allocating capacities for
  sockets, routes, cuts, and placed faults.
- [ ] 2.2 Implement `Sockets` (`mod.rs`, `stream.rs`, `datagram.rs`, `routes.rs`, `cuts.rs`,
  `packet_marks.rs`, `digest.rs`): IP and Unix listen/connect/accept (`SO_REUSEPORT`, derived peer
  address), stream send/recv/shutdown/close (`short_send`, `partial_recv`, `reset`, `bit_flip`), UDP
  bind/connect/send/recv (`udp_drop`, `bit_flip`), routes with segment sizes and path limits,
  `cut_reset` + `cut_silent` + `heal`, `PacketMarks` (diagnostic packet-length log gated under
  `#[cfg(not(ultrastate_explore))]`), and history-free `Digest`.
- [ ] 2.3 Add mirrored unit tests covering every socket operation, fault rate, placed fault,
  cut mode, packet-boundary mark, and digest equality/inequality, plus `tests/sealed/` coverage.

## 3. Step 4.3 — `Clock`, `Machine`, `Cluster`, `ScriptedPeer`, and `IoQueue`

- [ ] 3.1 Implement `Clock` (monotonic `now_ns`, wall `unix_secs`, drift rate, explicit
  forward/backward jumps) and `Machine` (owns `Disk`, `Clock`, and socket range with independent
  `process_exit`, `power_loss`, wiped-disk restart, and stale-disk restore via `Disk::contents()`).
- [ ] 3.2 Implement `Cluster` (multi-machine routing, asymmetric one-way `cut_silent` / `cut_reset`
  and `heal`, per-machine crash/restart, and optional duplicate processes under one node ID for
  Rule 6 fencing tests).
- [ ] 3.3 Implement protocol-agnostic `ScriptedPeer` (stall, close-before-reply,
  accept-then-close, continuous flood, bit-flip at offset, forged/replayed/wrong-cluster-tag
  datagrams).
- [ ] 3.4 Implement opt-in `IoQueue` (fixed-capacity slot table, `submit` -> `OpId`,
  `Chooser`-ordered `poll` with optional `DELAY`/`REORDER`, `process_exit` drop, `power_loss`
  per-write settlement into `Disk`, and history-free `Digest`; no `BufId`, `Area`, armed ops, SQE
  chains, or `Wake`).
- [ ] 3.5 Add end-to-end tests: exhaustive single-node crash + network exploration with planted
  bugs covering `PROOF_TRANSFER.md` Rules 1–6 (using `Chooser::scripted`), a seeded multi-machine
  cluster run checked by `ultrastate_sweep::LinearizabilityTester`, and `tests/sealed/` coverage
  for every new type.

## 4. Verification, mutation testing, and Longshore scratch parity check

- [ ] 4.1 Verify `scripts/license-headers.py --check`, `make format`, `make fix`,
  `cargo test -p ultrastate_sim` (both `ultrastate_sim_tests` and `ultrastate_sim_sealed_tests`),
  `cargo tree -p ultrastate_sim -e normal` (zero external dependencies), and the crate's promised
  MSRV build.
- [ ] 4.2 Run `scripts/mutants.sh --crate ultrastate_sim`; kill every surviving mutant with a test
  or record verified equivalent mutants in `.cargo/mutants.toml` (confirmed with `comm`).
- [ ] 4.3 Run Longshore's `longshore_sim` tests (`sim_traces`, `sim_packet`, `sim_sockets`,
  `sim_packets`, `sim_disk`, `sim_storage`) in a scratch copy path-patched to this working copy's
  `ultrastate_sim` and confirm identical trace hashes and outcomes before pushing `main`.
- [ ] 4.4 Record final LOC counts, update `openspec/notes/transition_rocq.md` Phase 4 status, and
  hand off to Longshore's complementary change `move-network-simulator-to-ultrastate` once
  UltraState `main` is updated.
