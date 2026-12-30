# After Results: Compressed State Exploration (Covering Search)

Measured after implementing `add-compressed-state-exploration` (Change 1: TLA+/TLAPS/`gen`/`ultrastate_sweep` stack).
Compare against the unmodified full-BFS baseline in [`baseline.md`](baseline.md).

## Environment

- **Date:** 2026-12-30
- **Base commit for After code:** `d7a591c` (plus `--obligation-budget` in `scripts/example-explore.py` /
  `scripts/examples.sh`, `--bin-dir` in `scripts/bench-covering.sh`, and `.cargo/mutants.toml` updates)
- **CPU:** Apple M3 Max (`arm64`), 16 logical cores
- **Rust:** `rustc 1.101.0 (4fe83d837 2026-12-22)`
- **Generation:** `target/release/gen --multiple_out_files --check_crate` into `target/tmp/bench-covering/`
  (full obligations enabled on all 8 non-bug models, with `--obligation_budget=700000000` on `paxos_multi`;
  `--skip_obligations` on the 5 planted-bug models). All 13 models are covering-eligible and emit `impl Covering`
  (plus `is_still` on all 5 VSR models).
- **Timing & RSS:** Reported explorer `seconds` (millisecond precision) and `/usr/bin/time -l`
  `maximum resident set size / 1,048,576` (MB), measured sequentially on an idle machine.

---

## 1. Baseline 4: Full BFS (`baseline.md`) vs Covering Search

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

All 4 baseline models reported `ended: complete`, `certificate: verified`, `not covered: none`, `violated: none`, and
exact verdict parity (`verdict: pass`) with `baseline.md`.

---

## 2. Larger 4 Models

Measured with `target/tmp/bench-covering/target/release/<name>_check` (`plain` run with `--config=<cfg>` because no
`config.path` sits above `target/tmp/bench-covering/`).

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

† `vsr_views` full state count taken from the 16-thread `plain` and `--compare` runs (1-thread `plain` was skipped
because 16-thread `plain` already took 17.519 s and 6.6 GB). Notice that 1-thread covering (`5.879 s`, `158.4 MB`)
is already **3.0x faster** and uses **41.9x less RAM** than 16-thread full BFS on `vsr_views`.

All 4 larger models reported `ended: complete`, `certificate: verified`, `not covered: none`, `violated: none`, and
`verdict: pass`.

---

## 3. Opt-In Symmetry Composition (D5)

Measured with a standalone scratch binary (`target/tmp/bench-covering/sym_bench/`) using valid `Representative`
automorphisms over the exact generated cluster types (with a scratch-only `from_parts` constructor added solely inside
`target/tmp/bench-covering/`):

- `election`: full $S_3$ node-ID permutation on `{0, 1, 2}` across `nodes`, `me`, `vote`, `backers`, and `net`.
- `paxos_single_larger` (`MaxDecree = 2`): full $S_3$ decree permutation on `{0, 1, 2}` across `nodes`, `votes`, and `net`.
- `paxos_multi_ballots` (`MaxDecree = 2`): $S_2$ important-decree swap `(1 <-> 2)` keeping `NoDecree = -1` and
  `OliveDay = 0` fixed across `nodes`, `votes`, and `net`.

Every symmetry run passed `sym_report.verify(&model)` and bidirectional coverage/verdict equivalence against
un-symmetrized covering (every `rep(plain_kept)` is covered by a `sym_kept` state, every `sym_kept` is canonical and
covered by a `plain_kept` state, identical `covered`/`not_covered`/`violations`).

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

With $S_2$ important-decree symmetry, `paxos_multi_ballots` crosses over to **1.51x faster than 16-thread full BFS**
(`1.352 s` vs `2.044 s`) and **3.55x less RAM at 1 thread** (`1,072.4 MB` vs `3,812.2 MB`).

---

## 4. Planted Bugs (All 5 Models, 16 Threads)

Every planted-bug run completed (`ended: complete`), caught its expected violation(s), passed independent certificate
verification, and matched full BFS with `0` uncovered and `0` unreachable states.

| Model | Full BFS States | Kept States | State Red. | Cover (s) | Verify (s) | Violated Claims | `--compare` (uncov / unreach) |
|---|---:|---:|---:|---:|---:|---|---|
| `election_bug` | 13,865,471 | 110,592 | 125.4x | 0.047 | 0.067 | `OneLeader` | 13,865,471 (0 / 0) |
| `paxos_single_bug` | 25,444,818 | 193,694 | 131.4x | 0.132 | 0.611 | `Consistent` | 25,444,818 (0 / 0) |
| `paxos_multi_bug` | 3,052,727 | 1,612,285 | 1.89x | 2.031 | 11.205 | `Consistent` | 3,052,727 (0 / 0) |
| `vsr_paper` | 60,273,512 | 98,912 | 609.4x | 0.077 | 0.159 | `CommitInLog`, `CommittedAgree`, `CommittedKept`, `CommittedSurvives` | 60,273,512 (0 / 0) |
| `vsr_bug` | 117,409,340 | 77,696 | 1,511.1x | 0.053 | 0.109 | `CommitInLog`, `CommittedAgree`, `CommittedKept`, `CommittedSurvives` | 117,409,340 (0 / 0) |

