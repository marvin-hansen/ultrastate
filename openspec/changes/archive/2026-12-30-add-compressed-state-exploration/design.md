## Context

Barnat and Bauch ([*Control Explicit—Data Symbolic Model Checking*](../../notes/1303.7379v1.pdf), 2013) keep control
states explicit and store data sets symbolically so open programs can be checked against full LTL. Because LTL
liveness forbids subset merging—subsuming `S' ⊆ S` can fabricate spurious accepting cycles (§3.2)—that line of work
requires exact set equality (`X == Y`). Its successor SymDIVINE spent most runtime in SMT equivalence queries.

UltraState's generated clusters need a simpler reduction for safety (`always`) invariants
([note](../../notes/2026-12-22-compressed-state-exploration.md)):

- `net` holds every message ever sent as a fixed-size `[u64; W]` bitset (`MessageSet`) and only grows.
- `Step(node, event)` never reads `net`.
- Every remaining example (`election`, `paxos_single`, `paxos_multi`, `vsr`) has history variables independent of
  `net` and safety claims that do not read `net`.

Dropping liveness unlocks subset subsumption (`M ⊆ M'`). Checking `M ⊆ M'` on `MessageSet` takes `W` bitwise
`AND`/`CMP` operations with no solver. On 2026-12-22, a single-threaded prototype measured:

| Model | Full states | Kept states | Fewer | 1t time (full → covering) | Peak RAM (10t full → 1t covering) |
|---|---:|---:|---:|---:|---:|
| `MCVsrCluster` | 18,182,118 | 55,724 | 326× | 36.2 s → 0.7 s | 1.2 GB → 41 MB |
| `MCVsrClusterViews` | 115,291,260 | 390,818 | 295× | not run → 11.7 s | 6.8 GB → 175 MB |
| `MCSynodCluster` | 3,085,868 | 68,500 | 45× | 10.3 s → 0.6 s | — |
| `MCSynodClusterLarger` | 5,152,404 | 111,738 | 46× | 19.1 s → 1.0 s | — |
| `MCParliamentCluster` | 3,058,495 | 1,701,264 | 1.8× | 25.6 s → 15.4 s | — |

In the current codebase:

- `crates/ultrastate_sweep/src/utils/cover.rs` implements single-threaded `CoveringSearch`, storing `M::State` in
  `places` and `M::Control` in `controls`, cloning `M::State` on every pop, and scanning each control's bucket
  linearly (up to 256 maximal networks in `MCVsrClusterViews`, 226 in `MCParliamentCluster`).
- `crates/ultrastate_sweep/src/traits/representative.rs` defines `Representative`, which `CoveringSearch` does not
  yet accept.
- `crates/ultrastate_codegen/src/types/check_crate/check_crate_model.rs` emits `impl Model` without `impl Covering`
  or `CheckMode::Cover`.
- `examples/vsr/out/vsr/src/cluster/message_set.rs` stores `words: [u64; 8]` without `is_superset`.

## Goals / Non-Goals

**Goals:**

- Deliver the covering speedup and memory reduction on VSR, single-decree Paxos, and Multi-Paxos on today's
  TLA+/TLAPS/`gen`/`ultrastate_sweep` stack.
- Close the Multi-Paxos gap by combining sharded multi-threading (D4) with `Representative` symmetry composition (D5).
- Remove `Cover`'s queue, pruning, and concurrency logic from the trusted computing base via an independent certificate
  verifier (D6).
- Keep all committed full-exploration receipts valid via a separate `conformance/refused/covering.txt` (D9).
- Produce a reproducible before/after equivalence and performance table across all four examples (D10).

**Non-Goals:**

- Machine-checked covering proofs in Rocq (deferred to Change 2, D2).
- Changes to TLAPS proofs or full-exploration `receipt` targets.
- Liveness, `sometimes`, `eventually`, or fairness under covering.
- Replacing `edges` agreement checks against `tla-rs` or shortest-path counterexamples.
- Z3/SMT integration in cluster search (D11).

## Decisions

### D1 Trust boundary: what is proved, by construction, checked within bounds, and trusted

