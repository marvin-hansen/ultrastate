All code changes follow `AGENTS.md` (files under ~400 lines, Apache-2.0 headers, static dispatch,
private fields on public types, no `prelude`, mirrored `tests/`).

## 1. `ultrastate_rocq` `Exec.v` additions

- [x] 1.1 Add `crates/ultrastate_rocq/src/types/exec_file/same.rs` emitting `Next_same`,
  `<Property>_same`, and `<Property>_explored`, plus non-bound-index detection that omits
  `<Property>_same`/`<Property>_explored` with an explanatory comment.
- [x] 1.2 Add `crates/ultrastate_rocq/src/types/exec_file/state_ok.rs` emitting `StateXOK` from
  unfolded `TypeOK_v (den sx)` in `State` field order, refusing variables lacking `v \in S` or
  `v \subseteq S` in `TypeOK`; allow `proof.txt` without `invariant` by reading `TypeOK` from the
  TLA+ module and emitting no lemma files.
- [x] 1.3 Add `crates/ultrastate_rocq/src/types/exec_file/still.rs` emitting optional `stillX` and
  `stillX_ok` when `rocq/core.txt` declares `still computed`, refusing single machines and
  undecidable history updates.
- [x] 1.4 Add mirrored unit tests covering `same.rs`, `state_ok.rs`, `still.rs`, non-bound-index
  omission, missing `TypeOK` conjunct refusal, and no-`invariant` `proof.txt`.

## 2. `ultrastate_receipts` probes and `executable` claim

- [x] 2.1 Extend `crates/ultrastate_receipts/src/types/rocq_gate/schedule/schedule_probe.rs` and
  `probe/equivalences.rs`: when `out/inv/TypeOK_*.v` units exist, add them to `probe_needs` for
  `UnitId::Proof("Exec")` and tie `StateXOK sx` by `reflexivity` to their conjunction (omitting
  that tie in translation-only mode where `out/inv/` does not exist); also probe `Next_same`
  unconditionally and `<Property>_same`/`<Property>_explored` for every bound-index property.
- [x] 2.2 Add `probe/printed_state.rs` (running after `Spec.vo` compiles in `BuildFolder`, invoking
  pinned `rocq` via `RocqTool` with `ROCQPATH`/`COQPATH` scrubbed under `Caps` via `Runner`, and
  refusing non-record, parameterized, empty, or unsupported-field `State`) and
  `probe/executable.rs` (isolated 9-statement probe importing neither `Spec` nor `Exec`, with
  `ReachableX` expanded literally and `Print Assumptions` checked against `rocq-axioms.txt`).
- [x] 2.3 Add `ClaimName::Executable` (`members() = {Exec}`, `Exec.v` kept `is_lemma = false`) and
  `RocqSubject::Executable`, wire `--only executable` (exit status follows requested claim alone)
  in `command_gate.rs` and `rocq_gate_prove.rs` / `schedule_probe.rs`, update
  `RocqRecord::proved()` and `RocqProof::compare()` to require `executable` when `rocq/Exec.v`
  exists (marking older records without it `Stale`), record `executable` after the theorem in
  `rocq.receipt.md`, seal `Exec.v` by SHA-256, and leave folders without `Exec.v` unchanged.
- [x] 2.4 Add mirrored unit tests for `printed_state.rs`, `executable.rs`, `StateXOK` tie (with
  and without `invariant`), generated `Next_same`/`<Property>_explored` probing, and
  `RocqSubject::Executable` / `RocqRecord::proved()` / `RocqProof::compare()` (including invalid
  `State` rejections and newly added `Exec.v`).

## 3. Reference fixture, planted errors, and script docs

- [x] 3.1 Commit `conformance/fixtures/rocq/lease/rocq/Exec.v` following rules 1–11 of
  `rocq/README.md` (single machine with `grants : Grant -> Prop` set).
- [x] 3.2 Add the 4 planted-error fixtures under `conformance/fixtures/rocq/`:
  `hand-shadowed-spec`, `hand-same-omits-var`, `hand-weaker-complete`, and `hand-admitted-eventx`.
- [x] 3.3 Register all 4 cases in `conformance/refused/rocq.txt` and
  `crates/ultrastate_receipts/src/types/rocq_gate/self_test/case.rs`; update `scripts/rocq-gate.sh`
  help text for `--only executable` and align `rocq/README.md`'s refusal-list note.

## 4. Verification and mutation testing

- [x] 4.1 Run `cargo test -p ultrastate_rocq -p ultrastate_receipts`,
  `scripts/rocq-gate.sh --self-test`, and
  `scripts/rocq-gate.sh conformance/fixtures/rocq/lease --only executable`.
- [x] 4.2 Verify `scripts/license-headers.py --check`, `make format`, and `make fix`.
- [x] 4.3 Run `scripts/mutants.sh` covering the new non-bound-index detector and `printed_state.rs`
  parser; kill survivors or record verified equivalent mutants in `.cargo/mutants.toml`.
