## Context

After [move-the-simulator](../archive/2026-12-18-move-the-simulator/proposal.md), the simulation
layer is split across two repositories:

- **`crates/ultrastate_sim`** (zero normal dependencies, `#![deny(unsafe_code)]`,
  `publish = false`, sealed zero-allocation test target `ultrastate_sim_sealed_tests`) owns
  `Chooser`, `Prng`, `Script`, `Asked`, `Branch`, `Decision`, `Fault`, `Kind`, `Digest`,
  `Digester`, and single-machine `Disk`.
- **`../longshore/crates/longshore_sim`** (3,567 lines across 19 `src/` files + 4,737 lines of
  tests) adapts `ultrastate_sim::Disk` in `simio/disk.rs` (343 lines) and still holds:
  - `packet.rs` + `packet/link.rs` (559 lines): pre-allocated `PacketLink` with zero
    `longshore_common` imports (only `Chooser`, `Fault`, `Kind`).
  - Engine-agnostic networking (~1,100–1,200 lines across `simio.rs`, `ops_net.rs`, `ops.rs`,
    `packets.rs`, `faults.rs`, `digest.rs`): IP/Unix streams, UDP datagrams, `SO_REUSEPORT`,
    routes/segment sizes, socket-range cuts, packet-boundary marks, and network fault injection.
  - Longshore-specific runtime plumbing (~1,800 lines): `SimIo`, `handed_on.rs`, `Virtual`/
    `World` for `longshore_common::io::Engine`, `area.rs` + `area_digest.rs` + `ops_armed.rs`
    (zero-copy receive ring and armed operations), `disk.rs`, `disk_api.rs`, and `scenario.rs`.

The earlier design notes
[2026-12-17-simulated-disk-and-network.md](../../notes/2026-12-17-simulated-disk-and-network.md),
[2026-12-17-one-node-on-a-simulated-disk.md](../../notes/2026-12-17-one-node-on-a-simulated-disk.md),
and [2026-12-28-longshore-needs.md](../../notes/2026-12-28-longshore-needs.md) established the
plain-call seam that worked for `Disk`, the history-free digest lesson from the Synod trial (where
removing engine sequence numbers dropped Level-1 states from 2.93M to 1.03M), and the four disk
gaps (Gap 9). This change completes that seam for the network, multi-machine worlds, and opt-in
split completions inside `crates/ultrastate_sim`.

## Goals / Non-Goals

**Goals:**

- One zero-dependency, `#![deny(unsafe_code)]`, zero-allocation-after-setup crate
  (`crates/ultrastate_sim`) holding disk, network, packet-link, multi-machine, adversarial-peer,
  and opt-in split-completion simulation primitives.
- Exact behavioral and draw-order compatibility for Longshore's relocated `PacketLink` and socket
  operations (`cut_reset` preserved alongside new `cut_silent`, zero-rate faults draw nothing).
- Explicit Rule 4 async-write visibility and concurrent write reordering via an opt-in, small,
  fixed-capacity `IoQueue` layered strictly above plain-call `Disk` and `Sockets`.
- History-free `Digest` across all new types so exhaustive explorations merge equivalent states
  without monotonic sequence-number blowup.
- Module layout conforming strictly to `AGENTS.md` (`src/{errors,traits,types}`, files under
  roughly 400 lines, static dispatch only, private fields behind getters/constructors, no
  `prelude`, mirrored `tests/` and `tests/sealed/`).

**Non-Goals:**

- Moving Longshore's `Io`, `Op`, `Engine`, `World`, `Completion`, `Limits`/`BufId` pools,
  `Area`/`area_digest.rs`, `ops_armed.rs`, `Fault::COPIED`, `Fault::RING_FULL`, or HTTP/S3/DNS/TLS
  harnesses into UltraState.
- Generating `<name>_node` or implementing `--program` and `program.receipt.md` (Phase 2 of
  [transition_rocq.md](../../notes/transition_rocq.md)).
- Writing a formal Rocq specification of `Disk` (separate future change).
- Editing any file inside `../longshore` as part of this change (handled by Longshore's
  complementary change `move-network-simulator-to-ultrastate`).

## Decisions

### D1. Single crate (`crates/ultrastate_sim`), zero dependencies, `AGENTS.md` layout

All simulation primitives stay in `crates/ultrastate_sim`. Splitting out a separate
`ultrastate_sim_net` crate would duplicate sealed-allocator harnesses, split `Fault`/`Chooser`/
`Digester` ergonomics, and add a second git dev-dependency for Longshore and UltraGraphDB.

