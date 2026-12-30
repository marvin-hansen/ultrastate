# Transition to the Rocq-Centered Architecture

This note tracks UltraState's migration to the target reference architecture in
[`ARCHITECTURE.md`](../../ARCHITECTURE.md). It records the architectural decision, measures `main`
at commit `10ad8ab` (after archiving
[`2026-12-30-add-rocq-proof-gate`](../changes/archive/2026-12-30-add-rocq-proof-gate/proposal.md))
against criteria `C1`–`C12`, inventories active temporary bridges, and sets out the remaining
phases and retirement criteria.

## Architectural Decision: Converging on Rocq

UltraState compares two ways to support both distributed protocols and sequential algorithms in one
toolkit:

- **Option A (chosen):** Dual authoring front ends (TLA+ and native Rocq) converge on Rocq as the
  common formal IR and proof gate, feeding one Rust backend (`rust_gen`) and shared verification
  tooling (`ultrastate_sweep`, `ultrastate_sim`, `ultrastate_receipts`).
- **Option B (rejected):** Two permanent parallel tracks—TLA+ → Rust and Rocq → Rust—sharing only
  downstream exploration and testing.

Option A wins for four reasons:

1. **Cross-layer proofs.** Systems such as UltraGraphDB and Longshore combine consensus protocols
   with local storage tables, WAL recovery, and state machines. One Rocq universe lets theorems
   span both layers under one kernel; separate TLA+/TLAPS and Rocq tracks cannot import each
   other's theorems.
2. **One Rust backend.** Features needed by Longshore and UltraGraphDB (64-bit unsigned storage,
   in-place steps, sets >64 members, decision functions, covering impls, restart harnesses, and
   standalone crates) live in `rust_gen` instead of diverging across two generators and two
   check-crate formats.
3. **Front-end fit.** TLA+ and `tla-rs` handle relational `Next`, refinement mappings, liveness,
   and short traces. Native Rocq (`source rocq`) expresses algorithms, algebraic types, and pure
   decision functions directly without sentinel values or artificial state machines.
4. **Smaller TCB.** Rocq replaces TLAPS's multi-prover stack with one kernel and
   `Print Assumptions`, and turns read-set isolation (`UltraStep`), covering soundness
   (`UltraCluster`), and restart preservation into kernel-checked proofs instead of trusted Rust
   analyzers.

### Known Risks and Mitigations

| Risk | Mitigation |
|---|---|
| `rocq_gen` becomes a bottleneck on production-scale TLA+ (epochs, checkpoints, dynamic membership) | Keep `ultrastate_codegen` (`gen`) active until `rust_gen` matches `paxos_single`, `paxos_multi`, and `vsr`; route all new Rust codegen features to `rust_gen` alone |
| Bounded `TLA+ ↔ Rocq` seam (`--cases`: ~40,000 `Step` pairs, ~2,000 states per config) vs. exhaustive `TLA+ ↔ Rust` comparison | Treat `Spec.v` as authoritative once stabilized, or emit a thin `α`/`tla-rs` check harness over `rust_gen`'s output without keeping a second Rust generator |
| Slower early iteration and no liveness/atomics in Rocq | Use `tla-rs` for early design and liveness, translation-only `proof.txt` (no `invariant`) for fast `Spec.v`/`Exec.v` checks, `ultrastate_sim` for I/O faults, and `loom` for atomics |

## Current Implementation Measured Against Target (`10ad8ab`)

### Compliance Scorecard (`C1`–`C12`)

