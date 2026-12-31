## Context

`rocq/README.md` specifies two halves of `Exec.v`:

1. **Generated `Exec.v`** (`crates/ultrastate_rocq/src/types/exec_file/`) for TLA+-translated specifications. Today it
   already emits `StateX`, `den`, `Same`, `initX`, `EventX`/`local_events`, `takeX`, `nextX`, `Node_eqb`/`NodeEq_ok`,
   `Message_eqb`/`Message_eqb_ok`, `init_ok`, `next_sound`, `next_complete`, `<Property>X`, `<Property>_ok`, and
   `AssumptionsX`/`Assumptions_ok`. It still lacks `Next_same`, `<Property>_same`, `<Property>_explored`, `StateXOK`,
   translation-only `proof.txt` support (without `invariant`), and optional `stillX`/`stillX_ok`.
2. **Hand-written `Exec.v`** (`source rocq` folders such as `conformance/fixtures/rocq/lease`) checked by `RocqGate`
   as one `executable` claim (`--only executable`). Today `RocqGate` has `ClaimName::{Comparison, Lemma, Theorem}`,
   reads `Spec.v` via regex-like text slicing (`probe/spec_text.rs`), and ignores `rocq/Exec.v` on `source rocq`
   folders.

`rocq/README.md` places the 4 `hand-<error>` planted-error cases in `conformance/refused/cluster.txt`, but
`cluster.txt` does not exist yet and `RocqGate` seals `rocq.receipt.md` using `conformance/refused/rocq.txt`. Listing
those 4 cases in `rocq.txt` keeps the refusal-list invariant of `AGENTS.md` exact: any weakening of the executable
claim check invalidates every `rocq.receipt.md` written by the weaker gate.

## Goals / Non-Goals

**Goals:**

- Emit `Next_same`, `<Property>_same`, `<Property>_explored` (with the non-bound-index omission rule), `StateXOK`, and
  optional `stillX`/`stillX_ok` in `ultrastate_rocq`.
- Tie generated `StateXOK` to `TypeOK_v (den sx)` by `reflexivity` when `out/inv/TypeOK_*.v` exists (adding those
  units to `probe_needs`), and omit the tie explicitly in translation-only mode where `proof.txt` omits `invariant`.
- Probe generated `Next_same` unconditionally and `<Property>_same` / `<Property>_explored` for every bound-index
  property in `probe/equivalences.rs`.
- Probe `Proof.Spec.State` after `Spec.vo` compiles via `RocqTool` (scrubbing `ROCQPATH`/`COQPATH`) under `Caps` via
  `Runner` (never regex-parsing `Spec.v`), and check hand-written `Exec.v` via an isolated 9-statement probe importing
  neither `Spec` nor `Exec`.
- Add `ClaimName::Executable`, `RocqSubject::Executable`, and `--only executable`, making `executable` required when
  `rocq/Exec.v` exists and keeping `Exec.v` optional for `source rocq` folders.
- Commit `conformance/fixtures/rocq/lease/rocq/Exec.v` and 4 `hand-<error>` planted-error fixtures listed in
  `conformance/refused/rocq.txt`.

**Non-Goals:**

- Generating Rust cores or `UltraStep` lemma files (handled in `add-ultrastate-rust-core-gen`).
- Implementing `--core`, `core.receipt.md`, or `conformance/refused/rust.txt` (handled in
  `add-rocq-core-gate-and-receipt`).
- Checking rules 6–10 of hand-written `Exec.v` structurally (as documented in `rocq/README.md`, the gate enforces rules
  2, 4, and 5 through its statements; rules 6–10 guide authors and are not separately gated).
- Enforcing `NodeEq`, `Message_eqb`, or `AssumptionsX` on hand-written `Exec.v`.

## Decisions

### D1. `ultrastate_rocq` `Exec.v` module split

Add cohesive submodules under `crates/ultrastate_rocq/src/types/exec_file/` (keeping each file under ~400 lines,
private fields on public types, Apache-2.0 headers):

- `same.rs`: emits `Next_same`, `<Property>_same`, and `<Property>_explored`. Walks each property AST for state
  function indexing (`nodes[expr]` or equivalent state-map lookup) whose index is not a variable bound in the property;
  when found, omits `<Property>_same` and `<Property>_explored` and writes a comment explaining why (`Same` compares
  only cluster members, so an unbound index may lie outside them).