Planned module map inside `crates/ultrastate_sim/src/`:

- `src/errors/`: `disk_error.rs` (existing), `net_error.rs`, `packet_error.rs`
- `src/traits/`: `digest.rs` (existing), `gather.rs` (existing)
- `src/types/`:
  - Existing: `asked`, `branch`, `chooser`, `contents`, `decision`, `digester`, `disk`,
    `disk_config`, `disk_fault_counters`, `disk_faults`, `fault`, `kind`, `open_flags`,
    `placed_fault`, `prng`, `script`, `status`
  - Packet link: `packet_link/` (`mod.rs`, `ring.rs`, `flight.rs`, `digest.rs`),
    `packet_faults/`, `packet_sizes/`, `packet_counts/`, `end.rs`
  - Sockets: `sockets/` (`mod.rs`, `stream.rs`, `datagram.rs`, `routes.rs`, `cuts.rs`,
    `packet_marks.rs`, `digest.rs`), `net_config/`, `net_faults/`, `net_addr.rs`, `shut.rs`,
    `placed_net_fault.rs`
  - Multi-machine, peers, and async queue: `clock/`, `machine/`, `cluster/`, `scripted_peer/`,
    `io_queue/`

Every file stays under roughly 400 lines, every public type keeps all fields private with
constructors and getters/setters, all dispatch is static (no `dyn`), and there is no `prelude`.

### D2. Cut line with `longshore_sim`

| `longshore_sim/src/` file | Lines | Disposition |
|---|---:|---|
| `packet.rs`, `packet/link.rs` | 559 | Moves into `ultrastate_sim` (re-exported by `longshore_sim`) |
| `choose.rs` (11 shared `LongshoreFaults` constants) | ~55 | Constants move to `ultrastate_sim::Fault`; `COPIED` and `RING_FULL` stay in `longshore_sim` |
| `simio.rs`, `ops_net.rs`, `ops.rs`, `packets.rs`, `faults.rs`, `digest.rs` (socket/datagram/route/cut/mark/fault core) | ~1,100–1,200 | Extracted without `longshore_common` types into `ultrastate_sim::Sockets`; Longshore keeps thin `simio/net.rs` adapter |
| `sim_io.rs`, `handed_on.rs`, `world.rs` | 470 | Stays in `longshore_sim` |
| `area.rs`, `area_digest.rs`, `ops_armed.rs` | 560 | Stays in `longshore_sim` (queries packet boundaries from `Sockets`) |
| `disk.rs`, `disk_api.rs` | 467 | Stays in `longshore_sim` (extended for new `Disk` features) |
| `lib.rs`, `scenario.rs` | 30 | Stays in `longshore_sim` |

`Fault::COPIED` and `Fault::RING_FULL` remain in Longshore because they model Longshore's
zero-copy receive ring. The other 11 constants (`CONNECT_REFUSED`, `RESET`, `SHORT_SEND`,
`PARTIAL_RECV`, `DELAY`, `UDP_DROP`, `REORDER`, `LOSS`, `DUPLICATE`, `POWER_LOSS`, `PLACED`)
become constants on `ultrastate_sim::Fault`.

### D3. Plain-call `Sockets` and `PacketLink` API

Both types mirror `Disk`:

- `PacketLink` exposes `new(seed, faults, sizes)` (plus `with_chooser` for scripted exploration),
  `send`, `turn`, `next_len`, `recv`, `next_due`, `counts`, `trace_hash`, and `Digest`.
- `Sockets` exposes numbered sockets accepting `&[u8]` / `&mut [u8]` slices, `&mut Chooser`, and
  operation number `op: u64`, returning `Result<usize, NetError>` (or `Result<(), NetError>`) with
  `NetError::WouldBlock` for "not ready yet", and zero coupling to `BufId`, `Limits`, or `Op`.
- Fault rates of `0` draw nothing from `Chooser`; nonzero rates preserve the exact draw order of
  `longshore_sim` so existing seeds replay identically.
- `NetConfig` pre-allocates socket buffers, `routes`, `cuts`, and `placed` fault tables at
  construction so runtime `cut_reset`, `cut_silent`, `heal`, and `route` never allocate.
- `PacketMarks` keeps diagnostic packet-length history gated under
  `#[cfg(not(ultrastate_explore))]`, leaving zero bytes in exploration builds.