---

## 5. Analysis: Where Covering Wins vs Trades Memory

- **High-compression protocols (`election`, `paxos_single`, `paxos_single_larger`, `vsr`, `vsr_log`, `vsr_views`,
  `election_bug`, `paxos_single_bug`, `vsr_paper`, `vsr_bug`):** Covering collapses `net` message-set blowup by
  **11.2x to 1,511.1x** fewer kept states across all 10 models (Section 4 measures state reduction only for the 4
  planted-bug models). Across the 6 measured non-bug high-compression models, covering delivers **5.0x to 68.6x**
  wall-clock speedups at 16 threads and **5.6x to 47.0x** at 1 thread (plus **>6x** on `election`; 1-thread full BFS
  was skipped on `vsr_views`), with **1.5x to 99.1x** lower peak RSS (except `vsr_log` at 16 threads, where 16-shard
  antichain overhead slightly exceeds the already-tiny 176.0 MB BFS table).
- **Low-compression / large-`MessageSet` models (`paxos_multi`, `paxos_multi_ballots`):** `paxos_multi` has 13,380
  distinct `Message` values (`210 × u64 = 1,680` bytes per `MessageSet` word array, holding 13,380 bits). Full BFS
  stores only an 8-byte fingerprint per state in its visited table, whereas covering retains full `ParliamentCluster`
  states in per-control antichains. At 1.80x state compression (`paxos_multi`), covering takes more memory and time
  than fingerprint BFS (`12.4 GB` vs `1.65 GB` at 16 threads). Adding valid domain symmetry (`paxos_multi_ballots` with
  $S_2$) cuts both `controls` and `kept` in half and pushes 16-thread wall time past full BFS (`1.352 s` vs `2.044 s`).
- **Independent verification overhead:** Certificate verification takes `0.000 s`–`0.798 s` across all high-compression
  models (and `11.2 s`–`14.0 s` on `paxos_multi*`), confirming that pruning, sharding, and concurrency remain outside the
  trusted computing base.

---

## 6. Mutation Testing Summary (Task 5.3)

| Crate / Scope | Mutants Tested | Caught | Unviable | Timeouts | Missed | Notes |
|---|---:|---:|---:|---:|---:|---|
| `ultrastate_sweep` (`utils/cover/`, `verify_certificate`, `covering_report`, `covering_search`) | 171 | 145 | 23 | 0 | 3 (equiv.) | 3 `worker.rs` flush/batch cadence heuristics (`FLUSH_MASK` at line 83, `BATCH_SIZE` at line 148) added to `.cargo/mutants.toml`, verified 1-to-1 via `comm -13`. |
| `ultrastate_receipts` (`crate_receipt`, `model_sources`) | 133 | 116 | 16 | 0 | 0 in scope | 1 missed mutant in pre-existing `rocq_gate/self_test/case.rs:114:13` (matched incidentally by `--re`, left untouched). |
| `ultrastate_codegen` (`bitset_code`) | 2 | 2 | 0 | 0 | 0 | Tested with `--copy-vcs true`. Emitted `MessageSet::is_superset` sits inside a string literal (0 Rust-AST mutants); verified end-to-end by `tinybadsuper`, `vsr_superset_driver`, and `PanicCheck`. |
| `ultrastate_tla` (`covering_eligibility/*.rs`) | 105 | 74 | 29 | 0 | 2 | 72 caught in the initial 105-mutant run plus both `covering_stutter.rs` survivors (`matching_projection`, `is_result_node`) killed and verified in the 14-mutant recheck. 2 `covering_walk.rs:218:89` (`Scope::Instance` `d + 1` → `d - 1` / `d * 1`) survivors remain after two targeted test attempts (`Op` with `\E x, y` and `Op(a, b)` inside `LET TB == INSTANCE TwoBoundInner`); `WITH` substitutions are already walked in `self.scope` before `self.definition`, and `ultrastate_tla` is outside `.cargo/mutants.toml`. |

---

## 7. Explicit Covering Limitations

Covering search is **sound for `always` state invariants that do not read `net`**, under the static eligibility
conditions enforced by `ultrastate_tla` and runtime stuttering checks (`is_still`). It does **not** claim:

- **Liveness or fairness properties:** `sometimes`, `eventually`, and `fairness` constraints are refused by
  `CoveringSearch` and `verify_covering_certificate`.
- **Full `edges` agreement against `tla-rs`:** covering does not compare successor sets against `tla-rs`.
- **Shortest counterexamples:** a violation trail replays faithfully from an initial state, but is not guaranteed to be
  minimal-length.
- **Claims reading `net`:** such claims are reported under `not covered` and are not verified by covering.
- **Full reachable state counts:** `kept` and `visited` are covering counts, never full reachability counts.
- **Unchecked symmetry:** `Representative` symmetry is opt-in and caller-supplied; it requires the automorphism to
  commute with `init`, `next`, `control`, `covers`, and every checked property (at runtime, `CoveringReport::verify`
  checks only that each kept state has the same `control` as and mutually covers its own `rep(state)`, not the
  commutation laws).
- **Rocq machine-checked covering proofs:** deferred to Change 2.
