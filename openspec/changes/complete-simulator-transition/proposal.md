## Why

The archived change [move-the-simulator](../archive/2026-12-18-move-the-simulator/proposal.md)
moved `Chooser`, `Prng`, `Digester`, and `Disk` into `ultrastate_sim`, leaving `PacketLink`
(559 lines, zero Longshore types) and plain stream/datagram socket mechanics (~1,100–1,200 lines)
inside `longshore_sim`.

Distributed protocol verification (`C10` in [ARCHITECTURE.md](../../../ARCHITECTURE.md) and Rules
1–6 in [PROOF_TRANSFER.md](../../../docs/PROOF_TRANSFER.md)) and single-machine networking wrappers
(`C11`) need one deterministic disk, network, and multi-machine simulator inside `ultrastate_sim`,
together with the four remaining disk extensions identified in
[2026-12-28-longshore-needs.md](../../notes/2026-12-28-longshore-needs.md) (Gap 9).

## What Changes

**In UltraState (`crates/ultrastate_sim`):**

- **Move `PacketLink` and shared network/packet `Fault` constants:** port `End`, `PacketSizes`,
  `PacketFaults`, `PacketCounts`, `PacketError`, and `PacketLink` (with `Digest` and sealed
  zero-allocation tests), and define `CONNECT_REFUSED`, `RESET`, `SHORT_SEND`, `PARTIAL_RECV`,
  `DELAY`, `UDP_DROP`, `REORDER`, `LOSS`, `DUPLICATE`, `POWER_LOSS`, and `PLACED` as constants on
  `ultrastate_sim::Fault`.
- **Extend `Disk` (Gap 9):** add byte-granular short writes (opt-in so existing sector-cut traces
  remain unchanged), mid-file short reads (rate and placed fault), `OpenFlags::direct` alignment
  enforcement returning `DiskError::Invalid` on misalignment, and `Disk::datasync` (`fdatasync`
  semantics flushing file data without syncing unrelated directory entries).
- **Extract plain-call `Sockets`:** numbered IP and Unix stream sockets, UDP datagrams,
  `SO_REUSEPORT`, routes with segment sizes and path limits, stream packet-boundary marks
  (`PacketMarks`, diagnostic packet-length log gated by `#[cfg(not(ultrastate_explore))]`),
  network faults by rate and placement, `cut_reset` (matching Longshore's RST behavior) and
  `cut_silent` (one-way black-hole drop) with `heal`, `NetError::WouldBlock`, pre-allocated
  capacities in `NetConfig`, and a history-free `Digest`.
- **Add multi-machine simulation primitives:**
  - `Clock` with monotonic `now_ns`, wall `unix_secs`, drift rate, and explicit forward/backward
    jumps.
  - `Machine` and `Cluster` combining independent per-machine `Disk` and `Clock`, independent
    power loss, process exit, wiped or stale disk restart, asymmetric one-way silent partitions,
    and optional duplicate processes under one node ID (for Rule 6 fencing checks).
  - `ScriptedPeer` for protocol-agnostic adversarial peer behavior (stall, close-before-reply,
    accept-then-close, continuous flood, bit-flip at offset, forged/replayed/cross-group
    datagrams).
- **Add an opt-in split start-and-poll `IoQueue`:** a small (~250–350 lines), fixed-capacity,
  zero-allocation queue layered strictly above plain-call `Disk` and `Sockets`. `submit` enqueues
  an operation without completing it; `poll` uses `Chooser` to select and complete the next ready
  operation (exposing Rule 4 async-write windows and concurrent write reordering). `process_exit`
  drops pending operations; `power_loss` lets `Chooser` decide per in-flight write whether it
  reached the disk's unsynced log before power cut. Longshore's `Engine`, `Op`, `Completion`,
  `Area`, and `ArmedRecvZc` are explicitly excluded.
- **Update attribution and verification coverage:** update [NOTICE](../../../NOTICE) with Carver
  Automation Corporation Apache-2.0 credit for the relocated networking simulator, keep
  `ultrastate_sim` at zero normal dependencies, `#![deny(unsafe_code)]`, and `publish = false`,
  extend `ultrastate_sim_sealed_tests` to cover every new type, and run mutation testing through
  `scripts/mutants.sh` / `.cargo/mutants.toml`.

**Coordinated outside this change:**

- Longshore's complementary change `move-network-simulator-to-ultrastate` in the adjacent
  `longshore` repository updates `ultrastate_sim`/`ultrastate_sweep` together in `Cargo.lock` and
  `fuzz/Cargo.lock`, removes the relocated `PacketLink` and socket/datagram/packet-mark code from
  `longshore_sim`, and introduces a thin `simio/net.rs` adapter.
- Binding `<name>_node`'s generated static-dispatch I/O trait to `IoQueue` and `Cluster` and
  sealing runs in `program.receipt.md` (`--program` gate) remain in Phase 2 of
  [transition_rocq.md](../../notes/transition_rocq.md), once `rust_gen` fixes `<name>_node`.

## Capabilities

### New Capabilities
None. All requirements extend the existing `ultrastate_sim` specification.

### Modified Capabilities
- `ultrastate_sim`: broadens the single-crate, chooser, history-free digest, and zero-allocation
  guarantees to the full simulator, and adds requirements for extended disk faults / direct
  alignment / `datasync`, `PacketLink`, plain-call `Sockets`, multi-machine `Cluster`/`Machine`/
  `Clock`, `ScriptedPeer`, and opt-in `IoQueue`.

## Impact

- **Estimated code added in `crates/ultrastate_sim`:**
  - Step 4.1 (`PacketLink`, `Fault` constants, `Disk` extensions, `NOTICE`): ~700–900 lines of
    source, ~900–1,200 lines of tests.
  - Step 4.2 (`Sockets`, `PacketMarks`, routes, cuts): ~1,200–1,500 lines of source,
    ~1,800–2,400 lines of tests.
  - Step 4.3 (`Clock`, `Machine`, `Cluster`, `ScriptedPeer`, `IoQueue`): ~1,200–1,700 lines of
    source, ~2,000–3,000 lines of tests.
- **Dependencies and publishing:** `crates/ultrastate_sim` stays `std`-only, `#![deny(unsafe_code)]`,
  and `publish = false`. UltraState never depends on Longshore.
- **Existing specs, proofs, examples, and receipts:** unchanged. No proof gate, receipt format,
  or generated example crate is modified.
- **Cross-repo gate:** before merging to `main`, Longshore's `longshore_sim` tests (`sim_traces`,
  `sim_packet`, `sim_sockets`, `sim_packets`, `sim_disk`, `sim_storage`) are checked against a
  scratch path-patched copy to confirm identical trace hashes and outcomes.