### D4. `Disk` extensions (Gap 9)

Four capabilities are added without changing existing seeded traces when disabled or at rate `0`:

1. **Byte-granular short write:** enabled by a dedicated opt-in rate or mode flag on `DiskFaults`
   (separate from sector-aligned `short_write`), cutting a write at any byte boundary `1..len` and
   returning the short count.
2. **Mid-file short read:** a dedicated rate on `DiskFaults` (plus placed fault variant) returning
   fewer bytes than available even before EOF. Zero rate draws nothing.
3. **`OpenFlags::direct` alignment enforcement:** adds a `direct` flag (default `false`) on
   `OpenFlags`. When set, `read`, `write`, and `write_gather` verify that `file_off` and transfer
   length are multiples of `sector_size` (and expose an explicit buffer-alignment check helper),
   returning `DiskError::Invalid` on misalignment.
4. **`Disk::datasync`:** models `fdatasync(2)` by making file data and file-size metadata needed to
   retrieve written data durable while leaving unrelated directory entries unsynced. Fails under
   `Fault::SYNC_FAIL` and placed faults exactly as `Disk::sync` does.

### D5. Two-layer split with opt-in `IoQueue`

```text
Opt-in top layer:   IoQueue (submit -> OpId, Chooser-ordered poll, crash-in-flight, Digest)
Plain-call bottom:  Disk | Sockets | PacketLink | Clock | ScriptedPeer
```

Why not plain calls alone? Every `<name>_node` harness would otherwise duplicate in-flight
tracking, concurrent write reordering, and crash-before-completion logic, and blocking plain calls
hide the Rule 4 bug window between "write started" and "write durable". Why not move Longshore's
`Engine`? That would force published `longshore_common` to depend on unpublished `ultrastate_sim`,
drag in `io_uring`-specific machinery (`BufId`, `Area`, `ArmedRecvZc`, SQE chains, `Wake`), and
bloat exhaustive digests.

`IoQueue` (~250–350 lines) provides:

1. A fixed-capacity slot table allocated at construction.
2. `submit(op) -> Result<OpId, QueueError>` enqueueing a disk or socket operation without executing
   it yet.
3. `poll(chooser)` choosing which ready slot executes and completes next via
   `Chooser::below(Kind::Pick, ready)` (and optional `Fault::DELAY` / `Fault::REORDER`), modeling
   out-of-order concurrent writes and syncs.
4. Crash-in-flight semantics: `process_exit()` drops pending uncompleted slots cleanly;
   `power_loss(chooser)` lets `Chooser` decide whether each submitted-but-uncompleted write reached
   the disk's unsynced write log before power cut, then invokes `Disk::power_loss`.
5. History-free `Digest`: hashes only active pending slots (and op numbers only while placed faults
   wait), avoiding monotonic sequence-number blowup.
6. Explicit exclusions: no `BufId` pool, no multishot armed ops, no zero-copy ring, no SQE link
   chains, no `Arc<dyn Wake>`.

### D6. Multi-machine `Cluster`, `Machine`, `Clock`, and asymmetric partitions

- **`Clock`:** owns monotonic `now_ns` and wall `unix_secs`, configurable drift rate (so node
  clocks diverge without external coordination), and explicit forward/backward wall-clock jumps.
- **`Machine`:** owns one `Disk`, one `Clock`, and its assigned address/socket slice. Supports
  independent `process_exit()`, `power_loss(chooser)`, wiped-disk restart, and stale-disk snapshot
  restore (via `Disk::contents()`).
- **`Cluster`:** owns `N` `Machine`s wired through `Sockets` (or `PacketLink`). Provides:
  - `cut_reset(from, to)` matching Longshore's immediate-RST cut for trace parity.
  - `cut_silent(from, to)` for one-way black-hole drops with no RST until timeout or `heal`.
  - Optional duplicate-process binding under one node ID so tests can verify Rule 6 fencing
    (ensuring an old process cannot keep mutating storage or sending messages after replacement).

### D7. `ScriptedPeer`

A protocol-agnostic peer driver that attaches to a `Sockets` slot or `PacketLink` end and runs
adversarial scripts without depending on HTTP, S3, DNS, or any protocol crate:

- stall without replying (tests client timeouts and silent-partition handling),
- close before sending the reply,
- accept/apply then close without replying (tests ambiguous-outcome retry safety),
- stream flood without end (tests backpressure and bounded buffers),
- flip bit `n` in an outgoing frame/datagram (tests Rule 3 checksum rejection),
- send forged, replayed, or wrong-cluster-tag datagrams (tests Rule 3 authentication/group-tag
  checks).

