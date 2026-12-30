## Context

After [move-the-simulator](../archive/2026-12-18-move-the-simulator/proposal.md),
`crates/ultrastate_sim` owns `Chooser`, `Prng`, `Script`, `Digester`, and single-machine `Disk`,
while `../longshore/crates/longshore_sim` (3,567 lines across 19 `src/` files + 4,737 lines of
tests) adapts `Disk` in `simio/disk.rs` (343 lines) and still holds:

- `packet.rs` + `packet/link.rs` (559 lines): pre-allocated `PacketLink` with zero
  `longshore_common` imports (only `Chooser`, `Fault`, and `Kind`).
- Engine-agnostic networking (~1,100–1,200 lines across `simio.rs`, `ops_net.rs`, `ops.rs`,
  `packets.rs`, `faults.rs`, `digest.rs`).
- Longshore-specific runtime plumbing (~1,800 lines): `SimIo`, `handed_on.rs`, `Virtual`/`World`,
  `area.rs` + `area_digest.rs` + `ops_armed.rs`, `disk.rs`, `disk_api.rs`, and `scenario.rs`.

A critical review of the earlier monolithic draft exposed four relocation-specific defects that
this design fixes directly: TCP `cut_silent` semantics (**B1**), missing two-phase hooks for
`ops_armed.rs` and `area.rs` (**B2**), vacuous `Disk::datasync` semantics (**B3**), incomplete
`OpenFlags::direct` alignment checks (**B4**), canonical `PacketLink` digesting (**B6**), missing
`PlacedNetFault` / `NetFaultCounters` / `PlacedFault` details (**G2**), and MSRV mismatch (`1.90`
inherited vs. Longshore's `1.89`, **G4**). Multi-machine orchestration, `ScriptedPeer`, and
`IoQueue` move to [add-cluster-sim-and-io-queue](../add-cluster-sim-and-io-queue/proposal.md) so
Longshore's deduplication is not blocked on greenfield API design.

## Goals / Non-Goals

**Goals:**

- Relocate `PacketLink`, 11 shared `Fault` constants, and plain-call `Sockets` (with `PacketMarks`
  and exact armed/zero-copy hooks) into `crates/ultrastate_sim` with zero external dependencies and
  `rust-version = "1.89"`.
- Add the four Gap 9 `Disk` extensions with exact `O_DIRECT` alignment checks and a non-vacuous
  `Disk::datasync` contract, keeping zero-rate calls free of extra `Chooser` draws.
- Preserve exact `sim_traces`, `sim_packet`, `sim_recv_zc`, `sim_send_zc`, and `sim_armed_faults`
  parity with `longshore_sim`.
- Follow `AGENTS.md` layout strictly (`src/{errors,traits,types}`, files under ~400 lines, static
  dispatch, private fields, no `prelude`, mirrored `tests/` and `tests/sealed/`).

**Non-Goals:**

- `Clock`, `Machine`, `Cluster`, `ScriptedPeer`, and opt-in `IoQueue` (moved to
  [add-cluster-sim-and-io-queue](../add-cluster-sim-and-io-queue/proposal.md)).
- Moving Longshore's `Io`, `Op`, `Engine`, `World`, `Completion`, `Limits`/`BufId` pools,
  `Area`/`area_digest.rs`, `ops_armed.rs`, `Fault::COPIED`, `Fault::RING_FULL`, or protocol suites.
- Editing any file inside `../longshore` as part of this change (handled by Longshore's
  `move-network-simulator-to-ultrastate`).

## Decisions

### D1. Single crate, zero dependencies, `rust-version = "1.89"`, `AGENTS.md` layout

Everything stays in `crates/ultrastate_sim`, setting `rust-version = "1.89"` explicitly in
`crates/ultrastate_sim/Cargo.toml` to match Longshore's workspace MSRV (`../longshore/Cargo.toml`)
instead of inheriting UltraState's `1.90`.

Module map inside `crates/ultrastate_sim/src/`:

- `src/errors/`: `disk_error.rs` (existing), `net_error.rs`, `packet_error.rs`
- `src/traits/`: `digest.rs` (existing), `gather.rs` (existing)
- `src/types/`:
  - Existing: `asked`, `branch`, `chooser`, `contents`, `decision`, `digester`, `disk`,
    `disk_config`, `disk_fault_counters`, `disk_faults`, `fault`, `kind`, `open_flags`,
    `placed_fault`, `prng`, `script`, `status`
  - Packet link: `packet_link/` (`mod.rs`, `ring.rs`, `flight.rs`, `digest.rs`),
    `packet_faults/`, `packet_sizes/`, `packet_counts/`, `end.rs`
  - Sockets: `sockets/` (`mod.rs`, `stream.rs`, `datagram.rs`, `routes.rs`, `cuts.rs`,
    `packet_marks.rs`, `hooks.rs`, `digest.rs`), `net_config/`, `net_faults/`,
    `net_fault_counters/`, `net_addr.rs`, `shut.rs`, `placed_net_fault.rs`

### D2. Cut line with `longshore_sim`

| `longshore_sim/src/` file | Lines | Disposition |
|---|---:|---|
| `packet.rs`, `packet/link.rs` | 559 | Moves into `ultrastate_sim` (re-exported by `longshore_sim`) |
| `choose.rs` (11 shared `LongshoreFaults` constants) | ~55 | Constants move to `ultrastate_sim::Fault`; `COPIED` and `RING_FULL` stay in `longshore_sim` |
| `simio.rs`, `ops_net.rs`, `ops.rs`, `packets.rs`, `faults.rs`, `digest.rs` (socket/datagram/route/cut/mark/fault core) | ~1,100–1,200 | Extracted without `longshore_common` types into `ultrastate_sim::Sockets`; Longshore keeps thin `simio/net.rs` adapter |
| `sim_io.rs`, `handed_on.rs`, `world.rs` | 470 | Stays in `longshore_sim` |
| `area.rs`, `area_digest.rs`, `ops_armed.rs` | 560 | Stays in `longshore_sim` (uses the two-phase hooks of D3) |
| `disk.rs`, `disk_api.rs` | 467 | Stays in `longshore_sim` (wired to D6 extensions) |
| `lib.rs`, `scenario.rs` | 30 | Stays in `longshore_sim` |

`Fault::COPIED` and `Fault::RING_FULL` stay in Longshore because they model Longshore's zero-copy
receive ring.

### D3. Plain-call `Sockets` plus minimal two-phase hooks for `ops_armed.rs` and `area.rs`

Plain calls (`listen`, `connect`, `accept`, `send`, `recv`, `shutdown`, `close`, UDP equivalents,
`route`, `cut_reset`, `cut_silent`, `heal`) take `&[u8]`/`&mut [u8]`, `&mut Chooser`, and caller
`op: u64`, returning `Result<_, NetError>` (`NetError::WouldBlock` for "not ready yet").

Inspecting `../longshore/crates/longshore_sim/src/simio/ops_armed.rs` and `area.rs` shows four
interactions that plain calls alone cannot preserve without changing `Chooser` draw order or
leaking `Area` into UltraState:

1. `attempt_accept_armed` scans an explicit slot range for a free socket and, when none is free
   (`ENFILE`), marks the connecting client `Open` with `peer_closed = true` and `reset = true`.
2. `attempt_recv_armed` draws `Fault::RESET` **before** checking ring-buffer availability
   (`-ENOBUFS`), then draws `PARTIAL_RECV` only after acquiring a ring buffer.
3. `attempt_recv_zc` interleaves socket state check → `area.silent` → `Fault::RESET` →
   `Fault::RING_FULL` → `wait` → `packets.ahead` → `begun` → `Fault::COPIED` → `area.place` (which
   can stall) → `PARTIAL_RECV` → draining `n` bytes from `rx`.
4. `sim_send` calls `area.wake(peer)` whenever bytes are queued onto `peer`.

`sockets/hooks.rs` exposes six narrow low-level primitives for external zero-copy engines:

- `accept_into_range(listener, range) -> Result<Option<u32>, NetError>` (performing the `ENFILE`
  client-reset transition when `range` has no free slot),
- `recv_state(sock) -> RecvState` (`Reset`, `NotOpen`, `ReadShut`, `Eof`, `Empty`, `Data(usize)`),
- `maybe_reset(sock, chooser) -> bool` (evaluates `Fault::RESET` and resets the pair),
- `packet_marks_ahead(sock) -> (bool, bool, usize)` (exposing `PacketMarks::ahead`),
- `take_rx(sock, dst) -> usize` (draining already-validated bytes from the ring),
- `send(...) -> Result<(usize, Option<u32>), NetError>` (or `last_woken_peer`) so the adapter can
  wake `peer`'s receive area immediately.

Diagnostic packet-length history inside `PacketMarks` is gated under
`#[cfg(not(ultrastate_explore))]`.

### D4. `cut_reset` vs. TCP-safe `cut_silent` semantics

- `cut_reset(sockets, addr)` matches `longshore_sim::SimIo::cut`: open connections to `addr` have
  both endpoints marked reset (`NetError::ConnectionReset`), and new connects stall as lost SYNs
  until `heal`.
- `cut_silent(from, to)` models an asymmetric black-hole partition without creating an impossible
  mid-stream TCP byte hole across `heal`:
  - **UDP datagrams:** packets from `from` to `to` are silently dropped until `heal` resumes
    delivery.
  - **New TCP connects:** stall with `NetError::WouldBlock` (lost SYN) until `heal`.
  - **Open TCP streams:** `send` from `from` to `to` and `recv` on `to` from `from` stall with
    `NetError::WouldBlock` while the cut is active, preserving in-order byte delivery if `heal`
    restores the link before the caller times out and closes/resets the socket.

### D5. `PlacedNetFault` and `NetFaultCounters`

`PlacedNetFault` mirrors `PlacedFault` for caller-numbered socket operations (`op: u64`, counted
from 1; `0` matches none):

- Variants: `Fail`, `ConnectRefused`, `Reset`, `ShortSend`, `PartialRecv`, `BitFlip`, `UdpDrop`.
- Mismatched-operation rule: any variant other than the operation's natural fault acts as `Fail`
  (returning `NetError::Reset` or `NetError::ConnectionRefused` as appropriate for connects, or
  `NetError::Io` otherwise — specifically `UdpDrop` on a stream send acts as `Fail`, and
  `ConnectRefused` on a non-connect acts as `Fail`).
- `ShortSend` and `PartialRecv` require at least 2 available/requested bytes to cut strictly
  shorter; on a 1-byte transfer they deliver 1 byte without failing.
- `NetFaultCounters` counts each fault kind injected by rate or placement (compiled out of
  `Digest` and never read by simulation logic).

### D6. Exact `Disk` extensions (Gap 9)

All new rates default to `0` and draw nothing from `Chooser` when zero:

1. **Byte-granular short write (`byte_short_write` + `PlacedFault::ByteShortWrite`):** separate
   from sector-aligned `short_write` so existing sector-cut traces stay unchanged. Cuts a write to
   a positive byte count in `1..len` when `len >= 2` (for `len < 2`, writes whole without failing).
   On `OpenFlags::direct` handles, byte-granular cuts inside a sector are disabled because real
   `O_DIRECT` rejects/transfers whole sectors.
2. **Mid-file short read (`short_read` + `PlacedFault::ShortRead`):** returns a positive count in
   `1..n` when available bytes `n >= 2`, even before EOF (for `n < 2`, reads whole). On non-read
   operations, `PlacedFault::ShortRead` acts as `PlacedFault::Fail`.
3. **`OpenFlags::direct` (default `false`):** matches Longshore's `contract_files/refusals.rs`:
   - `read` and `write`: require `file_off % sector_size == 0`, `len % sector_size == 0`, and
     `slice.as_ptr() as usize % sector_size == 0`.
   - `write_gather`: requires `file_off % sector_size == 0` and **every individual piece** to have
     both `piece.len() % sector_size == 0` and `piece.as_ptr() as usize % sector_size == 0`.
   - `punch`: requires `file_off % sector_size == 0` and `len % sector_size == 0`.
   - Any violation returns `DiskError::Invalid` without mutating file state or consuming a sector
     fault. Tests passing stack buffers to direct handles must align them (e.g.
     `#[repr(align(4096))]`) or pass aligned pool slices.
4. **`Disk::datasync`:** models `fdatasync(2)`. Refuses directory handles with `DiskError::Invalid`
   (the concrete behavioral distinction from `Disk::sync`). On regular files, flushes file data and
   file-size metadata needed to retrieve written bytes, fails under `Fault::SYNC_FAIL` and placed
   faults identically to `Disk::sync`, and documents transparently that `Disk` tracks no
   non-retrieval metadata (timestamps, permissions, xattrs), so on files `datasync` and `sync`
   produce the same durable state.

### D7. Canonical, history-free `Digest`

- **`PacketLink`:** digests active packet payloads, destinations, relative delivery order (from
  transmit queues, flight heap ordered by `(due, order)` relative to `now`, and receive queues),
  and `Chooser` state. Excludes `trace_hash`, lifetime `PacketCounts`, `free` stack order, and raw
  slot indices so two links holding the same logical packets via different send/recv histories
  produce equal digests.
- **`Sockets`:** digests socket states, peer links, unread receive bytes, relative packet-mark
  offsets (not monotonic byte totals), canonicalized routes and cuts (sorted/order-independent),
  `end_sends` flags, and pending placed faults. Excludes diagnostic packet-length logs and
  lifetime `NetFaultCounters`.
- **`Disk`:** unchanged core behavior; note explicitly that `Disk::digest` still includes
  `next_ino` and `log_arena_tail` (cross-history disk equivalence uses `Disk::contents()`).

### D8. Cross-repo staging and parity gate

1. Pass `ultrastate_sim_tests`, `ultrastate_sim_sealed_tests`, `scripts/mutants.sh --crate
   ultrastate_sim`, `make format`, `make fix`, `scripts/license-headers.py --check`, and build
   with Rust `1.89` (if installed in CI/local toolchain).
2. In a scratch copy of `../longshore` path-patched to this working copy's `ultrastate_sim`,
   verify `sim_traces`, `sim_packet`, `sim_sockets`, `sim_packets`, `sim_recv_zc`, `sim_send_zc`,
   `sim_armed_faults`, `sim_disk`, and `sim_storage` match existing trace hashes and behavior
   before merging to `main`.

### D9. Attribution and `NOTICE`

Apache-2.0 headers on every source file (`scripts/license-headers.py --check`), Carver Automation
Corporation provenance comments on files ported from `longshore_sim`, and root
[NOTICE](../../../NOTICE) updated to credit `PacketLink` and socket simulation alongside `Disk`
and `Chooser`.

## What is shown, and how

| Statement | How |
|---|---|
| `ultrastate_sim` has zero external dependencies, `publish = false`, MSRV `1.89` | By construction (`Cargo.toml`), checked by `cargo tree -p ultrastate_sim -e normal` and Rust `1.89` build |
| No runtime path allocates after construction | Checked within exercised paths by `ultrastate_sim_sealed_tests` under an aborting global allocator |
| Relocated `PacketLink` and `Sockets` match `longshore_sim` | Checked against Longshore's existing test suites and `sim_traces` hashes in a scratch path-patched run |
| `Disk` extensions, `cut_silent`, `PlacedNetFault`, and hooks match specs | Unit tests, near-100% coverage, and mutation testing (`scripts/mutants.sh --crate ultrastate_sim`) |
| Simulated disk and network match real kernels and drives | Trusted assumption (falsifier/safety guard only, not a proof oracle) |

## Critical review

Evaluated candidly against Paul and Elder's *Miniature Guide to Critical Thinking* (including
counter-arguments, limitations, and rejected alternatives):

