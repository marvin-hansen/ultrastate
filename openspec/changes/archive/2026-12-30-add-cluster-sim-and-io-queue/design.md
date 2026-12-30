## Context

This change follows [relocate-network-simulator](../relocate-network-simulator/proposal.md) and
completes the dynamic verification engine described in [ARCHITECTURE.md](../../../ARCHITECTURE.md)
(`C10`, `C11`, and dynamic inputs to `C12`).

Earlier review findings shaped this design directly:

- **Global vs. local clocks (G1):** a multi-machine cluster needs one global monotonic simulation
  time for causality and delivery ordering, separate from per-machine drifted monotonic readings
  and jumpable wall clocks.
- **Topology clarity (G1):** `Cluster` wires `N` machines over shared `Sockets`; two-ended
  `PacketLink` remains a point-to-point transport link rather than being conflated with `N`-node
  cluster routing.
- **Protocol-agnostic peer scripts (G3):** `ScriptedPeer` must operate strictly on raw byte slices,
  bit flips, and replays without knowing about cluster tags or protocol headers.
- **`IoQueue` arena & crash completeness (B5):** split `submit`/`poll` cannot borrow `&[u8]` or
  allocate; it needs `QueueConfig` + payload arena + `QueueError::{Full, TooLong}`, crash
  semantics for every disk mutation (not just writes), and `Chooser`-controlled escape of in-flight
  network `Send`s during `process_exit`/`power_loss` (catching Rule 4 races).
- **Untimed and canonical digesting (B6):** hashing monotonic clock ticks breaks exhaustive state
  merging (as documented in
  [2026-12-17-one-node-on-a-simulated-disk.md](../../notes/2026-12-17-one-node-on-a-simulated-disk.md)),
  and hashing raw `IoQueue` slot indices breaks history-independent merging.

## Goals / Non-Goals

**Goals:**

- Multi-machine `Cluster` and `Machine` with global causality time, per-machine drifted/jumping
  `Clock`, independent crash/wipe/stale restore, asymmetric TCP-safe `cut_silent`, and Rule 6
  duplicate-process tracking.
- Strictly protocol-agnostic, zero-allocation `ScriptedPeer` stepping passively against `Sockets`
  or `PacketLink`.
- Opt-in, fixed-capacity, zero-allocation `IoQueue` exposing Rule 4 async windows (including
  in-flight network sends escaping on crash) and out-of-order concurrent disk mutations.
- Canonical slot-index-free `IoQueue` digests and explicit untimed-clock digest mode for
  `Machine`/`Cluster`.
- Validated end-to-end against a real node harness (e.g., `election_node` or a dedicated test
  harness with planted bugs for Rules 1–6) and `ultrastate_sweep::LinearizabilityTester`.

**Non-Goals:**

- Re-opening `PacketLink`, `Sockets`, or `Disk` relocation (completed in
  `relocate-network-simulator`).
- Moving Longshore's `Engine`, `BufId` pool, `Area`, `ArmedRecvZc`, SQE chains, or `Wake`.
- Generating `<name>_node` or implementing `--program` and `program.receipt.md` (Phase 2 of
  [transition_rocq.md](../../notes/transition_rocq.md)).
- Modifying Longshore (`move-network-simulator-to-ultrastate` does not use these types).

## Decisions

### D1. Prerequisite & module layout (`AGENTS.md`)

Depends on `relocate-network-simulator` being merged. New modules inside `crates/ultrastate_sim/src/`:

- `src/errors/queue_error.rs` (`Full`, `TooLong`, `BadOpId`, `Disk(DiskError)`, `Net(NetError)`)
- `src/types/clock/` (`mod.rs`, `digest.rs`)
- `src/types/machine/` (`mod.rs`, `digest.rs`)
- `src/types/cluster/` (`mod.rs`, `partitions.rs`, `digest.rs`)
- `src/types/scripted_peer/` (`mod.rs`, `peer_action.rs`)
- `src/types/io_queue/` (`mod.rs`, `queue_config.rs`, `io_op.rs`, `slot.rs`, `crash.rs`,
  `digest.rs`)

Files stay under ~400 lines, public fields private behind getters/constructors, static dispatch
only, zero external dependencies, `rust-version = "1.89"`, mirrored `tests/` and `tests/sealed/`.

### D2. Global physical time vs. local drifted/jumping `Clock`, and `Cluster` topology

- **Global clock:** `Cluster` holds one `global_now_ns: u64` governing event scheduling and
  delivery timestamps across machines.
- **Local `Clock`:** each `Machine` owns a `Clock` with:
  - monotonic reading derived from `global_now_ns` scaled by a fixed drift ratio (ppm offset),
  - wall clock `wall_ns` / `unix_secs` supporting explicit forward and backward jumps without
    affecting `global_now_ns` or any other machine's `Clock`.