| Property or component | Status | How it is established |
|---|---|---|
| Protocol safety at arbitrary cluster size | **Proved** | Existing TLAPS proofs in `examples/*/proof/` (unchanged) |
| Refusal of `sometimes`, `eventually`, and fairness in `CoveringSearch` | **By construction** | Checked before expansion in `CoveringSearch::run` |
| `MessageSet::is_superset` is bitwise reflexive and transitive | **By construction** | Word-wise `(a & b) == b` over `[u64; W]` |
| `CoveringReport::kept()` covers every initial state, every successor, and satisfies every `preserved` claim | **Checked within bounds** | Independent verifier `CoveringReport::verify` (D6) |
| Covering matches full BFS (0 uncovered states, 0 unreachable kept states, identical verdicts and planted bugs) | **Checked within bounds** | `--compare` across small models (D8, D10) |
| Planted invalid certificates and eligibility violations are refused | **Checked within bounds** | Negative tests tracked in `conformance/refused/covering.txt` (D9) |
| `tla-rs` parser/evaluator and `rustc` | **Trusted** | `tla-rs` is compared with TLC by the conformance gate |
| `ultrastate_tla` static covering-eligibility check | **Trusted (until Change 2)** | Mitigated by planted negative tests (D7); replaced by Rocq proofs in Change 2 |
| `CoveringReport::verify` (~50-line verifier) | **Trusted** | Small, single-threaded, side-effect free, unit- and mutation-tested |
| `Representative` symmetry validity | **Trusted per model** | Opt-in only where valid; verified against full BFS without symmetry on small models (D5) |

### D2 Separation from Rocq (Change 1 vs. Change 2)

Change 1 makes no edits to `rocq/`, `crates/ultrastate_rocq`, or `scripts/rocq-gate.sh`. Change 1 relies on
`ultrastate_tla`'s static eligibility check (D7), full-BFS `--compare` on small models, and the independent
certificate verifier (D6). Once Rocq proof generation and Rocq-to-Rust generation stabilize, Change 2 will:

1. Generate per-protocol covering proofs using `rocq/cluster/Covering.v` (`Covers_refl`, `Covers_trans`, `Still_all`,
   `Take_covers`, `Next_covers`, `<Property>_covered`).
2. Run them in `scripts/rocq-gate.sh` with `rocq-axioms.txt` and planted invalid-covering fixtures.
3. Bind `"covered"` records to the accepted Rocq covering proof.

### D3 Low-allocation `Covering` storage and rank-filtered antichains

In `crates/ultrastate_sweep/src/utils/cover.rs`:

- Separate `Control` storage from the variable rest (`Rest`) so `Control` lives once as the map key and is not
  duplicated in `places`. Keep `Covering` ergonomic for callers that already implement `control(&state)` and
  `covers(a, b)` by either adding a split helper or storing `M::State` once by index in an arena and keying `controls`
  by a compact handle/reference that avoids cloning `Control` twice.
- Avoid cloning the full `M::State` in `kept_since`: borrow `&M::State` from the shard's slab during expansion (taking
  an action buffer outside the borrow or copying only the action list).
- Keep each control's bucket sorted by descending `rank` (popcount of `net`). Because `a` cannot cover `b` when
  `rank(a) < rank(b)`, checking whether an existing state covers a new state stops as soon as `rank(existing) <
  rank(new)`. Similarly, pruning states covered by a new state skips entries with `rank(existing) > rank(new)`.
- Reuse `actions: Vec<M::Action>` and per-shard scratch buffers across expansions so the data path avoids repeated heap
  allocations.

### D4 Multi-threaded `CoveringSearch` (`--threads`)

Add `CoveringSearch::threads(n)` (default `1` for deterministic single-thread callers, or `available_parallelism` in
CLI check crates):

- Shard `controls` across `n` worker threads by `hash(Control) % n` (using a fixed-seed `ahash::RandomState`, matching
  `Checker`).
- Each worker exclusively owns its shard's `controls` map, antichains, slab, and rank-ordered frontier. Subsumption
  checks and antichain pruning require **no locks** on the hot path.
- Workers compute successors locally, compute `shard = hash(control(succ)) % n`, keep local successors directly, and
  push cross-shard successors into batched per-destination queues.
- Use quiescent termination detection: stop only when every shard's frontier and incoming queue are empty and no batch
  is in flight.
- Preserve existing guarantees from `Checker` (`crates/ultrastate_sweep/src/utils/run/`):
  - propagate worker panics as `SweepError::Panicked`;
  - enforce `max_states` (sum of shard visits) and `timeout` cleanly;
  - compare controls whole (never by fingerprint alone, so hash collisions cannot drop a state);
  - return identical kept sets and verdicts as the 1-thread run (up to violation path tie-breaking).