- `state_ok.rs`: emits `StateXOK (sx : StateX) : Prop` as one conjunction of unfolded `TypeOK_v (den sx)` in `State`
  field order (`NodeOK` for nodes, `MessageOK` for network messages, element bounds and sequence length for histories).
  Refuses any state variable without a `v \in S` or `v \subseteq S` conjunct in `TypeOK`. When `proof.txt` omits
  `invariant`, reads `TypeOK` directly from the TLA+ module so translation-only runs still emit `Spec.v`, `Exec.v` with
  `StateXOK`, and comparison cases (no lemmas, no theorem).
- `still.rs`: when `rocq/core.txt` is present and contains `still computed`, emits `stillX` (deciding whether every
  offered event that leaves the node unchanged and sends no message lacking from the network leaves every history
  variable unchanged) and `stillX_ok`. Refuses `still computed` on a single machine and refuses any history variable
  whose update expression cannot be decided.

### D2. Tying generated `StateXOK` to `TypeOK` and probing simulation theorems in `probe/equivalences.rs`

Extend `crates/ultrastate_receipts/src/types/rocq_gate/schedule/schedule_probe.rs` and `probe/equivalences.rs`:

- When `proof.txt` declares an `invariant` (so `out/inv/TypeOK_*.v` units exist), add those `TypeOK_*` units to
  `probe_needs` for `UnitId::Proof("Exec")` and state that `StateXOK sx` equals the conjunction of `TypeOK_v (den sx)`
  in `State` order, proved by `reflexivity`. Any narrowed or widened domain in `Exec.v` fails compilation of the gate's
  probe.
- When `proof.txt` omits `invariant` (translation-only mode), `out/inv/` is not generated and `Spec.v` defines no
  `TypeOK_v`, so `equivalences.rs` omits the `TypeOK_v` reflexivity tie (the comparison cases and `init_ok` /
  `next_sound` / `next_complete` / `<Property>_ok` still run).
- Also probe `Proof.Exec.Next_same` unconditionally and `Proof.Exec.<Property>_same` /
  `Proof.Exec.<Property>_explored` for every property in `proof.txt` that `Exec.v` does not skip due to non-bound
  indexing, so a broken or tampered generated `Exec.v` cannot slip past `RocqGate`.

### D3. Rocq-printed `State` probe and isolated 9-statement probe for hand-written `Exec.v`

Add two small helpers under `crates/ultrastate_receipts/src/types/rocq_gate/probe/`:

- `printed_state.rs`: runs **only after `Spec.vo` compiles** inside `BuildFolder`, invoking pinned `rocq` through
  `RocqTool` (which scrubs `ROCQPATH`/`COQPATH`) and executing under `Caps` via `Runner` (never reading `Spec.v` source
  text with regexes) to print `Proof.Spec.State` with full qualification, large width, and large depth. Parses the
  printed record definition and refuses:
  - a `State` that is not a `Record`;
  - a `State` with parameters;
  - a `State` with zero fields;
  - a field whose type is neither a plain value nor a set `T -> Prop` (for example, `Z -> Node`).
- `executable.rs`: generates a probe file that imports **neither** `Spec` nor `Exec` (only `Stdlib.List`,
  `UltraState.Finite`, and `UltraState.Cluster`), referencing every specification and executable symbol by full name
  (`Proof.Spec.*`, `Proof.Exec.*`) so shadowing inside `Exec.v` cannot change any statement's meaning. For every
  `C : Proof.Spec.Constants`, it states and proves the 9 obligations from `rocq/README.md`:
  1. `Init (den initX) /\ forall st, Init st -> Same st (den initX)` (`Proof.Exec.init_ok`)
  2. `forall sx y, List.In y (nextX sx) -> Next (den sx) (den y)` (`Proof.Exec.next_sound`)
  3. `forall sx st, Next (den sx) st -> exists y, List.In y (nextX sx) /\ Same st (den y)` (`Proof.Exec.next_complete`)
  4. `forall sx, decides (<Property> (den sx)) (<Property>X sx)` (`Proof.Exec.<Property>_ok`, per property in
     `proof.txt`)
  5. `den` equation per field (`<v> (den sx) = <v>X sx` for value; `<v> (den sx) y <-> List.In y (<v>X sx)` for set),
     by computation (`reflexivity`)
  6. `Same` projection per field (`Same a b -> <v> a = <v> b` for value; `Same a b -> forall y, <v> a y <-> <v> b y`
     for set), from the conjunct of `Same`
  7. `Same a b -> Next a a' -> exists b', Next b b' /\ Same a' b'` (`Proof.Exec.Next_same`)
  8. `Same a b -> <Property> a -> <Property> b` (`Proof.Exec.<Property>_same`, per property)
  9. `(forall sx, Reachable (fun x => x = initX) (fun x y => List.In y (nextX x)) sx -> <Property>X sx = true) ->
     forall st, Reachable Init Next st -> <Property> st` (`Proof.Exec.<Property>_explored`, per property, with
     `ReachableX` expanded explicitly)

  Prints assumptions via `Print Assumptions` and checks them against `rocq-axioms.txt`. Does not require `NodeEq`,
  `Message_eqb`, or `AssumptionsX`.

