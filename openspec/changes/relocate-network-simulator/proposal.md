## Why

The archived change [move-the-simulator](../archive/2026-12-18-move-the-simulator/proposal.md)
moved `Chooser`, `Prng`, `Digester`, and `Disk` into `ultrastate_sim`, leaving `PacketLink`
(559 lines, zero Longshore types) and plain stream/datagram socket mechanics (~1,100–1,200 lines)
inside `longshore_sim`.

This change completes the mechanical relocation from Longshore and adds the four disk extensions
from [2026-12-28-longshore-needs.md](../../notes/2026-12-28-longshore-needs.md) (Gap 9). It is
intentionally separated from greenfield multi-machine orchestration, adversarial peers, and the
opt-in split-completion queue in
[add-cluster-sim-and-io-queue](../add-cluster-sim-and-io-queue/proposal.md), so Longshore's
complementary relocation (`move-network-simulator-to-ultrastate`) is unblocked immediately with an
exact trace-hash oracle.

## What Changes

**In UltraState (`crates/ultrastate_sim`):**

- **Move `PacketLink` and shared `Fault` constants:** port `PacketError`, `End`, `PacketSizes`,
  `PacketFaults`, `PacketCounts`, and `PacketLink` (adding `with_chooser` and canonical,
  free-list-independent `Digest`), and define `CONNECT_REFUSED`, `RESET`, `SHORT_SEND`,
  `PARTIAL_RECV`, `DELAY`, `UDP_DROP`, `REORDER`, `LOSS`, `DUPLICATE`, `POWER_LOSS`, and `PLACED`
  on `ultrastate_sim::Fault`. `COPIED` and `RING_FULL` remain in `longshore_sim`.
- **Extend `Disk` (Gap 9):**
  - Opt-in byte-granular short writes (dedicated rate + `PlacedFault::ByteShortWrite`; requires
    `len >= 2`; disabled inside sectors on `OpenFlags::direct` handles).
  - Mid-file short reads (dedicated rate + `PlacedFault::ShortRead`; requires available `>= 2`;
    acts as `PlacedFault::Fail` on non-reads).
  - `OpenFlags::direct` (default `false`): verifies `file_off % sector_size == 0`,
    `len % sector_size == 0`, and buffer pointer alignment (`as_ptr() as usize % sector_size == 0`)
    on `read` and `write`, per-piece length and pointer alignment on `write_gather`, and
    `file_off` and `len` alignment on `punch`, returning `DiskError::Invalid` on misalignment
    (matching Longshore's `contract_files/refusals.rs`).
  - `Disk::datasync`: refuses directory handles with `DiskError::Invalid` (distinguishing it from
    `Disk::sync`); on regular files flushes file data and file-size metadata needed to retrieve
    written data, fails under `Fault::SYNC_FAIL` and placed faults identically to `Disk::sync`, and
    documents the metadata-free over-approximation (`Disk` tracks no timestamps, mode, or xattrs).
- **Extract plain-call `Sockets`:** `NetError` (including `WouldBlock`), `NetConfig`, `NetFaults`,
  `NetFaultCounters`, `NetAddr`, `Shut`, `PlacedNetFault`, and `Sockets` (IP and Unix streams,
  UDP datagrams, `SO_REUSEPORT`, routes with segment sizes and path limits, `PacketMarks` with
  diagnostic packet-length log gated under `#[cfg(not(ultrastate_explore))]`, and canonical
  history-free `Digest`).
- **Distinguish `cut_reset` from `cut_silent`:** `cut_reset` preserves Longshore's immediate
  `NetError::ConnectionReset` on open connections. On UDP, `cut_silent` drops datagrams silently
  and `heal` resumes delivery; on open TCP streams, `cut_silent` stalls `send` and `recv` with
  `NetError::WouldBlock` (and stalls new `connect` calls) so `heal` never introduces an impossible
  mid-stream byte hole.
- **Expose minimal two-phase hooks for external zero-copy engines:** `accept_into_range` (with
  `ENFILE` client-reset on no free slot), `recv_state`, `maybe_reset`, `packet_marks_ahead`,
  `take_rx`, and `send` returning the woken peer socket slot, so `longshore_sim`'s `ops_armed.rs`
  and `area.rs` preserve exact draw order without moving `Area` into `ultrastate_sim`.
- **Align MSRV and attribution:** set `rust-version = "1.89"` explicitly in
  `crates/ultrastate_sim/Cargo.toml` (matching Longshore's workspace MSRV rather than inheriting
  UltraState's `1.90`), update root [NOTICE](../../../NOTICE) with Carver Automation Corporation
  Apache-2.0 credit for `PacketLink` and socket simulation, keep zero external dependencies,
  `#![deny(unsafe_code)]`, and `publish = false`, and cover all new code in
  `ultrastate_sim_sealed_tests` and `scripts/mutants.sh`.

## Capabilities

### New Capabilities
None. All requirements extend the existing `ultrastate_sim` specification.

### Modified Capabilities
- `ultrastate_sim`: extends single-crate (with explicit MSRV `1.89`), chooser, canonical digest,
  and zero-allocation requirements, and adds extended disk faults/`direct`/`datasync`,
  `PacketLink`, plain-call `Sockets` (with TCP-safe `cut_silent`), and two-phase armed/zero-copy
  hooks.

## Impact

- **Estimated code added in `crates/ultrastate_sim`:** ~1,900–2,400 lines of source and
  ~2,700–3,600 lines of tests (split down from the monolithic ~3,100–4,100 source estimate).
- **Dependencies and publishing:** zero normal dependencies (`std` only), `#![deny(unsafe_code)]`,
  `publish = false`, `rust-version = "1.89"`. UltraState never depends on Longshore.
- **Unblocks immediately:** Longshore's `move-network-simulator-to-ultrastate` depends only on
  this change landing on UltraState `main`, not on `add-cluster-sim-and-io-queue`.
- **Existing proofs, examples, and receipts:** unchanged.
- **Parity gate:** before merging to `main`, Longshore's `longshore_sim` suites (`sim_traces`,
  `sim_packet`, `sim_sockets`, `sim_packets`, `sim_recv_zc`, `sim_send_zc`, `sim_armed_faults`,
  `sim_disk`, `sim_storage`) must match in a scratch path-patched copy.