### D5 Composing `Representative` symmetry with `CoveringSearch`

Add `CoveringSearch::symmetry(self) -> ...` (or `CoveringSearch::with_symmetry`) for models implementing
`Representative`:

- Canonicalize every initial state and every in-bounds successor with `state.representative()` before computing
  `control(&state)`, `covers`, or checking `preserved` properties.
- Refuse symmetry when the model declares fairness (already refused by `CoveringSearch::run`) or non-`always`
  properties.
- Document the extra soundness condition required when combining both reductions:
  1. `representative()` preserves `covers`: if `b` covers `a`, then `b.representative()` covers `a.representative()`.
  2. `representative()` preserves `preserved` properties: `P(s) <=> P(s.representative())`.
  3. Transitions commute with `representative()` up to covering.
- **Important constraint on real protocols:** full node-permutation symmetry is invalid when constants break symmetry
  between nodes—for example, `Owner(b) = b mod N` in Paxos/Multi-Paxos or `FirstFaulty`/`LastFaulty` and round-robin
  primaries in VSR. Symmetry applies only to truly interchangeable domains (such as decree values in Paxos/Multi-Paxos
  or operation values in VSR, or symmetric election nodes). Symmetry stays **opt-in per model** and is cross-checked
  against full un-symmetrized BFS on small models.

### D6 Independent certificate verifier (`CoveringReport::verify`)

Add `pub fn verify(&self, model: &M) -> Result<(), SweepError>` (or a dedicated `CertificateError` /
`SweepError::InvalidCertificate` variant carrying the exact reason and offending state) over `report.kept()`:

1. Build an index from `control(state)` to kept states in `report.kept()` (comparing controls whole).
2. **Initial coverage:** for every `s0` in `model.init_states()` within boundary, confirm some kept state of equal
   control covers `s0`.
3. **Successor coverage:** for every kept state `s` and every action `a` offered at `s` whose next state `s'` is
   within boundary, confirm some kept state of equal control covers `s'`.
4. **Property preservation:** confirm every property in `self.covered()` holds on every kept state `s` (violated
   properties are already excluded from `self.covered()`).
5. **Boundary, canonicality, and stuttering:** confirm every kept state lies within boundary, satisfies `is_still`,
   and is canonical when symmetry is enabled; refuse models declaring fairness or non-`always` names in `covered()`.

The verifier ignores `Cover`'s frontier, rank order, pruning, and threading. It runs single-threaded (with optional
shard parallelism only if kept sets grow huge; start single-threaded so the verifier stays ~50–70 lines and easy to
audit).

Note on symmetry (D5): when symmetry is enabled, the verifier canonicalizes `s0` and `s'` with `representative()`
before checking coverage, and checks the canonicalization on every kept state.

### D7 Static covering-eligibility check in `ultrastate_tla`

Add an eligibility analyzer in `crates/ultrastate_tla` over `ClusterShape` and the resolved TLA+ AST:

1. **Monotonic `net`:** verify `net` is initialized to `{}` and updated in `Take` solely by `net' = net \cup Range(r.out)`
   (or an equivalent monotonic union).
