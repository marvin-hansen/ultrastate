## Why

Distributed protocol verification (`C10` in [ARCHITECTURE.md](../../../ARCHITECTURE.md) and Rules
1–6 in [PROOF_TRANSFER.md](../../../docs/PROOF_TRANSFER.md)) and single-machine caller verification
(`C11`) need multi-machine simulation (`Clock`, `Machine`, `Cluster`), protocol-agnostic
adversarial peers (`ScriptedPeer`), and an opt-in split start-and-poll queue (`IoQueue`) that
exposes asynchronous Rule 4 windows between submitting a disk mutation or network send and
completing it.

This change builds strictly on top of
[relocate-network-simulator](../relocate-network-simulator/proposal.md). Separating it keeps
greenfield API design from blocking Longshore's relocation (`move-network-simulator-to-ultrastate`)
and lets these APIs be validated directly against a real node harness (`election_node` or a
dedicated protocol test rig) rather than designed in isolation.

## What Changes

**In UltraState (`crates/ultrastate_sim`, building on `relocate-network-simulator`):**

- **Add `Clock`:** separates the global monotonic simulation clock (`global_now_ns`, governing
  causality and network delivery timestamps) from per-machine drifted local monotonic readings and
  jumpable wall clocks (`unix_secs` / `wall_ns`).
- **Add `Machine` and `Cluster`:**
  - `Machine` owns one `Disk`, one `Clock`, and its socket range, supporting independent
    `process_exit`, `power_loss`, wiped-disk restart, and stale-disk restore via
    `Disk::contents()`.
  - `Cluster` orchestrates `N` machines over shared `Sockets` (distinct from point-to-point
    two-ended `PacketLink`), with asymmetric one-way `cut_silent` (TCP stall / UDP drop, matching
    `relocate-network-simulator`), `cut_reset`, `heal`, and optional duplicate processes bound to
    one node ID for Rule 6 fencing checks.
- **Add protocol-agnostic, zero-allocation `ScriptedPeer`:** driven by static or pre-allocated
  `PeerAction` slices (`Stall`, `Close`, `RecvThenClose`, `Flood`, `SendBytes`, `FlipBit`,
  `ReplayLast`) stepping passively against a `Sockets` slot or `PacketLink` end, with zero
  awareness of application headers or cluster tags (callers supply raw bytes).
- **Add opt-in split start-and-poll `IoQueue`:**
  - Explicit `QueueConfig` (`max_slots`, `payload_arena_bytes`, `max_op_bytes`) and
    `QueueError::{Full, TooLong}`.
  - Full disk and network `IoOp` set covering reads, writes, gathered writes, sync/datasync, open,
    close, truncate, reserve, punch, rename, remove, make_dir, and stream/datagram send/recv.
  - `submit(op) -> Result<OpId, QueueError>` copies payloads into the pre-allocated arena without
    executing the operation; `poll(chooser)` selects and executes the next ready slot using
    `Chooser` (optional `DELAY` and `REORDER`).
  - Complete crash-in-flight semantics: `process_exit` drops pending disk operations while letting
    `Chooser` allow pending network `Send`s to escape onto the wire (exposing Rule 4 races);
    `power_loss` settles every pending disk mutation (writes, renames, unlinks, mkdirs, truncates,
    punches, reserves), pending syncs, and pending network `Send`s via `Chooser` before invoking
    `Disk::power_loss`.
  - Canonical slot-index-free `Digest` (and no submission counter once no placed fault waits).
  - Explicit exclusion of Longshore's `Engine`, `BufId` pool, `Area`, `ArmedRecvZc`, SQE chains,
    and `Arc<dyn Wake>`.
- **Add untimed / relative-clock digest mode:** `Machine` and `Cluster` expose an explicit untimed
  digest mode (omitting monotonic `now_ns` / `unix_secs` ticks when no timer deadline depends on
  them) so exhaustive `ultrastate_sweep` explorations merge equivalent states across idle ticks.

## Capabilities

### New Capabilities
None. All requirements extend the existing `ultrastate_sim` specification.

### Modified Capabilities
- `ultrastate_sim`: extends chooser, canonical digest (including untimed-clock exploration mode),
  and construction-only allocation requirements, and adds multi-machine `Cluster`/`Machine`/
  `Clock`, protocol-agnostic `ScriptedPeer`, and opt-in `IoQueue`.

## Impact

- **Prerequisite:** `relocate-network-simulator` merged on `main`.
- **Estimated code added in `crates/ultrastate_sim`:** ~1,200–1,700 lines of source and
  ~2,000–3,000 lines of tests.
- **Dependencies, MSRV, and publishing:** zero external dependencies, `#![deny(unsafe_code)]`,
  `publish = false`, `rust-version = "1.89"`.
- **Longshore impact:** none. Longshore's `move-network-simulator-to-ultrastate` does not wait for
  or consume these types.
- **Phase 2 boundary:** binding `<name>_node`'s generated static-dispatch I/O trait to `IoQueue`
  and `Cluster`, and recording dynamic bounds in `program.receipt.md`, remains in Phase 2 of
  [transition_rocq.md](../../notes/transition_rocq.md).
