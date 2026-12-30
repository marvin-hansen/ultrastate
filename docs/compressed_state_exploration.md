# Compressed state exploration

UltraState's covering search checks `always` safety invariants on generated distributed-protocol
clusters without enumerating every reachable subset of sent messages. It keeps only maximal message
sets for each control state, verifies that kept set with a small independent certificate checker,
and composes with opt-in domain symmetry.

## Core approach

### State split and covering order

Each cluster state splits into two parts:

- **`Control`:** `nodes` plus all history variables, compared by whole-value equality.
- **`net`:** a fixed-size `[u64; W]` bitset (`MessageSet`) holding every message ever sent, compared
  by subset inclusion.

State `b` covers state `a` when `control(b) == control(a)` and `b.net().is_superset(a.net())`.
Generated `MessageSet::is_superset` checks `(*a & b) == b` word-by-word with no heap allocation,
no panic path, and no solver call.

`CoveringSearch` checks only `always` state invariants and refuses `sometimes`, `eventually`, and
fairness declarations. Dropping liveness makes subset subsumption sound: by contrast, LTL liveness
checking (such as Barnat and Bauch's explicit-control/symbolic-data search) requires exact set
equality because subsuming `S' ⊆ S` can fabricate accepting cycles.

A model implementing [`Covering`](../crates/ultrastate_sweep/src/traits/covering.rs) must satisfy
four conditions:

1. **Order.** Every state covers itself, and if `c` covers `b` and `b` covers `a`, then `c` covers
   `a`.
2. **Step (simulation).** When `b` covers `a` (equal control, within boundary), every in-bounds
   successor `a'` of `a` is covered either by `b` itself or by an in-bounds successor of `b`.
3. **Preserved.** Every property named by `Covering::preserved` that holds in `b` holds in `a`.
4. **Still.** Every stuttering step (leaving the node unchanged and sending only already-present
   messages) leaves all history fields unchanged (`Covering::is_still`).

### Static eligibility analysis

Before code generation emits `impl Covering`, `ClusterShape::read` and
[`CoveringEligibility::check`](../crates/ultrastate_tla/src/types/covering_eligibility/mod.rs)
verify four conditions over the specification's module-level definitions:

1. **Monotonic `net`.** `Init` assigns `net = {}`, `Take` updates `net' = net \cup Range(r.out)`,
   and `Next` never removes messages.
2. **Independent `Step`.** `Step` and every operator it calls never read `net`.
3. **Stuttering-safe histories.** No history update reads `net`. Each history variable classifies as:
   - `Stuttering::Always` when syntactically unchanged under `r.node = nodes[p]` (as in `election`,
     `paxos_single`, and `paxos_multi`);
   - `Stuttering::Checked` when it reads neither the event parameter nor `r.out` (as in `vsr`'s
     `committed`), requiring runtime `Covering::is_still` checks on every kept state;
   - **refused** otherwise.
4. **Per-claim partitioning.** Each requested `always` claim enters `preserved` if neither it nor
   any operator it calls reads `net`, and `not_covered` otherwise.

`CoveringEligibility::check` inspects module-level definitions only, not `.cfg` operator overrides.
Callers loading a configuration must disallow or separately check overrides of `Step`, history
helpers, and claims.

### Rank-ordered antichains and sharded parallelism

Each shard in [`shard.rs`](../crates/ultrastate_sweep/src/utils/cover/shard.rs) owns three data
structures:

- **`places`:** a slab storing kept `M::State` values once (with a free list for pruned slots).
- **`controls`:** a `HashMap` keyed by whole `Control` (fixed-seed `ahash::RandomState`), storing
  slot indices sorted by descending `Covering::rank`. `Control` lives once as the map key, and
  whole-control equality ensures hash collisions never drop a state.
- **`frontier`:** buckets grouped by `rank` (`state.net().len()`). Popping highest rank first
  expands larger message sets early so they prune smaller ones before expansion.

Descending rank order skips impossible subsumption checks in `O(1)`:

- When testing whether an existing state covers a new state, scanning stops as soon as
  `kept.rank < new_rank`.
- When pruning existing states covered by a new state, entries with `kept.rank > new_rank` are
  skipped untouched.

Expansion borrows `&M::State` from `places` without cloning and reuses `actions` and successor
buffers across pops.

With `CoveringSearch::threads(n)`
([`parallel.rs`](../crates/ultrastate_sweep/src/utils/cover/parallel.rs),
[`worker.rs`](../crates/ultrastate_sweep/src/utils/cover/worker.rs)), `std::thread::scope` spawns
`n` workers and shards controls by `hash(control) % n`. Each worker runs subsumption checks and
antichain pruning lock-free on its own shard. Cross-shard successors queue in per-destination
batches (`BATCH_SIZE = 64`), flush periodically every 256 pops (`FLUSH_MASK = 255`), and flush
unconditionally whenever a local frontier drains. Execution enforces `max_states` and `timeout`,
propagates worker panics as `SweepError::Panicked`, and stops only on quiescent termination.

### Opt-in symmetry composition

`CoveringSearch::symmetry` and `CoveringSearch::symmetry_fn` canonicalize every in-bounds initial
state and successor with `Representative::representative` before computing `control`, `covers`, or
properties. Combining symmetry with covering requires four commutation rules:

1. **Order preservation.** If `b` covers `a`, then `rep(b)` covers `rep(a)`.
2. **Property preservation.** For every preserved property `P`, `P(s) <=> P(rep(s))`.
3. **Transition commutation.** Transitions commute with `rep` up to covering.
4. **Canonical idempotence.** `rep(s)` and `rep(rep(s))` share a `control` and mutually cover each
   other.

Symmetry remains opt-in per model because protocol constants often break node-ID symmetry:
`Owner(b) = b mod N` distinguishes nodes in Paxos and Multi-Paxos, and `FirstFaulty`, `LastFaulty`,
and round-robin primaries distinguish nodes in VSR. Apply symmetry only to interchangeable domains
such as decree values, operations, or symmetric election nodes.

### Independent certificate verification, code generation, and trust boundary

[`verify_covering_certificate`](../crates/ultrastate_sweep/src/utils/verify_certificate.rs)
(`CoveringReport::verify`) checks `report.kept()` directly, ignoring frontier order, rank pruning,
sharding, and threading:

1. Refuses models with fairness and rejects unknown or non-`always` names in `covered`.
2. Indexes `kept` by whole `Control`, verifying every kept state lies within boundary, satisfies
   `is_still`, and—when symmetry is enabled—shares a `control` with and mutually covers its own
   `rep(state)`.
3. Verifies every in-bounds initial state (canonicalized when symmetry is enabled) is covered.
4. Verifies every in-bounds successor of every kept state (canonicalized when symmetry is enabled)
   is covered.
5. Verifies every property named in `covered` holds on every kept state.

In [`check_crate_cover.rs`](../crates/ultrastate_codegen/src/types/check_crate/check_crate_cover.rs),
code generation emits `MessageSet::is_superset`, `impl Covering` (when eligible), and
`CheckMode::Cover` (`cover`, `--threads=<n>`, `--verify-certificate`, and `--compare`). `--compare`
runs covering beside full BFS using an independently synthesized `struct TrueControl` and reports
uncovered reachable states, unreachable kept states, and verdict parity.

Covering records (`.covering.md`), validated by
[`crate_receipt_covering.rs`](../crates/ultrastate_receipts/src/types/crate_receipt/crate_receipt_covering.rs),
report `kept`, `visited`, `expanded`, `controls`, `depth`, `preserved`, `not covered`, `threads`,
`symmetry`, `certificate`, and the SHA-256 of
[`conformance/refused/covering.txt`](../conformance/refused/covering.txt). The validator rejects
bare reachable-state labels and requires a `## Not claimed` section.

| Component or property | Status | How established |
|---|---|---|
| Protocol safety at arbitrary cluster size | **Proved** | TLAPS proofs in `examples/*/proof/` |
| Refusal of `sometimes`, `eventually`, and fairness | **By construction** | Checked before expansion in `CoveringSearch::run` |
| `MessageSet::is_superset` reflexivity and transitivity | **By construction** | Word-wise `(*a & b) == b` over `[u64; W]` |
| Initial, successor, and property coverage of `kept()` | **Checked within bounds** | Independent `verify_covering_certificate` |
| Equivalence with full BFS on small models | **Checked within bounds** | `--compare` (`0` uncovered, `0` unreachable, verdict parity) |
| Refusal of planted invalid certificates and specs | **Checked within bounds** | Tests pinned to [`covering.txt`](../conformance/refused/covering.txt) |
| `tla-rs` evaluator and `rustc` | **Trusted** | `tla-rs` cross-checked against TLC by conformance gate |
| `ultrastate_tla` static eligibility check | **Trusted** | Negative and mutation tests |
| `verify_covering_certificate` | **Trusted** | Small single-threaded verifier, unit- and mutation-tested |
| `Representative` symmetry validity | **Trusted per model** | Opt-in; commutation laws are not checked by the verifier |

Covering uses native `[u64; W]` bitsets instead of an SMT solver. Word-wise `AND`/`CMP` runs in
registers in nanoseconds; consensus models reach depths of 35–58, beyond bounded SMT unrolling sweet
spots; exact antichains never invent spurious counterexamples; and avoiding a Rust/TLA+-to-SMT
translator keeps both the trusted computing base and dependency tree small.

### Running covering checks

[`scripts/examples.sh`](../scripts/examples.sh) exposes nine `cover` targets via `make`:
`election`, `election-bug`, `synod`, `synod-larger`, `multi-paxos`, `multi-paxos-ballots`, `vsr`,
`vsr-views`, and `vsr-paper`.

```sh
# Run covering search with certificate verification on an example target
make cover-vsr-views
scripts/examples.sh cover multi-paxos

# Invoke a generated check binary directly with optional full-BFS comparison
target/release/paxos_single_check cover --threads=16 --verify-certificate --compare

# Benchmark full BFS vs covering at 1 thread and all cores
scripts/bench-covering.sh --mode plain
scripts/bench-covering.sh --mode cover --bin-dir target/release
```

## Before and after benchmarks

Measured sequentially on an idle Apple M3 Max (`arm64`, 16 logical cores) with
`rustc 1.101.0 (4fe83d837 2026-12-22)` and release builds. Full obligations ran on all eight
non-bug models (`--obligation_budget=700000000` on `paxos_multi`); the five planted-bug models used
`--skip_obligations`. Wall time is the explorer's reported `seconds` (millisecond precision), and
peak RSS is `/usr/bin/time -l` `maximum resident set size / 1,048,576`.

All 13 models are covering-eligible, emit `impl Covering` (plus `is_still` on all five VSR models),
and passed `certificate: verified` and full `--compare` (`0` uncovered, `0` unreachable, exact
verdict parity).

### Baseline 4 models

| Example | Threads | Full BFS States | Kept States | State Red. | Visited | Controls | Full BFS (s) | Cover (s) | Speedup | Full RSS (MB) | Cover RSS (MB) | RAM Red. | Verify (s) | `--compare` (uncov / unreach) |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| `election` | 1 | 16,415 | 153 | 107.3x | 388 | 153 | 0.006 | 0.000 | >6x | 4.0 | 2.4 | 1.67x | — | — |
| `election` | 16 | 16,415 | 153 | 107.3x | 486 | 153 | 0.005 | 0.001 | 5.0x | 4.5 | 3.0 | 1.50x | 0.000 | 16,415 (0 / 0) |
| `paxos_single` | 1 | 3,085,868 | 68,500 | 45.0x | 256,615 | 67,626 | 6.460 | 0.415 | 15.6x | 395.2 | 35.8 | 11.0x | — | — |
| `paxos_single` | 16 | 3,085,868 | 68,500 | 45.0x | 192,173 | 67,626 | 0.697 | 0.041 | 17.0x | 127.0 | 79.1 | 1.61x | 0.165 | 3,085,868 (0 / 0) |
| `paxos_multi` | 1 | 3,058,495 | 1,701,264 | 1.80x | 2,646,765 | 855,346 | 7.909 | 12.652 | 0.63x | 5,238.5 | 5,487.6 | 0.95x | — | — |
| `paxos_multi` | 16 | 3,058,495 | 1,701,264 | 1.80x | 2,282,307 | 855,346 | 0.823 | 2.259 | 0.36x | 1,651.9 | 12,403.9 | 0.13x | 13.258 | 3,058,495 (0 / 0) |
| `vsr` | 1 | 18,182,118 | 55,724 | 326.3x | 471,852 | 31,957 | 18.561 | 0.395 | 47.0x | 2,704.9 | 27.3 | 99.1x | — | — |
| `vsr` | 16 | 18,182,118 | 55,724 | 326.3x | 200,281 | 31,957 | 2.402 | 0.035 | 68.6x | 1,162.5 | 91.8 | 12.7x | 0.072 | 18,182,118 (0 / 0) |

### Larger 4 models

| Example | Threads | Full BFS States | Kept States | State Red. | Visited | Controls | Full BFS (s) | Cover (s) | Speedup | Full RSS (MB) | Cover RSS (MB) | RAM Red. | Verify (s) | `--compare` (uncov / unreach) |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| `paxos_single_larger` | 1 | 5,152,404 | 111,738 | 46.1x | 429,654 | 109,296 | 12.955 | 0.746 | 17.4x | 750.4 | 44.5 | 16.9x | — | — |
| `paxos_single_larger` | 16 | 5,152,404 | 111,738 | 46.1x | 339,366 | 109,296 | 1.301 | 0.074 | 17.6x | 246.6 | 123.3 | 2.00x | 0.338 | 5,152,404 (0 / 0) |
| `paxos_multi_ballots` | 1 | 12,122,963 | 3,280,560 | 3.70x | 10,685,019 | 1,408,903 | 16.471 | 17.992 | 0.92x | 3,812.2 | 1,882.4 | 2.03x | — | — |
| `paxos_multi_ballots` | 16 | 12,122,963 | 3,280,560 | 3.70x | 6,003,742 | 1,408,903 | 2.044 | 2.189 | 0.93x | 1,401.1 | 4,989.8 | 0.28x | 13.952 | 12,122,963 (0 / 0) |
| `vsr_log` | 1 | 1,381,978 | 122,898 | 11.2x | 225,988 | 66,550 | 1.519 | 0.272 | 5.6x | 434.3 | 94.1 | 4.62x | — | — |
| `vsr_log` | 16 | 1,381,978 | 122,898 | 11.2x | 190,599 | 66,550 | 0.201 | 0.037 | 5.4x | 176.0 | 211.5 | 0.83x | 0.205 | 1,381,978 (0 / 0) |
| `vsr_views` | 1 | 115,291,260† | 390,818 | 295.0x | 5,181,255 | 85,234 | not run | 5.879 | — | not run | 158.4 | — | — | — |
| `vsr_views` | 16 | 115,291,260 | 390,818 | 295.0x | 1,383,514 | 85,234 | 17.519 | 0.283 | 61.9x | 6,642.9 | 526.7 | 12.6x | 0.798 | 115,291,260 (0 / 0) |

† `vsr_views` full state count comes from the 16-thread `plain` and `--compare` runs; 1-thread
`plain` was skipped because 16-thread `plain` already took 17.519 s and 6.6 GB.

### Opt-in symmetry composition

Valid `Representative` automorphisms ran over the generated cluster types:

- `election`: full $S_3$ node-ID permutation on `{0, 1, 2}` across `nodes`, `me`, `vote`,
  `backers`, and `net`.
- `paxos_single_larger` (`MaxDecree = 2`): full $S_3$ decree permutation on `{0, 1, 2}` across
  `nodes`, `votes`, and `net`.
- `paxos_multi_ballots` (`MaxDecree = 2`): $S_2$ swap `(1 <-> 2)` fixing `NoDecree = -1` and
  `OliveDay = 0` across `nodes`, `votes`, and `net`.

| Example | Mode | Threads | Controls | Kept States | Visited | Wall (s) | Peak RSS (MB) | vs Cover (kept) | vs Full BFS (states) | vs Full BFS (16t time / RAM) |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| `election` | cover | 1 | 153 | 153 | 388 | 0.000 | 1.9 | 1.00x | 107.3x | — |
| `election` | cover + sym ($S_3$) | 1 | 34 | 34 | 133 | 0.000 | 1.9 | 4.50x | 482.8x | — |
| `election` | cover | 16 | 153 | 153 | 398 | 0.001 | 2.6 | 1.00x | 107.3x | 5.0x / 1.73x |
| `election` | cover + sym ($S_3$) | 16 | 34 | 34 | 140 | 0.001 | 2.3 | 4.50x | 482.8x | 5.0x / 1.96x |
| `paxos_single_larger` | cover | 1 | 109,296 | 111,738 | 429,654 | 0.690 | 42.4 | 1.00x | 46.1x | — |
| `paxos_single_larger` | cover + sym ($S_3$) | 1 | 34,128 | 34,504 | 129,490 | 0.585 | 23.2 | 3.24x | 149.3x | — |
| `paxos_single_larger` | cover | 16 | 109,296 | 111,738 | 342,749 | 0.066 | 118.4 | 1.00x | 46.1x | 19.7x / 2.08x |
| `paxos_single_larger` | cover + sym ($S_3$) | 16 | 34,128 | 34,504 | 94,786 | 0.044 | 47.9 | 3.24x | 149.3x | **29.6x / 5.15x** |
| `paxos_multi_ballots` | cover | 1 | 1,408,903 | 3,280,560 | 10,685,019 | 17.682 | 1,879.1 | 1.00x | 3.70x | — |
| `paxos_multi_ballots` | cover + sym ($S_2$) | 1 | 708,173 | 1,642,922 | 5,359,511 | 15.193 | 1,072.4 | 2.00x | 7.38x | — |
| `paxos_multi_ballots` | cover | 16 | 1,408,903 | 3,280,560 | 5,660,052 | 2.078 | 4,945.4 | 1.00x | 3.70x | 0.98x / 0.28x |
| `paxos_multi_ballots` | cover + sym ($S_2$) | 16 | 708,173 | 1,642,922 | 3,177,496 | 1.352 | 2,701.2 | 2.00x | 7.38x | **1.51x / 0.52x** |

### Planted bugs (16 threads)

| Model | Full BFS States | Kept States | State Red. | Cover (s) | Verify (s) | Violated Claims | `--compare` (uncov / unreach) |
|---|---:|---:|---:|---:|---:|---|---|
| `election_bug` | 13,865,471 | 110,592 | 125.4x | 0.047 | 0.067 | `OneLeader` | 13,865,471 (0 / 0) |
| `paxos_single_bug` | 25,444,818 | 193,694 | 131.4x | 0.132 | 0.611 | `Consistent` | 25,444,818 (0 / 0) |
| `paxos_multi_bug` | 3,052,727 | 1,612,285 | 1.89x | 2.031 | 11.205 | `Consistent` | 3,052,727 (0 / 0) |
| `vsr_paper` | 60,273,512 | 98,912 | 609.4x | 0.077 | 0.159 | `CommitInLog`, `CommittedAgree`, `CommittedKept`, `CommittedSurvives` | 60,273,512 (0 / 0) |
| `vsr_bug` | 117,409,340 | 77,696 | 1,511.1x | 0.053 | 0.109 | `CommitInLog`, `CommittedAgree`, `CommittedKept`, `CommittedSurvives` | 117,409,340 (0 / 0) |

## Discussion of results

### High-compression protocols

Across all ten network-dominated models (`election`, `paxos_single`, `paxos_single_larger`, `vsr`,
`vsr_log`, `vsr_views`, `election_bug`, `paxos_single_bug`, `vsr_paper`, and `vsr_bug`), covering
cuts kept states by **11.2x to 1,511.1x**. Across the six measured non-bug models:

- **16-thread wall time** drops **5.0x to 68.6x**.
- **1-thread wall time** drops **5.6x to 47.0x** (plus **>6x** on `election`; 1-thread full BFS was
  not run on `vsr_views`).
- **Peak RSS** drops **1.5x to 99.1x**, except on `vsr_log` at 16 threads (`211.5 MB` vs
  `176.0 MB`), where 16-shard antichain structures outweigh an already small BFS visited table.

On `vsr_views`, 115,291,260 reachable states collapse to 390,818 kept states (**295.0x**), cutting
16-thread runtime from `17.519 s` to `0.283 s` (**61.9x**) and peak RSS from `6,642.9 MB` to
`526.7 MB` (**12.6x**). Even single-threaded covering (`5.879 s`, `158.4 MB`) runs **3.0x faster**
and uses **41.9x less RAM** than 16-thread full BFS.

### Why Multi-Paxos trades time and memory without symmetry

`paxos_multi` has 13,380 distinct `Message` values (`words: [u64; 210]`, `1,680` bytes per
`MessageSet`) and achieves only **1.80x** state reduction (`3,058,495` to `1,701,264` kept). Full
BFS stores an 8-byte fingerprint per state in its visited set, whereas covering retains full
`ParliamentCluster` states in per-control antichains. Without high network compression, full-state
storage dominates: at 16 threads, covering uses `12,403.9 MB` vs `1,651.9 MB` and takes `2.259 s`
vs `0.823 s`.

`paxos_multi_ballots` reaches **3.70x** state reduction, enough for 1-thread covering to halve
peak RSS (`1,882.4 MB` vs `3,812.2 MB`, **2.03x**). At 16 threads, per-shard allocation and routing
overhead push RSS back to `4,989.8 MB` vs `1,401.1 MB` at near-parity wall time (`2.189 s` vs
`2.044 s`).

### Multiplicative gain from opt-in symmetry

Symmetry collapses distinct `Control` buckets that subset covering alone cannot merge, so the two
reductions multiply:

- `election` ($S_3$ node IDs): `153` → `34` kept (**4.50x** over covering, **482.8x** vs full BFS).
- `paxos_single_larger` ($S_3$ decrees): `111,738` → `34,504` kept (**3.24x** over covering,
  **149.3x** vs full BFS), delivering **29.6x** speedup and **5.15x** lower RAM than 16-thread full
  BFS.
- `paxos_multi_ballots` ($S_2$ decree swap): `3,280,560` → `1,642,922` kept (**2.00x** over
  covering, **7.38x** vs full BFS), pushing 16-thread wall time past full BFS (`1.352 s` vs
  `2.044 s`, **1.51x**) and cutting 1-thread RAM **3.55x** (`1,072.4 MB` vs `3,812.2 MB`).

### Verification overhead and equivalence

Independent certificate verification finishes in `0.000 s`–`0.798 s` across all ten
high-compression models and `11.2 s`–`14.0 s` across the three `paxos_multi*` models. Every
benchmark model—including all five planted bugs—passed `--compare` with `0` uncovered reachable
states, `0` unreachable kept states, and identical violated claims, keeping queue ordering,
pruning, and concurrency outside the trusted computing base.

### Explicit limitations

Covering search does not establish:

- **Liveness or fairness:** `sometimes`, `eventually`, and fairness constraints are refused by both
  `CoveringSearch` and `verify_covering_certificate`.
- **`edges` parity against `tla-rs`:** covering does not compare successor sets against `tla-rs`.
- **Shortest counterexamples:** a reported violation trail replays from an initial state, but need
  not have minimal length.
- **Claims reading `net`:** such claims appear under `not covered` and are skipped.
- **Full reachable state counts:** `kept` and `visited` count covering states, never full
  reachability.
- **Symmetry commutation laws:** `verify_covering_certificate` checks only that each kept state
  shares a `control` with and mutually covers its own `rep(state)`.
- **Machine-checked covering proofs:** covering eligibility relies on `ultrastate_tla`'s static
  check and runtime `is_still` checks rather than Rocq proofs.

### When to use covering vs full BFS

| Workload | Recommended mode |
|---|---|
| `always` safety invariants on network-dominated specs (e.g., VSR, single-decree Paxos, election) | `cover --verify-certificate` |
| Low-compression specs with interchangeable value domains (e.g., `paxos_multi_ballots`) | `cover --verify-certificate` with validated opt-in `Representative` symmetry |
| Liveness, fairness, `edges` parity, `net`-reading claims, shortest trails, or full state counts | Full BFS (`plain`, `edges`, `receipt`) |
| Validating a new spec or symmetry function on a small bound | `cover --verify-certificate --compare` |
