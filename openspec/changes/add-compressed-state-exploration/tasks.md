## 1. Covering engine, parallelism, symmetry, and certificate verifier (`ultrastate_sweep`)

- [x] 1.1 Refine `Cover` storage and antichain filtering (D3): store `Control` once without duplicating it in `places`,
  avoid cloning full `M::State` on expansion, keep per-control buckets sorted by descending `rank` to skip impossible
  `covers` checks, and reuse action/scratch buffers.
- [x] 1.2 Implement multi-threaded sharded `CoveringSearch::threads(n)` (D4): shard `controls` by
  `hash(Control) % n` with lock-free per-shard antichains and rank-ordered queues, batched cross-shard queues,
  quiescent termination detection, panic propagation as `SweepError::Panicked`, and `max_states`/`timeout` enforcement.
- [x] 1.3 Compose `Representative` symmetry with `CoveringSearch` (D5): add opt-in symmetry mode canonicalizing
  initial states and successors before `control()`/`covers()`/`properties()`, refuse with fairness or non-`always`
  properties, and document the commutation rules.
- [x] 1.4 Implement independent certificate verification `CoveringReport::verify` (D6): verify initial coverage,
  successor coverage, and `preserved` properties over `report.kept()`, handling symmetry canonicalization when enabled.
- [x] 1.5 Add unit, equivalence, and planted-error tests for D3–D6 (1t vs Nt equivalence, symmetry vs un-symmetrized
  equivalence, panic propagation, bounds, missing initial state, missing successor, violated preserved property, broken
  covering condition, broken symmetry).

## 2. Static covering-eligibility analysis (`ultrastate_tla`)

- [x] 2.1 Implement the eligibility analyzer over `ClusterShape` and the resolved AST (D7): check monotonic `net`,
  `Step` independent of `net`, history updates independent of `net` and invariant under stuttering node steps, and
  per-claim `net`-read classification (`preserved` vs `not_covered`).
- [x] 2.2 Add planted negative tests refusing each violated condition (non-monotonic `net`, `Step` reading `net`,
  history reading `net`, history changing on stuttering step, claim reading `net` moved to `not_covered`).

## 3. Code generation and check-crate `cover` mode (`ultrastate_codegen`)

- [x] 3.1 Emit `MessageSet::is_superset(self, other: Self) -> bool` in generated `message_set.rs` (D8): word-wise
  bitwise check, `no_std`, zero allocation, no panic path, with unit tests.
- [x] 3.2 Emit `impl Covering for <Model>` in generated `model.rs` when `ultrastate_tla` reports the cluster eligible
  (D8); omit it and refuse `cover` mode when ineligible.
- [x] 3.3 Add `CheckMode::Cover` to generated `<name>_check` binaries (D8) with `--threads=<n>`,
  `--verify-certificate`, and `--compare` (full BFS side-by-side check reporting uncovered reachable states,
  unreachable kept states, and verdict parity).
- [x] 3.4 Add codegen tests covering `is_superset`, eligible vs ineligible specs, `--verify-certificate`, and
  `--compare`, including planted errors for wrong `is_superset` and missing history field in `Control`.

## 4. Refusal list, covering records, and scripts (`ultrastate_receipts`, `scripts`)

- [x] 4.1 Add `conformance/refused/covering.txt` (D9) mapping every planted error from tasks 1.5, 2.2, and 3.4; keep
  `conformance/refused/checks.txt` unchanged and add a test pinning the list against the planted tests.
- [x] 4.2 Add `"covered"` exploration record support in `ultrastate_receipts` (D9) reporting `kept`, `visited`,
  `expanded`, `controls`, `depth`, `preserved`, `not_covered`, `threads`, `symmetry`, `certificate`, and SHA-256 of
  `conformance/refused/covering.txt` (never labeling counts as full reachable `"states"`).
- [x] 4.3 Wire covering targets into `scripts/examples.sh`, `scripts/example-explore.py`, and `makefile`; retire
  `scripts/example-cover.py` and update `scripts/tests/`.
- [x] 4.4 Confirm `make check-receipts` keeps all existing full-exploration receipts valid.

## 5. Before/after equivalence & performance table, mutation testing, and finish

- [ ] 5.1 Run the standardized before/after suite (D10) on `election`, `paxos_single`, `paxos_multi`, and `vsr`
  (including `MCVsrClusterViews` and all planted bugs): full BFS (1t & Nt) vs covering (1t & Nt, plus symmetry where
  valid), recording states, kept states, wall time, speedup, peak RSS, certificate verification time, and `--compare`
  equivalence.
- [ ] 5.2 Record the final comparison table and limitations in the change report / docs.
- [ ] 5.3 Run `scripts/mutants.sh` against the antichain logic in `cover.rs`, the certificate verifier,
  `MessageSet::is_superset`, and the eligibility analyzer; close or document every survivor.
- [ ] 5.4 Run `make format && make fix && make build` and targeted tests across `ultrastate_sweep`, `ultrastate_tla`,
  `ultrastate_codegen`, `ultrastate_receipts`, and `scripts/tests/`.