### D4. `ClaimName::Executable`, `RocqSubject::Executable`, and `--only executable`

- Add `ClaimName::Executable` (`"executable"`) in `claim.rs`, active only for `source rocq` folders that hold
  `rocq/Exec.v`. `Plan::read` keeps `Exec.v` as `is_lemma = false`, and `ClaimName::Executable::members()` returns
  `{UnitId::Proof("Exec")}`. `--only executable` on a folder without `Exec.v` fails cleanly with `--only: the proof has
  no executable`, and `--only executable` sets exit status from the requested `executable` claim alone (matching
  existing `--only` semantics).
- Add `RocqSubject::Executable { file: String }` in `rocq_subject.rs`, parsed and displayed in `rocq_claim/` after the
  theorem claim.
- Update `RocqRecord::proved()` and `RocqProof::compare()`:
  - When `rocq/Exec.v` exists in a `source rocq` folder, `executable` is a **required** claim of `rocq.receipt.md`: an
    existing record lacking `executable` is reported `Stale`, and `RocqRecord::proved()` requires both `Theorem` and
    `Executable`.
  - Changing `Exec.v` marks only the `executable` claim stale while leaving theorem/lemma claims known if their own
    dependencies did not change.
  - Folders without `Exec.v` require neither `executable` nor `Exec.v`, produce byte-identical `rocq.receipt.md`
    output, and never run the `State` or executable probes.
- Update `scripts/rocq-gate.sh` usage documentation for `--only executable` (argument forwarding already passes `--only`
  through unchanged).

### D5. Reference fixture and 4 planted-error fixtures in `conformance/refused/rocq.txt`

- Commit `conformance/fixtures/rocq/lease/rocq/Exec.v` following rules 1–11 of `rocq/README.md`: single machine with
  `grants : Grant -> Prop` represented as `list Grant`, closed proofs of all required theorems under `Context {C :
  Constants}`.