2. **`Step` independent of `net`:** verify `Step` and all operators it calls do not reference `net`.
3. **History independence and stuttering invariance:** for each history variable `h` in `ClusterShape`:
   - `h'` does not reference `net`;
   - if `h'` is syntactically guaranteed to satisfy `r.node = nodes[p] => h' = h` (e.g., `SynodCluster` and
     `ParliamentCluster`), classify it as `Stuttering::Always`;
   - otherwise, if `h'` does not read `e` or `r.out` (e.g., `VsrCluster`'s `committed`), classify it as
     `Stuttering::Checked`, requiring runtime `Covering::is_still` verification on every kept state;
   - otherwise (reads `e`, `r.out`, or bare `r` without a stuttering guard), **refuse** covering with the offending
     history variable and source location.
   Note: `CoveringEligibility::check` inspects module-level definitions (`&TlaModule`), not `.cfg` overrides.
4. **Per-claim classification:** for each `always` claim, check whether the claim or any operator it calls references
   `net`. Claims that do not reference `net` enter `preserved`; claims that do reference `net` are excluded and listed
   in `not_covered` (never silently assumed preserved).

The analyzer reuses `ultrastate_tla`'s existing AST walk and operator resolution helpers and carries planted negative
tests for every condition.

### D8 Code generation (`MessageSet::is_superset`, `impl Covering`, `CheckMode::Cover`)

In `crates/ultrastate_codegen`:

- **`MessageSet::is_superset(self, other: Self) -> bool`:** emit in `message_set.rs` as:
  `self.words.iter().zip(other.words.iter()).all(|(a, b)| (a & b) == *b)` — pure bitwise comparison, `no_std`, zero
  allocation, no panic path.
- **`impl Covering for <Model>`:** emit in `model.rs` (via `CheckCrate`) when `ultrastate_tla` reports the cluster
  eligible:
  - `type Control`: struct or tuple of `nodes` and all history fields (everything except `net`);
  - `control(&self, state)`: copies those fields;
  - `covers(&self, a, b)`: `a.net().is_superset(b.net())`;
  - `rank(&self, state)`: `state.net().len()`;
  - `preserved(&self)`: the eligible `always` claims from D7.
  If ineligible, omit `impl Covering` and fail cleanly if `cover` mode is requested.
- **`CheckMode::Cover`:** add to generated `<name>_check` binaries:
  - `--threads=<n>` (forwards to `CoveringSearch::threads(n)`);
  - `--verify-certificate` (runs `report.verify(&model)` and exits non-zero on failure);
  - `--compare` (runs full `Checker` and `CoveringSearch` side by side on small models, asserting 0 uncovered
    reachable states, 0 unreachable kept states, and identical violated property names).
  - Existing modes (`alpha`, `obligation_steps`, `steps`, `edges`, `receipt`) stay unchanged.

### D9 Dedicated `conformance/refused/covering.txt` and `"covered"` records

- Create `conformance/refused/covering.txt` listing every planted covering error from:
  - `ultrastate_sweep`: invalid certificates (missing initial state, missing successor, violated preserved property),
    multi-threaded panic propagation, non-coverable property/fairness refusal, broken covering condition caught by
    `--compare`, symmetry breaking covering;
  - `ultrastate_tla`: claim reading `net`, history reading `net`, history changing on stuttering step, `Step` reading
    `net`, non-monotonic `net`;
  - `ultrastate_codegen`: `MessageSet::is_superset` wrong bit test or `impl Covering` missing a history field.
- Leave `conformance/refused/checks.txt` **untouched** so every committed full-exploration receipt stays valid without
  re-running 25+ minute full receipt suites.
- Add `"covered"` exploration records in `ultrastate_receipts` (`<name>.covering.md` or a distinct header/section in
  exploration records):
  - report `kept`, `visited`, `expanded`, `controls`, `depth`, `preserved`, `not_covered`, `threads`, `symmetry`,
    `certificate` (`verified` / `not run`), and SHA-256 of `conformance/refused/covering.txt`;
  - never label `kept` or `visited` as reachable `"states"`;
  - state explicitly what covering does not check (liveness/fairness, `edges` against `tla-rs`, shortest paths).
- Wire covering targets into `scripts/examples.sh`, `scripts/example-explore.py`, and `makefile`; retire
  `scripts/example-cover.py` once `CheckMode::Cover` replaces it.

### D10 Before/after equivalence and performance benchmark

Run on the same machine, in release mode, across all remaining examples and planted bugs:

- `election`: `MCElectionCluster`, `MCElectionClusterBuggy`
- `paxos_single`: `MCSynodCluster`, `MCSynodClusterLarger`, `MCSynodClusterBuggy`
- `paxos_multi`: `MCParliamentCluster`, `MCParliamentClusterBallots`, `MCParliamentClusterBuggy`
- `vsr`: `MCVsrCluster`, `MCVsrClusterLog`, `MCVsrClusterViews`, `MCVsrClusterPaper`, `MCVsrClusterBuggy`

Record one comparison table with:
- Full BFS (1 thread and N threads): reachable states, wall time, peak RSS.
- Covering (1 thread and N threads, plus symmetry where valid): kept states, visited states, expanded states,
  controls, reduction factor, wall time, speedup vs. 1t and Nt full BFS, peak RSS, certificate verification time, and
  `--compare` equivalence result (0 uncovered, 0 unreachable, matching verdicts and planted bugs).

### D11 Why Z3/SMT is excluded from cluster search

Z3/SMT solves single-step questions over wide data domains, not the multi-step network explosion in UltraState's clusters:

1. **Native bitset operations beat solver calls.** Generated `MessageSet` values are fixed-size `[u64; W]` bitsets
   (`[u64; 8]` for VSR). Checking `M ⊆ M'` takes `W` bitwise `AND`/`CMP` instructions in registers—nanoseconds, with no
   encoding or solver overhead and no loss of compression.
2. **Graph search hits known SMT bottlenecks.**
   - *State comparison (SymDIVINE):* explicit-control/symbolic-data search moved most runtime into quantified
     bit-vector equivalence queries asking whether a symbolic state was already seen.
   - *Unrolling depth (Apalache):* bounded SMT unrolling slows sharply past 10–15 steps on consensus protocols, while
     UltraState's models reach depths of 36–59 (`MCParliamentCluster`: 36, `MCVsrCluster`: 41, `MCSynodCluster`: 59).
   - *Spurious counterexamples:* abstractions that drop control–data correlations (such as merging per-control networks
     by union) report unreachable violations that need replay/refinement loops. Exact antichain covering never invents
     unreachable states.
3. **Smaller TCB and no C++ solver dependency.** Translating Rust `step` or TLA+ `Step` into SMT formulas adds a
   translator to the trusted computing base and pulls a C++ solver into `ultrastate_sweep`. Covering executes the
   generated Rust directly and pairs with the ~50-line certificate verifier (D6).
4. **Where Z3/SMT belongs instead.** Outside `CoveringSearch`, SMT fits one-step problems over large domains: TLAPS
   already invokes Z3 for inductive proofs at arbitrary size; future work can test SMT/Kani-style checks on single-step
   `step == Step` equivalence (`obligation_steps`, e.g., `StartPolling` at `154³` combinations or 64-bit Longshore
   timestamps/offsets) and on one-step checks of candidate inductive invariants before proving them.

## Critical Thinking Evaluation (Paul and Elder)

### Elements of Thought

| Element | Finding | Where addressed |
|---|---|---|
| **Purpose** | Speed up exhaustive safety checking of distributed protocol clusters (20×–50× on network-dominated specs) with equivalent safety guarantees, without blocking on unfinished Rocq work. | Proposal *Why*; D2, D10 |
| **Question at issue** | Can monotonic-network covering search replace repeated full-BFS runs for safety invariants on TLA+ clusters while staying provably sound or independently verified? | D1, D6, D7, D10 |
| **Information** | Barnat & Bauch (2013) LTL exact-equality limit; 2026-12-22 prototype counts/timings for VSR, Synod, Multi-Paxos; live inspection of `cover.rs`, `representative.rs`, `message_set.rs`, `check_crate_model.rs`. | *Context*; D3–D9 |
| **Interpretation & inference** | Dropping LTL liveness enables bitset subset inclusion without SMT; sharding by `Control` avoids locking; `Control` duplication and linear scans limit Multi-Paxos; symmetry composes multiplicatively where domains are interchangeable. | D3, D4, D5 |
| **Concepts** | Control/rest split, antichain, covering relation (preorder + simulation), rank (popcount), symmetry canonicalization, independent certificate checking, TCB separation. | D1, D3, D5, D6 |
| **Assumptions** | (1) `net` only grows and `Step` ignores `net`; (2) histories ignore `net` and stuttering; (3) chosen `Representative` commutes with `covers` and preserves claims; (4) `tla-rs` and `rustc` are correct. | D1, D5, D7; *Risks* |
| **Implications & consequences** | Faster iteration and larger reachable bounds for VSR and Paxos; existing full receipts stay valid via `covering.txt`; full BFS remains required for liveness, `edges`, and shortest counterexamples; Rocq proof closure waits for Change 2. | D2, D9, *Non-Goals* |
| **Point of view** | Tool user (wants fast equivalent safety checks and clear receipts), proof engineer (wants a small TCB and clean hand-off to Rocq in Change 2), protocol author (wants invalid specs/symmetries refused clearly). | D1, D2, D5, D6, D9 |

### Intellectual Standards

| Standard | Finding | Where met |
|---|---|---|
| **Clarity** | Cleanly separates Barnat & Bauch CEDS (LTL, equality) from covering search (safety, inclusion), and Change 1 (TLA+/TLAPS) from Change 2 (Rocq). | *Context*; D2 |
| **Accuracy** | Uses exact repo counts (18,182,118; 115,291,260; 3,085,868; 5,152,404; 3,058,495), exact file paths, and exact `MessageSet` representation (`[u64; 8]` for VSR). | *Context*; D8 |
| **Precision** | Exact invariants for D4 (shard ownership, quiescent termination), D5 (commutation rules), D6 (3 certificate checks), D7 (4 eligibility checks), and D9 (separate `covering.txt`). | D4–D9 |
| **Relevance** | Excludes Rocq, SMT/Z3, and unrelated refactors; focuses strictly on performance, equivalence, and receipt safety. | *Non-Goals*; D2 |
| **Depth** | Addresses Multi-Paxos's low network compression (1.8×) via parallelism + symmetry + rank-ordered antichains rather than assuming VSR's 326× generalizes. | *Context*; D3, D4, D5 |
| **Breadth** | Considers single-thread, multi-thread, symmetry, invalid certificates, ineligible specs, planted bugs, receipt churn, and future Rocq integration. | D2–D10 |
| **Logic** | Conclusions follow from the lemma (`M ⊆ M'` preserves `always` safety if `net` is monotonic and unread by `Step`/histories/claims); refuses non-`always` properties and fairness explicitly. | D1, D6, D7 |
| **Fairness** | Explicitly flags where covering loses or does not apply (Multi-Paxos without symmetry/threads, liveness, `edges`, shortest paths, asymmetric node numbering breaking full node symmetry). | D5, *Risks*, *Non-Goals* |

## Risks / Trade-offs

- **Asymmetric node IDs break naive node-permutation symmetry.** Paxos (`Owner(b) = b mod N`) and VSR
  (`FirstFaulty`/`LastFaulty`, round-robin primary) distinguish nodes. Mitigation: keep symmetry opt-in per model and
  document/test which domains are interchangeable (e.g., decrees or operations) against full un-symmetrized BFS.
- **Cross-shard message overhead in multi-threaded covering.** High cross-shard traffic could reduce scaling if
  batches are too small. Mitigation: batch outbound cross-shard successors per destination shard and benchmark 1 vs.
  4 vs. N threads on all four examples (D10).
- **Linear antichain scan at high bucket size `k` (226–256).** Mitigation: sort buckets by descending `rank`
  (popcount) to skip impossible comparisons in `O(1)`; measure remaining scan cost on `MCVsrClusterViews` and
  `MCParliamentCluster` before adding trie/bitmap indices.
- **Certificate verification time/memory on large kept sets.** `MCVsrClusterViews` keeps 390,818 states, so
  single-threaded verification is fast; if a future model keeps tens of millions of states, `--verify-certificate` can
  be run on a sharded index using the same independent checks.
- **Static eligibility check is trusted until Change 2.** A bug in `ultrastate_tla`'s walk could misclassify a spec.
  Mitigation: planted negative tests in `conformance/refused/covering.txt`, mutation testing on the analyzer,
  `--compare` on small models, and replacement by Rocq proofs in Change 2.
- **Generated-file churn.** Adding `MessageSet::is_superset` and `impl Covering` updates generated crates when
  regenerated. Mitigation: keep `conformance/refused/checks.txt` unchanged and regenerate examples deliberately after
  review.

## Migration Plan

1. Refine `CoveringSearch` in `ultrastate_sweep` (D3, D4, D5, D6) with unit tests, full-BFS cross-checks, and planted
   negative tests.
2. Add static covering-eligibility analysis in `ultrastate_tla` (D7) with planted negative tests.
3. Add `MessageSet::is_superset`, `impl Covering`, and `CheckMode::Cover` in `ultrastate_codegen` (D8).
4. Add `conformance/refused/covering.txt` and `"covered"` exploration records in `ultrastate_receipts` (D9); wire
   `scripts/examples.sh` and `makefile`; retire `scripts/example-cover.py`.
5. Run the before/after benchmark and equivalence suite across `election`, `paxos_single`, `paxos_multi`, and `vsr`
   (D10); record the comparison table and verify mutation testing on `cover.rs`, the verifier, and the analyzer.
6. Follow up separately with **Change 2** (Rocq covering proofs via `rocq/cluster/Covering.v`).

## Open Questions

- Should `gen` emit `Representative` automatically for declared interchangeable value sets (e.g., `Decree`, `Op`), or
  should examples provide hand-written `impl Representative` in phase 1 until symmetry soundness checks are added?
- Should `"covered"` records use the file suffix `.covering.md` or `.exploration.md` with a `mode: covered` header?
  (`.covering.md` keeps tooling grep and receipt classification unambiguous.)