| ID | Status | Current Implementation / Evidence on `main` | Remaining Gap |
|---|---|---|---|
| C1 | Done | `ultrastate_rocq` (`rocq_gen`) translates TLA+ to `Spec.v`; `source rocq` + `Witness.v` fixture `lease` proved by `ultrastate_receipts` | Hand-written `Exec.v` claim gate (`--only executable`) not yet built |
| C2 | Partial | Cluster (`paxos_single`, `paxos_multi`, `vsr`) and single machine (`timers`, `lease`) supported | Pure decision-function specification shape not yet designed or generated |
| C3 | Partial | `Exec.v` proves `init_ok`, `next_sound`, `next_complete`, `<Property>_ok`, and `Assumptions_ok` | `StateXOK`, `Next_same`, `<Property>_same`, `<Property>_explored`, and `stillX`/`stillX_ok` not yet emitted |
| C4 | Done | Rules R1–R24 (`Tables.v`, `Sequences.v`, partial-path `EXCEPT`); translation-only `proof.txt`; `--cases` verified on [`paxos_single`](../../examples/paxos/paxos_single/rocq/rocq.receipt.md) (117,046 cases + 8 lemmas), [`paxos_multi`](../../examples/paxos/paxos_multi/rocq/rocq.receipt.md) (118,288 cases), [`vsr`](../../examples/vsr/rocq/rocq.receipt.md) (78,783 cases) | Production VSR extensions (epochs, checkpoints, membership changes) will stress rules further |
| C5 | Done | Capped parallel Rocq gate in `ultrastate_receipts` + `scripts/rocq-gate.sh`, `Print Assumptions`, claim skipping, `--root`/`--library`, self-test over `lease`/`counter`/`timers` and 21 planted errors in [`conformance/refused/rocq.txt`](../../conformance/refused/rocq.txt) | Extend gate modes to `--core`, `--covering`, `--states`, `--cluster`, `--program`, and `--only executable` |
| C6 | Not Started | `ultrastate_codegen` (`gen`) still generates TLA+-derived Rust cores; `rust_gen` does not exist on `main` | Build `rust_gen` reading Rocq-printed `Spec.v` with 64-bit/unsigned sizing, sets >64, in-place steps, `Option`/pairs, standalone crates |
| C7 | Staged | [`rocq/step/`](../../rocq/step/) (`Step.v`, `Cover.v`) staged; `core.txt` format documented in [`rocq/README.md`](../../rocq/README.md) | Emit core check harness and implement `--core` gate, `Step_reads`/`Step_closed`/`Domain_read`/`Step_index`/`Cover`, and `same-but-constants` |
| C8 | Partial / Staged | `ultrastate_sweep` implements full BFS, rank-ordered covering search, symmetry, certificates, and `*.covering.md`; [`rocq/cluster/`](../../rocq/cluster/) staged | Wire Rocq-proved `Next_covers`/`Still`/`<Property>_covered`, `Text.v`/`Start.v`/`States_<k>.v`, and `--covering`/`--states`/`--cluster` gates |
| C9 | Not Started | Restart preservation argued in prose in [`docs/PROOF_TRANSFER.md`](../../docs/PROOF_TRANSFER.md); contract designed in [`rocq/README.md`](../../rocq/README.md) | Generate `<name>_node`, emit `Restart_stored`/`Number_kept`/`Number_set`/`Restart_agrees`, and implement `--program` gate |
| C10 | Done | `ultrastate_sim` holds seeded chooser, RNG, digest, simulated disk (plus Gap 9 extensions), `PacketLink`, 11 shared `Fault` constants, `Sockets` + `PacketMarks` + 6 two-phase hooks ([`2026-12-30-relocate-network-simulator`](../changes/archive/2026-12-30-relocate-network-simulator/proposal.md), merged in `b01470e`), and `Clock`, `Machine`, `Cluster`, `ScriptedPeer`, and opt-in `IoQueue` ([`2026-12-30-add-cluster-sim-and-io-queue`](../changes/archive/2026-12-30-add-cluster-sim-and-io-queue/proposal.md)) | Remaining node integration (`<name>_node` trait binding in Phase 2) tracks under `C9`/`C11` |
| C11 | Not Started | Fixture `timers` covers a single machine in `Spec.v`, without a caller contract or side-by-side runner | Define single-machine caller contract and side-by-side core/caller exploration harness |
| C12 | Partial | `rocq.receipt.md` implemented (`check`, `stale`, offline SHA-256 chain); legacy `*.receipt.md`, `*.covering.md`, `proof.receipt.md` still active | Implement `core.receipt.md`, `cluster.receipt.md`, `program.receipt.md`; retire legacy generator, `ultrastate_reads`, and TLAPS |

### Active Temporary Bridges and Workarounds on `main`

These components remain in production only until Phases 2–5 replace them:

- **`crates/ultrastate_codegen` (`gen`):** active TLA+-to-Rust bridge generating `paxos_single`,
  `paxos_multi`, and `vsr` crates and `_check` crates. Frozen for new backend features; receives
  maintenance only.
- **`crates/ultrastate_reads`:** trusted Rust source parser validating read-set isolation for `gen`
  crates; replaced by kernel-checked `UltraStep` lemmas (`Step_reads_<Arm>`, `Step_closed`).