- Add 4 planted-error fixtures layered over `lease` (matching `self_test`'s existing overlay layout):
  - `hand-shadowed-spec`: `Exec.v` defines its own `Next` without an event and proves theorems against it ->
    `executable refused`.
  - `hand-same-omits-var`: `Same` omits `server` -> `executable refused`.
  - `hand-weaker-complete`: `next_complete` speaks only of listed events -> `executable refused`.
  - `hand-admitted-eventx`: lemma about an incomplete `EventX` is `Admitted` -> `executable open`.
- Register all 4 in `conformance/refused/rocq.txt` and `CASES` in `self_test/case.rs`, and add unit/integration tests
  for the invalid `State` rejections (non-record, parameterized, empty, unsupported field type).
- Keep `conformance/refused/cluster.txt` uncreated until Stage 3's `cluster.receipt.md`.

### D6. Verification and mutation testing

- Verify `scripts/rocq-gate.sh --self-test` proves `lease` (including `executable`) and refuses all 25 cases in
  `conformance/refused/rocq.txt` (21 existing + 4 new).
- Verify `scripts/rocq-gate.sh conformance/fixtures/rocq/lease --only executable`.
- Run `scripts/mutants.sh` against the newly added non-bound-index detector in `ultrastate_rocq` and the Rocq-printed
  `State` parser in `ultrastate_receipts`; kill survivors with tests or document verified equivalent mutants.

## What is shown, and how

| Statement | How |
|---|---|
| `Next_same`, `<Property>_same`, `<Property>_explored`, and `stillX_ok` hold for all sizes | Proved in Rocq and checked by `RocqGate` against `rocq-axioms.txt` |
| Generated `StateXOK` matches `TypeOK_v (den sx)` exactly (when `invariant` is declared) | Proved by `reflexivity` in the gate's equivalence probe using `out/inv/TypeOK_*.v` added via `probe_needs` (omitted in translation-only mode where `out/inv/` does not exist) |
| Generated `Next_same`, `<Property>_same`, and `<Property>_explored` hold for bound-index properties | Proved in Rocq and probed by `probe/equivalences.rs` against `rocq-axioms.txt` |
| Hand-written `Exec.v` satisfies all 9 statements about `Proof.Spec.*`, not shadowed names | Proved in Rocq inside an isolated probe importing neither `Spec` nor `Exec` |
| `Proof.Spec.State` fields are read accurately without raw source parsing | Printed directly by pinned `rocq` (`rocq-version`) via `RocqTool` under `Caps` after `Spec.vo` compiles; malformed shapes refused |
| Planted shadowing, omission, weakening, and admission errors fail | Checked by `gate --self-test` against `conformance/refused/rocq.txt` |
| Hand-written `Exec.v` follows rules 6–10 (`StateXOK`, `EventX`, `takeX`, `<Property>X` syntax) | Not checked by the gate; rules 2, 4, and 5 are enforced through the probe's statements |
| `rocq`, the probe builder, and `ultrastate_rocq`'s AST walker for `StateXOK` | Trusted (`StateXOK` itself is re-checked by `reflexivity` in the gate) |

## Critical review

Evaluated against Paul and Elder's *Miniature Guide to Critical Thinking*:

| Element or standard | Candid assessment / weakness surfaced | Resolution or accepted trade-off |
|---|---|---|
| Precision (`ReachableX`, `State`, & `printed_state` isolation) | Referring to `Proof.Exec.ReachableX` would let a hand-written `Exec.v` define a narrower reachability relation; regex-parsing `Spec.v` breaks on formatting/sections; running `rocq` outside `RocqTool`/`Runner` could leak `ROCQPATH`/`COQPATH` or bypass `Caps` | Probe expands `Reachable (fun x => x = initX) (fun x y => List.In y (nextX x)) sx` literally and runs `printed_state.rs` after `Spec.vo` compiles via `RocqTool` under `Caps` |
| Depth (shadowing, weakening, & generated `Next_same`) | An `Exec.v` that redefines `Next` or proves a weaker `next_complete` compiles cleanly under Rocq on its own; leaving generated `Next_same`/`<Property>_explored` unprobed leaves TLA+-translated `Exec.v` unverified | Isolated probe imports neither `Spec` nor `Exec` using fully qualified `Proof.Spec.*` names; `equivalences.rs` also probes generated `Next_same` and bound-index `<Property>_same`/`<Property>_explored` |
| Accuracy (`StateXOK` tie without `invariant`) | Translation-only mode emits no `out/inv/TypeOK_*.v` and `Spec.v` defines no `TypeOK_v` | Tie `StateXOK` by `reflexivity` only when `out/inv/TypeOK_*.v` exists (added via `probe_needs`); omit that tie explicitly when `proof.txt` omits `invariant` |
| Completeness (rules 1–11 & `proved()` semantics) | `rocq/README.md` lists 11 rules, but the gate does not inspect `StateXOK` or the internal syntax of `EventX`/`takeX`/`<Property>X` for hand-written `Exec.v`; adding `Exec.v` beside an existing `source rocq` `Spec.v` must not leave an old record looking current | Rules 2, 4, and 5 are enforced through probe statements (rules 6–10 are author guidelines); `RocqProof::compare()` marks a record lacking `executable` as `Stale` and `RocqRecord::proved()` requires both `Theorem` and `Executable` when `Exec.v` exists |
| Logic (`rocq.txt` vs `cluster.txt`) | `rocq/README.md` names `conformance/refused/cluster.txt` for the 4 `hand-*` cases, which does not exist and is not hashed by `rocq.receipt.md` | Listed in `conformance/refused/rocq.txt` so `RocqGate` seals them in `rocq.receipt.md` per `AGENTS.md`; `cluster.txt` deferred to Stage 3 |
| Fairness (optional `Exec.v` & receipt churn) | Adding 4 lines to `rocq.txt` makes existing `rocq.receipt.md` records stale; requiring `Exec.v` on every `source rocq` folder would break existing proofs | `Exec.v` stays optional on `source rocq` folders; `rocq.txt` churn is required by `AGENTS.md` whenever `RocqGate` gains checks |
| Intellectual humility (`stillX` scope) | General history updates can contain non-decidable propositions | `stillX` refuses undecidable history updates and single machines explicitly instead of guessing or emitting partial checks |

## Risks / Trade-offs

- **Invalidation of existing `rocq.receipt.md` records:** adding 4 lines to `conformance/refused/rocq.txt` marks
  current Rocq proof records stale until `scripts/rocq-gate.sh` re-runs them. → Expected and required by `AGENTS.md`
  when closing a gate gap.
- **Rocq printing format variance:** `Print Proof.Spec.State.` depends on Rocq `9.3.1` output formatting. → Pinned by
  `rocq-version` and covered by unit/self-test cases for non-record, parameterized, empty, and unsupported fields.
- **Divergence between `rocq/README.md` and `rocq.txt`:** `rocq/README.md` mentions `cluster.txt` for the 4 `hand-*`
  cases. → Update that sentence in `rocq/README.md` during implementation so docs match the repo.
