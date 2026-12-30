# Before Baseline: Full-BFS Exploration

Measured on the unmodified full-BFS (`plain`) check binaries before implementing `add-compressed-state-exploration`.

## Environment

- **Date:** 2026-12-30
- **Commit:** `2eaef5e`
- **CPU:** Apple M3 Max (`arm64`), 16 logical cores
- **Rust:** `rustc 1.101.0 (4fe83d837 2026-12-22)`
- **Build:** `cargo build --release -p election_check -p paxos_single_check -p paxos_multi_check -p vsr_check`
- **Command:** `scripts/bench-covering.sh --mode plain`

## Results

| Example | Mode | Threads | Counts | Wall (s) | Peak RSS (MB) |
|---|---|---:|---|---:|---:|
| `election` | `plain` | 1 | states=16415, depth=15 | 0.006 | 4.0 |
| `election` | `plain` | 16 | states=16415, depth=15 | 0.005 | 4.5 |
| `paxos_single` | `plain` | 1 | states=3085868, depth=58 | 6.460 | 395.2 |
| `paxos_single` | `plain` | 16 | states=3085868, depth=58 | 0.697 | 127.0 |
| `paxos_multi` | `plain` | 1 | states=3058495, depth=35 | 7.909 | 5238.5 |
| `paxos_multi` | `plain` | 16 | states=3058495, depth=35 | 0.823 | 1651.9 |
| `vsr` | `plain` | 1 | states=18182118, depth=40 | 18.561 | 2704.9 |
| `vsr` | `plain` | 16 | states=18182118, depth=40 | 2.402 | 1162.5 |

Wall time is the explorer's reported `seconds` (millisecond precision). Peak RSS is `/usr/bin/time -l` `maximum resident
set size` divided by 1,048,576.

Note: `paxos_single`, `paxos_multi`, and `vsr` are already sub-second to 2.4 s on 16 threads, while `paxos_multi`
consumes 5.2 GB (1t) / 1.7 GB (16t) and `vsr` consumes 2.7 GB (1t) / 1.2 GB (16t). Parallel covering and symmetry
composition are essential so covering improves on 16-thread full BFS rather than only 1-thread full BFS.