- **Topology:** `Cluster` connects `N` machines via shared `Sockets` (IP/Unix streams and UDP
  datagrams). Two-ended `PacketLink` stays point-to-point and is not overloaded for `N`-node
  cluster routing.
- **Partitions:** reuses `Sockets`'s `cut_reset` and TCP-safe `cut_silent` (UDP silently drops
  one-way from A to B; TCP stalls new connects and open-stream `send`/`recv` with `WouldBlock` so
  `heal` never introduces a mid-stream byte hole).

### D3. `Machine` lifecycle and Rule 6 duplicate-process tracking

Each `Machine` owns its `Disk`, `Clock`, and assigned socket range, exposing:

- `process_exit`: drops volatile process state (and optionally pending `IoQueue` state per D5)
  while preserving all written (synced or unsynced) bytes on `Disk`.
- `power_loss(chooser)`: settles unsynced `Disk` state (and pending `IoQueue` operations per D5).
- `wipe_disk`: replaces `Disk` with a fresh empty disk (testing Rule 5 "lost storage must not
  return under its old ID").
- `restore_disk(contents)`: starts `Disk` from an older `Disk::contents()` snapshot (testing Rule 5
  stale-disk restart).

`Cluster` allows binding a second active process slot to an existing logical node ID while the
previous process remains live, so tests can verify whether Rule 6 fencing prevents stale writes or
messages from reaching storage or peers.

### D4. Protocol-agnostic, zero-allocation `ScriptedPeer`

`ScriptedPeer` carries no protocol or cluster-tag knowledge:

- Configured from a `&'static [PeerAction]` or pre-allocated fixed-capacity `PeerAction` buffer
  plus raw payload arena (zero allocation during stepping).
- `PeerAction` variants: `Stall`, `Close`, `RecvThenClose`, `Flood { byte, count }`,
  `SendBytes { offset, len }`, `FlipBit { offset, bit }`, `ReplayLast`.
- Attaches passively: caller invokes `step_sockets(&mut Sockets, sock, ...)` or
  `step_link(&mut PacketLink, end, ...)` each turn. Callers supply forged, replayed, or
  wrong-cluster-tag bytes via `SendBytes` so `ScriptedPeer` stays reusable across any protocol.

### D5. Opt-in split start-and-poll `IoQueue`

- **`QueueConfig`:** pre-allocates `max_slots`, `payload_arena_bytes`, and `max_op_bytes` at
  construction.
- **`submit(op) -> Result<OpId, QueueError>`:** copies any write/send payload into the arena
  (returning `QueueError::Full` or `QueueError::TooLong` on overflow without mutating state) and
  marks the slot pending without executing it.
- **`IoOp`:** covers disk operations (`Open`, `Close`, `Read`, `Write`, `WriteGather`, `Sync`,
  `Datasync`, `Reserve`, `Punch`, `Rename`, `Remove`, `MakeDir`, `Truncate`) and network
  operations (`Send`, `Recv`, `UdpSend`, `UdpRecv`, `CloseSock`).
- **`poll(chooser)`:** chooses among ready slots via `Chooser::below(Kind::Pick, ready)` (with
  optional `Fault::DELAY` / `Fault::REORDER`), executes the chosen slot on `Disk` or `Sockets`,
  frees its arena slice, and returns `(OpId, IoResult)`.
- **Crash-in-flight semantics:**
  - `process_exit(chooser)`: drops all pending disk operations cleanly (already-executed writes
    stay readable on `Disk`), and for each pending network `Send` asks `Chooser` whether it
    escaped onto the wire before the process died.
  - `power_loss(chooser)`: for each pending network `Send`, asks `Chooser` whether it escaped
    onto the wire; for each pending disk mutation (`Write`, `WriteGather`, `Rename`, `Remove`,
    `MakeDir`, `Truncate`, `Punch`, `Reserve`), asks `Chooser` whether it reached `Disk`'s
    unsynced log before power cut (in chosen order, without forcing unrelated syncs); drops
    pending `Sync`/`Datasync` (unless `Chooser` elects to apply a pending sync to the current
    unsynced log before cutting power); finally invokes `Disk::power_loss(chooser)`.
- **Explicit exclusions:** no `BufId` pool, no multishot armed ops, no zero-copy ring, no SQE link
  chains, no `Arc<dyn Wake>`.

### D6. Canonical and untimed-exploration `Digest` policy

- **`IoQueue::digest`:** hashes active pending operations in canonical order (independent of slot
  index and free-list history) and omits monotonic submission counters once no placed fault waits.
- **`Machine` / `Cluster` digest modes:**
  - `digest_timed` (default `Digest` impl when testing timer-sensitive scenarios): includes
    `global_now_ns` and each machine's `Clock` reading/drift/jump state.
  - `digest_untimed` (explicit helper for untimed exhaustive `ultrastate_sweep` explorations):
    omits monotonic `now_ns` and `unix_secs` ticks so states differing only by idle ticks merge,
    preventing the Synod trial's clock-induced state explosion.

### D7. Real-harness validation

To avoid designing greenfield APIs in a vacuum, Task 4 builds an end-to-end test harness (adapting
`election_node`'s flow or a minimal replicated node over `Cluster` + `IoQueue` + `ScriptedPeer`):

- Exhaustive single-node run (`Chooser::scripted`) with planted bugs breaking each of
  `PROOF_TRANSFER.md` Rules 1–6 (including a buggy node that submits `Write` and `Send`
  concurrently and crashes before polling either).
- Seeded multi-machine run (`Chooser::seeded`) checked with
  `ultrastate_sweep::LinearizabilityTester`.

## What is shown, and how

| Statement | How |
|---|---|
| `Cluster`, `Machine`, `Clock`, `ScriptedPeer`, and `IoQueue` never allocate after setup | Checked within exercised paths by `ultrastate_sim_sealed_tests` |
| `IoQueue` exposes concurrent Rule 4 write+send crash races | Planted-bug tests covering `process_exit` and `power_loss` with escaping `Send`s and pending mutations |
| Untimed digests merge idle-tick states and `IoQueue` merges across slot reuse | Unit tests comparing digests across different slot histories and idle clock advances |
| Multi-machine partitions and Rule 6 duplicate processes behave as specified | Unit tests for TCP-stall vs. UDP-drop `cut_silent`, clock drift/backward jumps, and duplicate node IDs |
| Real protocols survive faults within explored/seeded bounds | Planted-bug checks and `LinearizabilityTester` run (not unbounded proof) |

## Critical review

Evaluated candidly against Paul and Elder's *Miniature Guide to Critical Thinking*:

| Element or standard | Candid assessment / weakness surfaced | Resolution or accepted trade-off |
|---|---|---|
| Precision (`IoQueue` ownership) | Earlier draft omitted payload ownership, queue limits, and refusal errors | Fixed in D5: explicit `QueueConfig`, payload arena, `QueueError::{Full, TooLong}` |
| Depth (Rule 4 network race) | Dropping pending `Send`s cleanly on crash hid the exact race where a NIC transmits while disk write is lost | Fixed in D5: `Chooser` decides whether each pending `Send` escapes during `process_exit` and `power_loss` |
| Completeness (`power_loss` ops) | Earlier draft only settled pending writes, ignoring pending `Rename`/`Remove`/`Truncate`/`Punch`/`Reserve`/`Sync` | Fixed in D5: settles every pending disk mutation and pending sync via `Chooser` |
| Logic (`Clock` in `Digest`) | Hashing `now_ns`/`unix_secs` breaks state merging in exhaustive untimed runs | Fixed in D6: explicit `digest_untimed` alongside `digest_timed` |
| Clarity (`Cluster` vs. `PacketLink`) | Earlier draft mixed two-ended `PacketLink` with `N`-node cluster routing | Fixed in D2: `Cluster` uses `Sockets`; `PacketLink` stays point-to-point |
| Intellectual humility (pre-Phase 2 API) | Designing `IoQueue` and `Cluster` before `rust_gen` finalizes `<name>_node`'s I/O trait risks minor signature churn in Phase 2 | Mitigated in D7 by validating against a real node harness now; kept opt-in and minimal |
| Fairness (combinatorial blowup) | Settling every pending disk mutation and `Send` via `Chooser` on `power_loss` multiplies branches when many ops are queued | Accepted trade-off; callers bound in-flight depth via `QueueConfig::max_slots` and report bounds in `program.receipt.md` |

## Risks / Trade-offs

- **Branching factor on `power_loss` with deep `IoQueue`:** settling `k` pending writes + `m`
  pending sends multiplies crash outcomes. → Document bounded `max_slots` in explorations; keep
  `IoQueue` opt-in so plain-call tests pay zero branching cost.
- **Minor trait-adaptation churn in Phase 2:** `<name>_node`'s generated static-dispatch trait may
  require a thin adapter over `IoQueue`/`Cluster`. → Keep `IoQueue` and `Cluster` methods plain and
  free of protocol types.
- **Payload arena fragmentation:** variable-size pending ops copied into a fixed arena need simple
  compaction or fixed-block allocation without heap use. → Choose compact slot-indexed blocks or
  linear compaction on `poll` (verified under `ultrastate_sim_sealed_tests`).
