## Why

Full explicit-state exploration grows rapidly with network interleavings. On Viewstamped Replication, `MCVsrCluster`
reaches 18,182,118 states (36.2 s, 1.2 GB with 10-thread fingerprints) and `MCVsrClusterViews` reaches 115,291,260
states (6.8 GB). Larger bounds—such as production VSR with epochs, checkpoints, rolling updates, and multi-crash
recovery—push full exploration past practical push and nightly budgets.

Monotonic-network covering search ([notes](../../notes/2026-12-22-compressed-state-exploration.md)) removes this
bottleneck for safety (`always`) invariants. Because `net` only grows and `Step` never reads `net`, a state whose
network is a superset of another's with identical control state covers the smaller state. Checking subset inclusion on
a bitset requires a few CPU instructions and no SMT solver.

The existing `CoveringSearch` in `ultrastate_sweep` runs on one thread, duplicates control data, scans antichains
linearly, ignores `Representative` symmetry, and has no independent certificate verifier. Neither `ultrastate_tla` nor
`ultrastate_codegen` (`gen`) checks eligibility or emits `impl Covering` and a `cover` check mode. Every remaining
protocol in `examples/` (`election`, `paxos_single`, `paxos_multi`, `vsr`) has histories independent of `net`.

**Separation from Rocq.** Rocq proof generation remains in progress; TLA+, TLAPS, `gen`, and `ultrastate_sweep` work
today. This change delivers compressed state exploration on the TLA+/TLAPS stack alone. Machine-checked covering proofs
in Rocq (`rocq/cluster/Covering.v`, `ultrastate_rocq`, `scripts/rocq-gate.sh`) follow as a separate second change.

## What Changes

- **Parallel, symmetry-aware, low-allocation `CoveringSearch`** in `ultrastate_sweep`:
  - shard controls across worker threads (`CoveringSearch::threads(n)`) with per-shard antichains and rank-ordered
    queues;
  - store `Control` once without cloning full states on every expansion, filter antichains by `rank` (popcount), and
    reuse scratch buffers;
  - compose with `Representative` symmetry (`CoveringSearch::symmetry()`) so symmetry reduces `Control` while covering
    reduces `net`.
- **Independent certificate verifier** (`CoveringReport::verify`) in `ultrastate_sweep`: checks over `report.kept()`
  that every in-bounds initial state is covered, every in-bounds successor of every kept state is covered, and every
  preserved property holds on every kept state.
- **Static covering-eligibility analysis** in `ultrastate_tla`: verifies that `net` only grows, `Step` never reads
  `net`, history updates never read `net` and stay unchanged on stuttering steps, and classifies each `always` claim
  by whether it reads `net`.
- **Code generation** in `ultrastate_codegen` (`gen`): emits `MessageSet::is_superset` (`no_std`, zero allocation),
  `impl Covering for <Model>`, and `CheckMode::Cover` with `--threads`, `--verify-certificate`, and `--compare`
  against full BFS.
- **Dedicated refusal list and covering records**: adds `conformance/refused/covering.txt` (leaving
  `conformance/refused/checks.txt` and all committed full-exploration receipts valid), adds `"covered"` exploration
  records in `ultrastate_receipts`, wires covering targets into `scripts/examples.sh` and
  `scripts/example-explore.py`, and retires the legacy `scripts/example-cover.py`.
- **Before/after equivalence and performance table**: measures full BFS (1 and N threads) against covering search (1
  and N threads, plus symmetry where valid) across `election`, `paxos_single`, `paxos_multi`, and `vsr`, including
  planted bugs.

Not in this change:

- Rocq machine-checked covering proofs (`rocq/cluster/Covering.v`, `crates/ultrastate_rocq`, `scripts/rocq-gate.sh` —
  deferred to Change 2);
- changes to TLAPS proofs or existing full-exploration receipts;
- Z3/SMT integration;
- replacing full exploration for liveness/fairness, `edges` checks against `tla-rs`, or shortest counterexamples.

## Capabilities

### New Capabilities

- `covering_eligibility`: static checks in `ultrastate_tla` establishing monotonic `net`, `Step` and history
  independence from `net`, stuttering invariance, and per-claim `preserved` classification.
- `covering_certificates`: independent verification of `CoveringReport::kept()` and planted invalid-certificate
  refusals.

### Modified Capabilities

- `ultrastate_sweep`: adds multi-threaded sharded `CoveringSearch`, rank-filtered low-allocation antichains,
  `Representative` symmetry composition, and `CoveringReport::verify`.
- `tla_generator`: emits `MessageSet::is_superset`, `impl Covering`, and `CheckMode::Cover` (`--threads`,
  `--verify-certificate`, `--compare`).
- `ultrastate_receipts`: adds `"covered"` exploration records backed by `conformance/refused/covering.txt` without
  changing `checks.txt` or invalidating existing full receipts.

## Impact

- `crates/ultrastate_sweep`: `Covering`, `CoveringSearch`, `CoveringReport`, sharded parallel runner, symmetry
  composition, certificate verifier, and tests.
- `crates/ultrastate_tla`: static covering-eligibility analyzer and planted negative tests.
- `crates/ultrastate_codegen`: `MessageSet::is_superset`, `impl Covering`, `CheckMode::Cover`, and tests.
- `crates/ultrastate_receipts`: `"covered"` exploration record schema and `conformance/refused/covering.txt`.
- `conformance/refused/covering.txt`: new refusal list, separate from `conformance/refused/checks.txt`.
- `scripts/examples.sh`, `scripts/example-explore.py`, `scripts/example-cover.py` (retired), `makefile`, and
  `examples/` (when regenerated for covering checks).
- Untouched: `rocq/`, `crates/ultrastate_rocq`, `scripts/rocq-gate.sh`, TLAPS proofs, and
  `conformance/refused/checks.txt`.
