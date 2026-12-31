## Why

Three links are missing between the executable form (`Exec.v`) and proved reachability (`Reachable Init Next`):

1. **Simulation and exploration lemmas are not emitted.** `ultrastate_rocq` generates `init_ok`, `next_sound`,
   `next_complete`, and `<Property>_ok`, yet omits `Same`-preservation (`Next_same`, `<Property>_same`) and the
   exploration transfer theorem (`<Property>_explored`) that lets an exhaustive check of `nextX` speak about
   `Reachable Init Next`.
2. **`StateXOK` and `stillX` are not emitted or tied to `TypeOK`.** Downstream core generation (Stage 2) and covering
   search (Stage 3) need `StateXOK` to match `TypeOK_v (den sx)` exactly, including when `proof.txt` omits `invariant`,
   and need optional `stillX` / `stillX_ok` when `rocq/core.txt` declares `still computed`.
3. **Hand-written Rocq specifications cannot gate a hand-written `Exec.v`.** A `source rocq` folder such as
   `conformance/fixtures/rocq/lease` has no way to prove an executable form under a gate-owned claim without trusting
   statements or shadowed definitions inside `Exec.v`.

Closing these gaps completes Stage 1 of the Rocq architecture described in `rocq/README.md` without pulling Stage 2
(`ultrastate_rust`) or Stage 3 (cluster/covering receipts) into the same change set.

## What Changes

- **`ultrastate_rocq` (`crates/ultrastate_rocq/src/types/exec_file/`):**
  - Emit `Next_same`, `<Property>_same`, and `<Property>_explored` in generated `Exec.v`. Detect properties that index
    a state function by a non-bound expression (for example, `nodes[nodes[p].heard]`), omit `<Property>_same` and
    `<Property>_explored`, and emit an explanatory comment in their place.
  - Emit `StateXOK (sx : StateX) : Prop` as one conjunction of unfolded `TypeOK_v (den sx)` in `State` field order.
    Refuse any state variable lacking a `v \in S` or `v \subseteq S` conjunct in `TypeOK`. Support `proof.txt` without
    an `invariant` line by reading `TypeOK` directly from the TLA+ module (recording `compared, nothing is proved`).
  - Emit optional `stillX` and `stillX_ok` when `rocq/core.txt` declares `still computed`. Refuse `still computed` on
    a single machine or when a history variable's update cannot be decided.
- **`ultrastate_receipts` and `scripts/rocq-gate.sh`:**
  - In `probe/equivalences.rs` and `schedule/schedule_probe.rs`, when `out/inv/TypeOK_*.v` exists, add those
    `TypeOK_*` units to `probe_needs` for `UnitId::Proof("Exec")` and tie `StateXOK sx` by `reflexivity` to the
    conjunction of `TypeOK_v (den sx)` in `State` field order, refusing any narrowed or widened domain. When `proof.txt`
    omits `invariant` (translation-only mode, no `out/inv/`), omit that `TypeOK_v` reflexivity tie.
  - Also probe generated `Next_same` unconditionally and `<Property>_same` / `<Property>_explored` for every property
    in `proof.txt` not skipped due to non-bound indexing.
  - Add `ClaimName::Executable`, `RocqSubject::Executable`, and `--only executable` support for `source rocq` folders
    that contain `rocq/Exec.v`. When `rocq/Exec.v` is present, `executable` is a required claim of `rocq.receipt.md`
    (existing records without it become `Stale`, and `RocqRecord::proved()` requires both `Theorem` and `Executable`).
    Folders without `Exec.v` remain unchanged.
  - Probe `Proof.Spec.State` after `Spec.vo` compiles in `BuildFolder` by invoking pinned `rocq` via `RocqTool`
    (scrubbing `ROCQPATH`/`COQPATH`) under `Caps` via `Runner` (never regex-parsing `Spec.v` text). Refuse a `State`
    that is not a record, takes parameters, has no variables, or has a field that is neither a value nor a `T -> Prop`
    set (for example, a function to `Node`).
  - Generate an isolated probe file importing neither `Spec` nor `Exec` (all symbols fully qualified as `Proof.Spec.*`
    and `Proof.Exec.*`) verifying all 9 statements from `rocq/README.md`: `init_ok`, `next_sound`, `next_complete`,
    `<Property>_ok`, `den` value/set equations, `Same` value/set projections, `Next_same`, `<Property>_same`, and
    `<Property>_explored` with `ReachableX` written out. Check `Print Assumptions` against `rocq-axioms.txt` without
    requiring `NodeEq`, `Message_eqb`, or `AssumptionsX`.
  - Record the optional `executable` claim in `rocq.receipt.md` after the theorem, sealing `Exec.v` by SHA-256.
- **Reference fixture and planted-error suite:**
  - Commit `conformance/fixtures/rocq/lease/rocq/Exec.v` (single machine with `grants : Grant -> Prop` set, following
    rules 1–11 of `rocq/README.md`).
  - Add 4 planted-error fixtures: `conformance/fixtures/rocq/hand-shadowed-spec`, `hand-same-omits-var`,
    `hand-weaker-complete`, and `hand-admitted-eventx`, and list all 4 in `conformance/refused/rocq.txt` (sealing
    `RocqGate` and `rocq.receipt.md` per `AGENTS.md`; reserving `conformance/refused/cluster.txt` for Stage 3).

Not in this change:

- `crates/ultrastate_rust` (`rust_gen`), `UltraStep` lemma generation, and `lease_core` (next change:
  `add-ultrastate-rust-core-gen`).
- `--core` gate, `core.receipt.md`, and `conformance/refused/rust.txt` (third change:
  `add-rocq-core-gate-and-receipt`).
- Covering search gate, `cluster.receipt.md`, `conformance/refused/cluster.txt`, and `states/` comparison (Stage 3).

## Capabilities

### Modified Capabilities

- `rocq_generation`: adds `Next_same`, `<Property>_same`, `<Property>_explored`, `StateXOK` (including
  no-`invariant` `proof.txt`), and optional `stillX` / `stillX_ok`.
- `rocq_translation`: ties generated `StateXOK` to `TypeOK_v (den sx)` by `reflexivity` when `out/inv/TypeOK_*.v`
  exists, omits that tie in translation-only mode (no `invariant`), and probes `Next_same`, `<Property>_same`, and
  `<Property>_explored` in the gate's equivalence probe.
- `rocq_proof_gate`: adds the isolated `executable` claim for hand-written `Exec.v` with a Rocq-printed `State` probe,
  `--only executable`, and the 4 `hand-<error>` planted errors in `conformance/refused/rocq.txt`.
- `ultrastate_receipts`: records the optional `executable` claim after the theorem in `rocq.receipt.md` and seals
  `Exec.v` by SHA-256.

## Impact

- `crates/ultrastate_rocq`: new submodules under `src/types/exec_file/`, plus `proof_text` / `translation` updates for
  optional `invariant` and `rocq/core.txt` `still computed`, and mirrored tests.
- `crates/ultrastate_receipts`: `ClaimName::Executable`, `RocqSubject::Executable`, Rocq-printed `State` probe and
  isolated executable probe under `src/types/rocq_gate/probe/`, `self_test` updates, and mirrored tests.
- `scripts/rocq-gate.sh`: pass `--only executable` through cleanly (and update usage text).
- `conformance/fixtures/rocq/lease/rocq/Exec.v`, 4 `conformance/fixtures/rocq/hand-*` folders.
- `conformance/refused/rocq.txt`: adding 4 lines intentionally makes existing `rocq.receipt.md` records stale until
  re-proved under the stricter gate.
