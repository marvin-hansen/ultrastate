# Transition to the Rocq-Centered Architecture

This note tracks UltraState's migration to the target reference architecture in
[`ARCHITECTURE.md`](../../ARCHITECTURE.md). It records the architectural decision, measures `main`
at commit `00814b6` (after archiving
[`2026-12-31-complete-rocq-exec-and-hand-gate`](../changes/archive/2026-12-31-complete-rocq-exec-and-hand-gate/proposal.md)
in PR #3 at `230e4fb` and
[`2026-12-31-add-ultrastate-rust-core-gen`](../changes/archive/2026-12-31-add-ultrastate-rust-core-gen/proposal.md)
at `7850668`, merged upstream in PR #4 at `e028713`)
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
   `Print Assumptions`, and turns specification-side read-set isolation (`UltraStep`), covering
   soundness (`UltraCluster`), and restart preservation into kernel-checked proofs instead of
   trusted TLA+ analyzers (`ultrastate_tla`), leaving only the small Rust-side AST checker
   (`ultrastate_reads`) and audited check harnesses in the core-gate TCB.

### Known Risks and Mitigations

| Risk | Mitigation |
|---|---|
| `rocq_gen` becomes a bottleneck on production-scale TLA+ (epochs, checkpoints, dynamic membership) | Keep `ultrastate_codegen` (`gen`) active until `rust_gen` matches `paxos_single`, `paxos_multi`, and `vsr`; route all new Rust codegen features to `rust_gen` alone |
| Bounded `TLA+ ↔ Rocq` seam (`--cases`: ~40,000 `Step` pairs, ~2,000 states per config) vs. exhaustive `TLA+ ↔ Rust` comparison | Treat `Spec.v` as authoritative once stabilized, or emit a thin `α`/`tla-rs` check harness over `rust_gen`'s output without keeping a second Rust generator |
| Slower early iteration and no liveness/atomics in Rocq | Use `tla-rs` for early design and liveness, translation-only `proof.txt` (no `invariant`) for fast `Spec.v`/`Exec.v` checks, `ultrastate_sim` for I/O faults, and `loom` for atomics |

## Current Implementation Measured Against Target (`00814b6` / PR #4 `e028713`)

### Compliance Scorecard (`C1`–`C12`)

| ID | Status | Current Implementation / Evidence on `main` | Remaining Gap |
|---|---|---|---|
| C1 | Done | `ultrastate_rocq` (`rocq_gen`) translates TLA+ to `Spec.v`; `source rocq` + `Witness.v` + hand-written `Exec.v` (`--only executable`, PR #3) proved on fixture `lease` by `ultrastate_receipts` | None |
| C2 | Partial | Cluster (`paxos_single`, `paxos_multi`, `vsr`, `counter`) and single machine (`timers`, `lease`) supported | Pure decision-function specification shape not yet designed or generated |
| C3 | Done | `Exec.v` proves `init_ok`, `next_sound`, `next_complete`, `<Property>_ok`, `Assumptions_ok`, `Next_same`, `<Property>_same`, `<Property>_explored`, `StateXOK` (tied by `reflexivity` to `TypeOK` conjuncts when `invariant` is present), and optional `stillX`/`stillX_ok` (PR #3) | None |
| C4 | Done | Rules R1–R24 (`Tables.v`, `Sequences.v`, partial-path `EXCEPT`); translation-only `proof.txt` (reading `TypeOK` directly without `invariant`); `--cases` verified on [`paxos_single`](../../examples/paxos/paxos_single/rocq/rocq.receipt.md) (117,046 cases + 8 lemmas), [`paxos_multi`](../../examples/paxos/paxos_multi/rocq/rocq.receipt.md) (118,288 cases), [`vsr`](../../examples/vsr/rocq/rocq.receipt.md) (78,783 cases) | Production VSR extensions (epochs, checkpoints, membership changes) will stress rules further |
| C5 | Done | Capped parallel Rocq gate in `ultrastate_receipts` + `scripts/rocq-gate.sh`, `Print Assumptions`, claim skipping, `--root`/`--library`, `--only executable`, self-test over `lease`/`counter`/`timers` and 25 planted errors in [`conformance/refused/rocq.txt`](../../conformance/refused/rocq.txt) (including 4 `hand-*` fixtures from PR #3) | Extend gate modes to `--core` ([`add-rocq-core-gate-and-receipt`](../changes/add-rocq-core-gate-and-receipt/proposal.md)), `--covering`, `--states`, `--cluster`, and `--program` |
| C6 | Partial | `crates/ultrastate_rust` (`rust_gen`, PR #4) reads Rocq-printed `Spec.v` + `core.txt` (`--check`, `--files`, `--manifest=standalone`, `--root`/`--library`) and emits `#![no_std]`, `#![forbid(unsafe_code)]`, zero-dependency Rust cores (`Int <= i32` with `i64` intermediates, `Set <= 64` offset-shifted, `[Set; n]`, bounded `list` with canonical `FILL`, `is_table`/`tabulate`/`look`, all 31 named Rocq functions, single-crate `src/bin/check.rs`); standalone [`lease_core`](../../conformance/fixtures/rocq/lease/out/lease_core/) committed (`Int = i8`, `Option<Grant>`); validated on `timers`, `counter`, `examples/paxos/paxos_single`, and synthetic feature specs | Unsigned/64-bit sizing, sets >64 members, in-place `&mut` steps, `Option`/pair results, `<name>_node` generation, migrating `paxos_single`/`paxos_multi`/`vsr` off `gen`, and finishing deferred `ultrastate_rust` mutation testing (Task 5.4: Batch A `core_list` + `shape` completed; Batches B/C + full run pending) |
| C7 | Partial | `rust_gen`'s `src/bin/check.rs` emits chunked `Lib.v`, `Init.v`, and `Cases_<Arm>.v` (`cover1`/`cover2`); pre-write `ultrastate_reads` check verifies library modules strictly excluding `src/bin/`; `--files` emits `UltraStep` lemmas (`Names.v`, `Step_reads_<Arm>.v`, `Step_closed.v`, `Domain_read.v`, `Step_index.v`, `Cover_<Arm>.v`, preserving `rocq/core/hand/*.v`), compiled in Rocq 9.3.1 on `lease`, `timers`, `counter`, and synthetic `table` | Gate-owned `--core` gate, `core.receipt.md`, and `conformance/refused/rust.txt` ([`add-rocq-core-gate-and-receipt`](../changes/add-rocq-core-gate-and-receipt/proposal.md)), plus Phase 3 structural `syn` `same-but-constants`, Rocq symbolic `Step_bounds` (`lia` no-overflow), and `src/bin/check.rs` AST audit |
| C8 | Partial / Staged | `ultrastate_sweep` implements full BFS, rank-ordered covering search, symmetry, certificates, and `*.covering.md`; [`rocq/cluster/`](../../rocq/cluster/) staged | Wire Rocq-proved `Next_covers`/`Still`/`<Property>_covered`, `Text.v`/`Start.v`/`States_<k>.v`, and `--covering`/`--states`/`--cluster` gates |
| C9 | Not Started | Restart preservation argued in prose in [`docs/PROOF_TRANSFER.md`](../../docs/PROOF_TRANSFER.md); contract designed in [`rocq/README.md`](../../rocq/README.md) | Generate `<name>_node`, emit `Restart_stored`/`Number_kept`/`Number_set`/`Restart_agrees`, and implement `--program` gate |
| C10 | Done | `ultrastate_sim` holds seeded chooser, RNG, digest, simulated disk (plus Gap 9 extensions), `PacketLink`, 11 shared `Fault` constants, `Sockets` + `PacketMarks` + 6 two-phase hooks ([`2026-12-30-relocate-network-simulator`](../changes/archive/2026-12-30-relocate-network-simulator/proposal.md), merged in `b01470e`), and `Clock`, `Machine`, `Cluster`, `ScriptedPeer`, and opt-in `IoQueue` ([`2026-12-30-add-cluster-sim-and-io-queue`](../changes/archive/2026-12-30-add-cluster-sim-and-io-queue/proposal.md)) | Remaining node integration (`<name>_node` trait binding in Phase 2) tracks under `C9`/`C11` |
| C11 | Not Started | Fixture `timers` covers a single machine in `Spec.v`, without a caller contract or side-by-side runner | Define single-machine caller contract and side-by-side core/caller exploration harness |
| C12 | Partial | `rocq.receipt.md` implemented (`check`, `stale`, offline SHA-256 chain, plus optional `executable` claim from PR #3); legacy `*.receipt.md`, `*.covering.md`, `proof.receipt.md` still active | Implement `core.receipt.md` ([`add-rocq-core-gate-and-receipt`](../changes/add-rocq-core-gate-and-receipt/proposal.md)), `cluster.receipt.md`, and `program.receipt.md`; retire legacy generator (`ultrastate_codegen`), `ultrastate_tla` read/eligibility analyzers, and TLAPS (`ultrastate_reads` stays permanently in `CoreGate`) |

### Active Temporary Bridges and Workarounds on `main`

These components remain in production only until Phases 2–5 replace them:

- **`crates/ultrastate_codegen` (`gen`):** active TLA+-to-Rust bridge generating `paxos_single`,
  `paxos_multi`, and `vsr` crates and `_check` crates. Frozen for new backend features; receives
  maintenance only.
- **TLAPS proofs and `scripts/proof-gate.py` (`proof.receipt.md`):** active unbounded safety proofs
  for `paxos_single`, `paxos_multi`, and `vsr` until full Rocq proofs replace them.
- **`ultrastate_tla` static read and covering-eligibility analyzers:** trusted TLA+ static checks
  used by `gen` crates; replaced by kernel-checked `UltraStep` (`Step_reads_<Arm>`) and
  `UltraCluster` (`Next_covers`, `Still`, `<Property>_covered`) lemmas. (By contrast,
  `crates/ultrastate_reads` is retained permanently as `CoreGate`'s small Rust-side read-set and
  purity checker on `src/lib.rs`.)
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

1. **Step 1 (Completed — PR #3,
   [`2026-12-31-complete-rocq-exec-and-hand-gate`](../changes/archive/2026-12-31-complete-rocq-exec-and-hand-gate/proposal.md),
   merged at `230e4fb`):** extended `Exec.v` with `Next_same`, `<Property>_same`,
   `<Property>_explored`, `StateXOK` (tied by `reflexivity` to `TypeOK` conjuncts when `invariant`
   is present), and optional `stillX`/`stillX_ok`; added the isolated `--only executable` gate for
   hand-written `Exec.v`, `conformance/fixtures/rocq/lease/rocq/Exec.v`, and 4 `hand-*` planted
   errors in `conformance/refused/rocq.txt` (25 total).
2. **Step 2 (Completed — PR #4,
   [`2026-12-31-add-ultrastate-rust-core-gen`](../changes/archive/2026-12-31-add-ultrastate-rust-core-gen/proposal.md),
   archived at `7850668`, merged upstream at `e028713`):** implemented `crates/ultrastate_rust`
   (`rust_gen`) reading Rocq-printed `Spec.v` + `core.txt`, single-crate `src/bin/check.rs`,
   library-only `ultrastate_reads` verification, `--files` `UltraStep` lemma emitter (`Names.v`,
   `Step_reads_<Arm>.v`, `Step_closed.v`, `Domain_read.v`, `Step_index.v`, `Cover_<Arm>.v`,
   preserving `rocq/core/hand/*.v`), standalone `conformance/fixtures/rocq/lease/out/lease_core`,
   validation across `timers`, `counter`, `examples/paxos/paxos_single`, and synthetic feature
   specs, and CI-safe `has_rocq` guards. Deferred follow-up: complete remaining mutation testing
   batches B/C and the full 582-mutant run (`scripts/mutants.sh --full --crate ultrastate_rust`,
   Task 5.4; Batch A `core_list` + `shape` completed).
3. **Step 3 (Next — open change
   [`add-rocq-core-gate-and-receipt`](../changes/add-rocq-core-gate-and-receipt/proposal.md)):**
   implement the `--core` gate in `ultrastate_receipts` and `scripts/rocq-gate.sh`, manifest audit,
   gate-owned `UltraStep` probes, `core.receipt.md` (`check`, `stale --targets cores`), 11 planted
   errors in `conformance/refused/rust.txt`, and `conformance/fixtures/rocq/lease/rocq/core.receipt.md`.
4. **Step 4 (Pending):** add `UltraCluster` lemma generation, `Text.v`/`Start.v`/`States_<k>.v`,
   `<name>_node` and restart lemmas, `--covering`, `--states`, `--cluster`, and `--program` gates,
   `cluster.receipt.md`, `program.receipt.md`, and `conformance/refused/cluster.txt`.

### Phase 3 — Tables, Pure Functions & Single-Machine Contracts

Addresses Longshore follow-ups 1 and 2 in
[`2026-12-28-longshore-needs.md`](2026-12-28-longshore-needs.md):

1. Upgrade `same-but-constants` to a `CoreGate` structural `syn` AST isomorphism check sealed in
   `core.receipt.md`, paired with Rocq symbolic `Step_bounds` (`lia` no-overflow proofs at shipped
   `Int` widths), boundary-value spot checks, and a `syn` AST audit of `src/bin/check.rs`.
2. Widen `rust_gen` (and `ultrastate_reads` for `&mut Node` in-place steps and pure decision
   functions) beyond its Stage 2 subset with unsigned/64-bit sizing, in-place `&mut` steps,
   multiplication, `min`/`max`, wrap-around power-of-two arithmetic, bit sets past 64 members, and
   `option`/pair result types.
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
3. Remove `crates/ultrastate_codegen`, `ultrastate_tla`'s legacy read/eligibility analyzers, TLAPS
   proof modules, and `scripts/proof-gate.py` (keeping `crates/ultrastate_reads` permanently for
   `CoreGate`'s Rust-side read-set and purity check).

## Retirement Exit Criteria

Delete `ultrastate_codegen` (`gen`), `ultrastate_tla`'s legacy read/eligibility analyzers, TLAPS
proof modules, and `scripts/proof-gate.py` only when all five hold:

1. `paxos_single`, `paxos_multi`, and `vsr` carry current `rocq.receipt.md` proving their safety
   theorems in Rocq (not comparison-only).
2. All three examples generate `<name>_core` and `<name>_node` through `rust_gen` and carry
   current `core.receipt.md`, `cluster.receipt.md`, and `program.receipt.md`.
3. `scripts/rocq-gate.sh --self-test` passes planted-error suites across `rocq.txt`,
   `cluster.txt`, and `rust.txt`.
4. `make check-receipts`, `make fix`, `make build`, and `make test` pass with zero references to
   `gen`, `ultrastate_tla`'s legacy read/eligibility analyzers, or `proof-gate.py`.
5. No active external repository (such as Longshore or UltraGraphDB) still pins `gen` or TLAPS
   for a shipped crate.