### D8. History-free digests and zero-allocation sealing

Every simulated component implements `Digest` over future-relevant state only:

- `PacketLink`: active slot payloads/metadata, ring contents as relative order, `Chooser` state
  (excluding `trace_hash` and lifetime counts).
- `Sockets`: socket states, peer links, unread receive buffers, relative packet-mark offsets (not
  monotonic byte totals), active routes/cuts, `end_sends` flags, and placed-fault numbers while
  pending (excluding diagnostic packet-length logs and lifetime counters).
- `Clock`, `Machine`, `Cluster`: current clock readings/drift parameters, per-machine disk/socket
  state, active partitions, active duplicate-process bindings.
- `IoQueue`: active pending slots and their payloads/targets (no monotonic submission counter once
  no placed fault waits).

All runtime paths are exercised in `crates/ultrastate_sim/tests/sealed/mod.rs` under the aborting
global allocator.

### D9. Cross-repo staging and regression gate

Before committing/pushing UltraState `main` for Longshore to consume:

1. Build and pass `ultrastate_sim_tests`, `ultrastate_sim_sealed_tests`, `scripts/mutants.sh --crate
   ultrastate_sim`, `make format`, `make fix`, `scripts/license-headers.py --check`, and the
   declared MSRV build.
2. In a scratch copy of `../longshore` path-patched to this working copy's `ultrastate_sim`, run
   `longshore_sim` tests (`sim_traces`, `sim_packet`, `sim_sockets`, `sim_packets`, `sim_disk`,
   `sim_storage`) to verify identical trace hashes and outcomes before opening the Longshore PR for
   `move-network-simulator-to-ultrastate`.

### D10. Attribution and `NOTICE`

Every source file carries the Apache-2.0 header checked by `scripts/license-headers.py --check`.
Files ported or extracted from `longshore_sim` keep a provenance comment noting Carver Automation
Corporation (Apache-2.0), and root [NOTICE](../../../NOTICE) credits Longshore for `PacketLink`
and the socket simulation alongside the existing disk and chooser credits.

## Architecture Alignment