- **TLAPS proofs and `scripts/proof-gate.py` (`proof.receipt.md`):** active unbounded safety proofs
  for `paxos_single`, `paxos_multi`, and `vsr` until full Rocq proofs replace them.
- **`ultrastate_tla` static covering-eligibility analyzer:** trusted static check emitting
  `impl Covering` for `gen` crates; replaced by kernel-checked `UltraCluster` lemmas
  (`Next_covers`, `Still`, `<Property>_covered`).
- **Prose restart proof in [`docs/PROOF_TRANSFER.md`](../../docs/PROOF_TRANSFER.md):** replaced by
  `--program` (`Restart_stored`, `Number_kept`, `Number_set`, `Restart_agrees`) and exhaustive
  single-node crash exploration in `ultrastate_sim`.

## Phased Transition Plan

### Phase 1 — Rocq Front End & Proof Gate (Completed)

Archived in [`2026-12-30-add-rocq-proof-gate`](../changes/archive/2026-12-30-add-rocq-proof-gate/proposal.md)
at commit `10ad8ab`:

- `ultrastate_rocq` (`rocq_gen`) with rules R1–R24, `Tables.v`, `Sequences.v`, partial-path
  `EXCEPT`, symbolic `Spec.v`/`Exec.v`, tactic generation, small-model invariant trial, `--cases`,
  and optional `invariant` for comparison-only `proof.txt`.
- `ultrastate_receipts` Rocq proof gate, `rocq.receipt.md`, `scripts/rocq-gate.sh`, CI workflow,
  `--root`/`--library`, and self-test with 21 planted errors in `conformance/refused/rocq.txt`.
- Shared library [`rocq/lib/`](../../rocq/lib/), fixtures `lease`, `counter`, and `timers`,
  comparisons for `paxos_single`, `paxos_multi`, and `vsr`, and 8 representative Synod lemmas.

### Phase 2 — Rocq-to-Rust Core, Cluster & Program Gates

Matches the design already documented in [`rocq/README.md`](../../rocq/README.md) and the staged
libraries [`rocq/step/`](../../rocq/step/) and [`rocq/cluster/`](../../rocq/cluster/):

1. Extend `Exec.v` with `StateXOK`, `Next_same`, `<Property>_same`, `<Property>_explored`, and
   optional `stillX`/`stillX_ok`; add the `--only executable` gate for hand-written `Exec.v`.
2. Build `rust_gen` reading Rocq-printed `Spec.v` + `core.txt`, including unsigned/64-bit sizing,
   in-place steps, standalone crates, and `--root` external repository support.
3. Emit `<name>_core`, `<name>_node`, and Rocq validation lemma files (`UltraStep`,
   `UltraCluster`, `Text.v`, restart lemmas).
4. Add `--core`, `--covering`, `--states`, `--cluster`, and `--program` gates to
   `ultrastate_receipts` and `scripts/rocq-gate.sh`, plus `core.receipt.md`, `cluster.receipt.md`,
   `program.receipt.md`, and `conformance/refused/{cluster,rust}.txt`.

### Phase 3 — Tables, Pure Functions & Single-Machine Contracts

Addresses Longshore follow-ups 1 and 2 in
[`2026-12-28-longshore-needs.md`](2026-12-28-longshore-needs.md):

1. Add `same-but-constants` checking for Rocq-generated cores used at shipped sizes beyond the
   exhaustively compared instance.
2. Add multiplication, `min`/`max`, wrap-around power-of-two arithmetic, bit sets past 64 members,
   and `option`/pair result types.
3. Add pure decision-function specifications (direct functional theorems, no fabricated state
   machine).
4. Define the single-machine caller contract and side-by-side core/caller exploration harness.

### Phase 4 — Unified Multi-Machine Simulator

Addresses Longshore follow-up 3 and
[`2026-12-17-simulated-disk-and-network.md`](2026-12-17-simulated-disk-and-network.md). Phase 4 is
split into three decoupled pieces so simulator relocation advances without waiting on `rust_gen`,
and Longshore deduplication advances without waiting on greenfield multi-machine APIs:

1. **Relocate network simulator (completed and archived in
   [`2026-12-30-relocate-network-simulator`](../changes/archive/2026-12-30-relocate-network-simulator/proposal.md),
   merged on `main` at `b01470e` via PR #1):**
   kept everything inside `crates/ultrastate_sim` (zero dependencies, `#![deny(unsafe_code)]`,
   `publish = false`, `rust-version = "1.89"`), moving `PacketLink`, 11 shared `Fault` constants,
   and plain-call `Sockets` (with `PacketMarks`, routes, `cut_reset`, TCP-safe `cut_silent`, and
   two-phase hooks for external zero-copy engines), plus the four `Disk` extensions (byte-granular
   short writes, mid-file short reads, `OpenFlags::direct` alignment enforcement, and
   `Disk::datasync` refusing directories). Verified with 291 unit + 4 sealed tests (default and
   Rust `1.89`), 1,172/1,172 mutants passing (`1,106 caught, 66 unviable`), and full Longshore
   scratch parity across all 19 `longshore_sim` targets. Unblocks Longshore's
   `move-network-simulator-to-ultrastate`.
2. **Multi-machine cluster sim and opt-in `IoQueue` (completed and archived in
   [`2026-12-30-add-cluster-sim-and-io-queue`](../changes/archive/2026-12-30-add-cluster-sim-and-io-queue/proposal.md)):**
   added global-vs-local `Clock`, `Machine`, `Cluster` (over shared `Sockets`, with
   `digest_timed`/`digest_untimed` modes, peer-range asymmetric `cut_silent`/`cut_reset`, and Rule 6
   duplicate-process tracking), protocol-agnostic `ScriptedPeer`, and opt-in fixed-capacity
   `IoQueue` (with compacted payload arena, escaping in-flight network sends, full crash settlement
   for all disk mutations and syncs, and canonical slot-index-free `Digest`, plus
   `digest_with_op_ids`), alongside an end-to-end Rules 1–6 and 3-node quorum linearizability
   harness in `crates/ultrastate_sweep/tests/sim_harness/` (`3,340` added / `29` deleted
   `ultrastate_sim/src` LOC, `2,862` added `ultrastate_sim/tests` LOC, and `sim_harness` tests).
   Verified with 361 unit + 7 sealed tests in `ultrastate_sim` (default and Rust `1.89`),
   4 `sim_harness` tests in `ultrastate_sweep`, zero external dependencies, and 560/560 diff mutants
   passing (`498 caught, 62 unviable`; 3 new equivalent exclusions verified via `comm`).
3. **Generated node integration (attached during Phase 2):** once `rust_gen` emits `<name>_node`,
   bind its static-dispatch I/O trait to `IoQueue` and `Cluster`, exhaustively explore one machine
   with arbitrary disk/network faults against the six durable-storage rules, run seeded cluster
   simulations with linearizability testing, and seal dynamic bounds in `program.receipt.md`.

### Phase 5 — Full Consensus Migration & Legacy Bridge Retirement

1. Complete full unbounded Rocq proofs for `paxos_single` (all remaining lemmas and `Safety.v`),
   `paxos_multi`, and `vsr` (including production VSR extensions described in
   [`2026-12-16-production-vsr-recovery.md`](2026-12-16-production-vsr-recovery.md)).
2. Regenerate all example crates via `rust_gen` with current `rocq`, `core`, `cluster`, and
   `program` receipts.
3. Remove `crates/ultrastate_codegen`, `crates/ultrastate_reads`, TLAPS proof modules, and
   `scripts/proof-gate.py`.

## Retirement Exit Criteria

Delete `ultrastate_codegen` (`gen`), `ultrastate_reads`, TLAPS proof modules, and
`scripts/proof-gate.py` only when all five hold:

1. `paxos_single`, `paxos_multi`, and `vsr` carry current `rocq.receipt.md` proving their safety
   theorems in Rocq (not comparison-only).
2. All three examples generate `<name>_core` and `<name>_node` through `rust_gen` and carry
   current `core.receipt.md`, `cluster.receipt.md`, and `program.receipt.md`.
3. `scripts/rocq-gate.sh --self-test` passes planted-error suites across `rocq.txt`,
   `cluster.txt`, and `rust.txt`.
4. `make check-receipts`, `make fix`, `make build`, and `make test` pass with zero references to
   `gen`, `ultrastate_reads`, or `proof-gate.py`.
5. No active external repository (such as Longshore or UltraGraphDB) still pins `gen` or TLAPS
   for a shipped crate.