| Element or standard | Candid assessment / weakness surfaced | Resolution or accepted trade-off |
|---|---|---|
| Accuracy (`cut_silent` on TCP) | Earlier draft allowed dropping TCP bytes mid-stream and resuming after `heal`, which TCP cannot do | Fixed in D4: TCP stalls with `WouldBlock` while UDP drops silently |
| Depth (armed/ZC coupling) | Plain `Sockets` alone could not match `ops_armed.rs`/`area.rs` draw order (`RESET` before `ENOBUFS`, `ENFILE` client-reset, `area.wake`) | Accepted trade-off in D3: 6 narrow two-phase hooks keep `Area` out of UltraState while matching draw order; downside is light API coupling to Longshore's armed-op lifecycle |
| Intellectual honesty (`datasync`) | `Disk` stores no timestamps, permissions, or xattrs, so file-level `datasync` is indistinguishable from `sync` | Fixed in D6: `datasync` refuses directories (`DiskError::Invalid`) and documents the metadata-free over-approximation openly instead of claiming a fake distinction |
| Completeness (`OpenFlags::direct`) | Checking only `file_off` and `len` missed buffer pointer alignment, `write_gather` per-piece alignment, and `punch` alignment from Longshore's `contract_files/refusals.rs` | Fixed in D6; accepted friction: unit tests must use aligned buffers (e.g., `#[repr(align(4096))]`) for direct I/O |
| Logic (`PacketLink::digest`) | Hashing `PacketLink`'s free-stack or raw slot indices violates history-independent digest equality | Fixed in D7: digest logical queue order only; openly note that `Disk::digest` still holds `next_ino` / `log_arena_tail` |
| Accuracy (MSRV) | Previous draft assumed workspace `1.90` matched Longshore, which actually promises `1.89` | Fixed in D1: pin `rust-version = "1.89"` explicitly on `ultrastate_sim` |
| Fairness / Scope | Bundling greenfield `Cluster`/`ScriptedPeer`/`IoQueue` delayed Longshore deduplication unnecessarily | Fixed by splitting out `add-cluster-sim-and-io-queue` |

## Risks / Trade-offs

- **Trace-hash drift on Longshore seeds:** a single reordered `Chooser` draw breaks `sim_traces`.
  → Zero-rate faults draw nothing; D3 hooks preserve exact armed/ZC draw order; scratch parity gate
  runs before merge.
- **Narrow hook surface in `sockets/hooks.rs`:** couples `Sockets` modestly to the needs of
  external zero-copy engines (`ops_armed.rs`, `area.rs`). → Keep hooks small, well-documented, and
  free of `BufId`/`Area` types.
- **Pointer alignment checks in `OpenFlags::direct`:** stack arrays `[u8; N]` in Rust are 1-byte
  aligned by default and fail `direct` alignment checks unless explicitly aligned. → Document clearly
  and use an aligned test helper buffer; default `OpenFlags::direct` to `false`.
- **Mutation-testing duration:** `.cargo/mutants.toml` examines all of
  `crates/ultrastate_sim/src/**/*.rs`. → Splitting out Change 2 keeps Change 1's mutant count
  smaller; verify every equivalent-mutant exclusion with the `comm` check.