This change implements Steps 4.1–4.3 of [transition_rocq.md](../../notes/transition_rocq.md) and
provides the dynamic engine for Layer 4 of [ARCHITECTURE.md](../../../ARCHITECTURE.md) (`C10`,
`C11`, and the dynamic inputs to `C12`'s `program.receipt.md`):

- **Mode A (Exhaustive single-node, `C10`):** `ultrastate_sweep` + `Chooser::scripted` +
  `Disk::contents()` + `IoQueue` + `ScriptedPeer` exhaustively check `PROOF_TRANSFER.md` Rules
  1–5 against crashes, disk faults, async-write windows, and forged/corrupted packets.
- **Mode B (Seeded multi-machine cluster, `C10`):** `Cluster` + `Machine` + drifting `Clock` +
  `cut_silent` + duplicate-process checks + `ultrastate_sweep::LinearizabilityTester` test wire
  interop, recovery after partitions heal, Rule 6 fencing, and client-visible linearizability.
- **Mode C (Single-machine side-by-side, `C11`):** generated cores and hand-written wrappers
  (e.g., Longshore TCP, HTTP, DNS, S3, WAL) share `Sockets`, `PacketLink`, `ScriptedPeer`, and
  `Disk`.
- **Phase 2 boundary:** attaching `<name>_node`'s generated static-dispatch I/O trait to `IoQueue`
  and `Cluster`, and recording dynamic bounds in `program.receipt.md`, happens in Phase 2 when
  `rust_gen` defines `<name>_node`.

## What is shown, and how

| Statement | How |
|---|---|
| `ultrastate_sim` has zero external dependencies and is unpublished | By construction (`Cargo.toml`), checked by `cargo tree -p ultrastate_sim -e normal` |
| No runtime path allocates after construction | Checked within exercised paths by `ultrastate_sim_sealed_tests` under an aborting global allocator |
| Relocated `PacketLink` and socket logic matches Longshore | Checked within Longshore's test suite and `sim_traces` hashes in a scratch path-patched run before merge |
| Disk extensions, cuts, peers, and `IoQueue` match their specs | Unit tests, near-100% coverage, and mutation testing (`scripts/mutants.sh --crate ultrastate_sim`) |
| Single-node and cluster harnesses catch Rule 1–6 violations | Checked by planted-bug tests covering each rule and seeded cluster linearizability runs |
| Simulated disk and network match real kernels and drives | Trusted assumption (falsifier/safety guard only, not a proof oracle) |

## Critical review

Evaluated against Paul and Elder's *Miniature Guide to Critical Thinking*:

| Element or standard | Finding | Met in |
|---|---|---|
| Purpose | Unify deterministic disk, network, and multi-machine simulation in one zero-dep crate without coupling to `rust_gen` or Longshore | Proposal, Goals, Architecture Alignment |
| Question | How should `ultrastate_sim` absorb Longshore's networking simulator and expose Rule 4 async writes without absorbing Longshore's `Engine`? | D1, D2, D3, D5 |
| Information | Grounded in live inspection of `longshore_sim` (3,567 LOC, 19 files), `ultrastate_sim`, and Synod trial measurements (2.93M → 1.03M states) | Context, D2, D8 |
| Assumptions | Assumes Longshore's existing `O_DIRECT` tests use aligned offsets or opt into `direct`; assumes scratch parity run catches draw-order drift | D4, D9, Risks |
| Concepts | Cleanly separates plain-call primitives (`Disk`, `Sockets`, `PacketLink`), opt-in async queue (`IoQueue`), and protocol runtime (`Engine`/`Area`) | D3, D5, D6 |
| Implications | Unblocks Longshore deduplication and distributed verification now; defers `<name>_node` trait binding cleanly to Phase 2 | Proposal, Architecture Alignment |
| Point of view | Serves UltraState node verification, Longshore (`longshore_sim` + `Files`), and UltraGraphDB (multi-machine WAL/VSR) without circular deps | D1, D2, D4, D9 |
| Accuracy | Exact file list, line counts, fault names (`COPIED`/`RING_FULL` vs. 11 shared), and `AGENTS.md` layout rules verified against both repos | Context, D1, D2 |
| Precision | Zero-rate no-draw rule, `cut_reset` vs. `cut_silent`, `datasync` vs. `sync`, and history-free digest exclusions stated explicitly | D3, D4, D6, D8 |
| Depth | Addresses Rule 4 submit/poll gap, Rule 6 duplicate process, crash-in-flight write settlement, and sequence-number state explosion | D5, D6, D8 |
| Breadth | Covers disk, streams, datagrams, packet links, clocks, asymmetric partitions, adversarial peers, and single-machine wrappers | D2–D7 |
| Logic | Plain-call bottom layer preserves Longshore parity while opt-in `IoQueue` solves Rule 4 without forcing `longshore_common` to depend on UltraState | D5 |
| Fairness | Documents trade-offs: larger `ultrastate_sim` mutation runtime, cross-repo lockfile coordination, and `direct` alignment test friction | Risks / Trade-offs |

## Risks / Trade-offs

- **Trace-hash drift on Longshore seeds:** reordering a single `Chooser` draw or adding a default
  draw breaks `sim_traces`. → Gate every new fault at rate `0` (drawing nothing), keep `cut_reset`
  semantics separate from `cut_silent`, and run the scratch parity check before merging.
- **State-space blowup in `IoQueue` / `Cluster` explorations:** leaking monotonic submission IDs,
  trace hashes, or diagnostic logs into `Digest` prevents merging equivalent states. → Enforce
  history-free digests (D8) with explicit equality tests across different execution histories.
- **`OpenFlags::direct` breaking unaligned existing callers:** Longshore tests that open files with
  `direct` purely as a pass-through flag could fail once alignment is enforced. → Default
  `OpenFlags::direct` to `false` in `ultrastate_sim` and audit Longshore's existing callers during
  the Longshore change (`move-network-simulator-to-ultrastate`).
- **Mutation-testing runtime growth:** `.cargo/mutants.toml` examines all of
  `crates/ultrastate_sim/src/**/*.rs`; adding ~3,100–4,100 LOC increases `scripts/mutants.sh
  --crate ultrastate_sim` duration. → Keep modules small and focused, run per-step during
  implementation, and verify every equivalent-mutant exclusion with the `comm` check.
- **Cross-repo coordination:** `longshore_sim` and `ultrastate_sweep` share one `main` commit in
  Longshore's lock files. → Complete and verify UltraState first, then execute Longshore's
  `move-network-simulator-to-ultrastate` in two isolated steps (lockfile bump first, relocation
  second).
