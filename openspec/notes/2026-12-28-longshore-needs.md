# What Longshore needs from UltraState

A note of 2026-12-28. Longshore is the first application of UltraState. This note asks whether UltraState, as built and
as the open change `add-cluster-from-rocq` leaves it, covers what Longshore needs, and what must change where it does
not. It plans no work in Longshore: that plan is written when `add-cluster-from-rocq` is complete.

Two readers went through Longshore at commit fc5c7329 without building or running it: one through the I/O and runtime
crates (`longshore_common`, `longshore_file`, `longshore_tcp`, `longshore_stream`, `longshore_mailbox`,
`longshore_sim`), one through the protocol crates (`longshore_http_client`, `longshore_s3`, `longshore_tls`,
`longshore_dns`, `longshore_crc`). Their statements carry a file and a line in Longshore; this note repeats the
conclusions and not the places. Checked again for this note: Longshore's dependencies on UltraState and their locked
commit, the limit of `rust_gen` at `i32`, the state of Longshore's pilot change. The sizes of the gaps are estimates.
Longshore no longer has a cache, so none is considered.

## In short

- **UltraState covers one kind of Longshore's code today, at small sizes: tables and control state machines.** A deadline
  table, a table of holds and generations, the rotation of credentials, the retry slot of an S3 operation, the phases
  of a connection or a resolver are each a `Step` over a node and an event, which `rust_gen` prints.
- **It does not print any of them at Longshore's sizes.** Longshore counts time in nanoseconds and offsets in bytes, both
  `u64`; `rust_gen` stores and computes in `i32` and refuses a constant past it. Task 4.7 of the open change (`--unsigned`)
  closes the first part of this.
- **It does not cover code that reads bytes.** The HTTP head, DNS messages, XML, SigV4 and CRC need a loop over input,
  machine words and a comparison that does not enumerate values. These are the two largest gaps, and the code they
  concern is already fuzzed, mutation-tested and property-tested in Longshore.
- **Every candidate is a single machine, not a cluster.** UltraState's I/O traits, node program and harness are made for
  nodes that exchange messages and store one record. What a single machine needs is a contract for the code that calls
  it, and a run that checks that code.
- **Longshore already runs on UltraState's simulator and explorer.** `longshore_sim` rests on the disk and the chooser of
  `ultrastate_sim`; every exploration of Longshore runs on `ultrastate_sweep`. Both are git dependencies, locked 566
  commits behind `main`. No core in Longshore is generated.
- **The simulator Longshore needs beyond the disk exists only in Longshore**: stream sockets, datagrams, completions,
  cancellation. About 1,100 lines of it hold no Longshore type and can move.

## What fits, by kind

| Kind | Longshore's code | Fit |
|---|---|---|
| Tables | `Deadlines` of TCP; `Extents`, pins and `Generations` (holds and generations of buffers and handles) | Good. UltraState's fixture `timers` is the deadline table. Needs 64-bit values, wrap-around at 2^32, sets past 64 members, a step in place |
| Control machines without bytes | credential rotation; the retry slot of an S3 operation; the DNS resolver's phases; the io_uring state of one operation; the upload's part numbers; the download's ranges; TLS record counters | Good once results and answers enter as enumerations. Times and offsets need 64 bits; backoff needs multiplication |
| Decisions | the class of a response for retry; the framing of an HTTP response (length, chunked, close); `fresh` and `pick` of the pool; the validator of file operations; calendar arithmetic | Good as a function, which UltraState does not state yet: a specification of a function has a theorem about `f`, not an invariant of reachable states. Needs `option` and pairs as results, minimum, maximum, multiplication |
| Machines that submit I/O inline | `Files`; the HTTP connection and pool; `Net`; the completion contract of `Engine` | As a model beside the code, yes. As the code itself only after the type is turned into commands out, which hides buffer offsets, parsing and time in the caller |
| Bytes | the HTTP head, the chunked decoder, the DNS codec, XML, SigV4, base64, CRC | No |
| More than one thread | the mailbox queue's atomics, the upload's abort | No: generated code is sequential. The sequential model fits, loom stays |
| Outside | the kernel, io_uring, `rustls`, `ring`, the stores | Never: assumptions of a specification, tested against the real thing |

## The gaps

| # | What UltraState lacks | For | Size | Where it goes |
|---|---|---|---|---|
| 1 | Unsigned storage, values and constants to 64 bits | every table and machine at its real size | medium | task 4.7 of `add-cluster-from-rocq`, in work |
| 2 | A step in place, a crate outside a workspace, a repository's own root, a further instance | a table of 65,536 slots; a crate in Longshore | small | tasks 4.5 (built) and 10.2 of `add-cluster-from-rocq` |
| 3 | A core used at other sizes than the compared one: a check that two cores from Rocq differ in their constants alone | everything shipped | small | follow-up 1 |
| 4 | Multiplication, minimum, maximum, wrap-around at a power of two; sets past 64 members; `option` and pairs as results | backoff, generations, free sets, every decision | small each | follow-up 1 |
| 5 | A specification of a function, generated and compared | decisions | medium | follow-up 1 |
| 6 | The contract of a single machine: what its caller must do, as `docs/PROOF_TRANSFER.md` states it for a node program, and a run that checks the caller | every machine | medium | follow-up 2 |
| 7 | A generated core stepped beside hand-written code inside one exploration, with the function that relates the two states | the io_uring machine, `Files`, the S3 slot, the HTTP pool, DNS | medium | follow-up 2 |
| 8 | Stream sockets and datagrams in the simulator, a peer that is no node, a clock in nanoseconds and a wall clock | every exploration of a network client | medium, by moving code | follow-up 3 |
| 9 | Disk: a short write at any byte, a short read inside a file, a direct transfer refused when misaligned, `datasync` | `Files` | small each | follow-up 3 |
| 10 | The cost of the exhaustive comparison for a node with many fields | `Files`, `Engine` | unknown | measure in follow-up 2 before either is specified |
| 11 | A loop over input of any length, slices, text, and a comparison that does not enumerate bytes | parsers | large | not before the first application |
| 12 | Machine words: wrap-around arithmetic, xor, shifts, tables of constants | CRC, base64, identifiers | medium to large | not before the first application |

Not gaps, and stated as limits: bytes, buffers and paths stay outside every core, which holds lengths, offsets and
identifiers; time and a refused submission enter as events; one thread steps a core; only safety is proved, so "never
hangs" is an invariant of quiet states, as Longshore's explorations already phrase it.

## One simulator

The pattern that works today is the disk: `ultrastate_sim` owns a `Disk` of plain calls that each draw from the
chooser, and Longshore adapts it to its own interface in 343 lines. The network can follow it.

- **Moves to UltraState**: a socket world in the disk's style — numbered sockets, byte slices, each call returning a
  result or "not yet" — with listen, connect, accept, send, receive, shutdown, close, datagrams, routes and cuts, and
  the faults refused connect, reset, short send, partial receive, flipped bit and dropped datagram; packet boundaries;
  `PacketLink`, which imports the chooser alone. Also the peer behaviours that speak no protocol (stall, close before
  the answer, apply then close, send without end, damage bit `n`) as a scripted peer, and the pattern of a forged
  datagram answer.
- **Stays in Longshore**: the trait `Io` with its operations and completions, `Engine` and `World` (production code of
  the fallback back end), armed operations and the zero-copy area, the contract suites, the object store of the test
  server, the name server, everything of HTTP, S3, DNS and TLS.
- **UltraState gains** what it lacks for its own node programs over streams, and Longshore gains what
  `ultrastate_sim` has and its simulator lacks: several machines in one world, clocks that drift and jump, cuts in one
  direction that mend, faults placed by operation number.

The larger cut — `Engine`, `Op` and `Completion` into UltraState — would simulate scheduling, cancellation and chains
once for everyone, and would make the published `longshore_common` depend on an UltraState crate, which then must be
published and kept stable. It waits for a second user of a completion interface.

UltraState never depends on Longshore. Longshore's pin moves to a current commit first; what breaks is not known.

## How generated code enters Longshore

Three forms, each right for some component:

| Form | The proof covers | Fits |
|---|---|---|
| **Replace.** A generated crate in Longshore's workspace, `no_std` and without dependencies; the existing type keeps its public interface and wraps the core | the running code | `Deadlines`, `Extents`, `Generations`, credential rotation, decisions: the wrapper converts arguments and holds the node, and hides no logic |
| **Oracle.** The generated core is the reference in tests and explorations; the hand-written code stays | the model, at every size; the code is compared with it within the explored bounds | the io_uring state of an operation, `Files`, the S3 slot, the HTTP pool, the DNS resolver, the mailbox's sequential model |
| **Decision function.** One record and one event in, one record and outputs out, called by the hand-written type that keeps its tables | each transition of a slot; invariants across slots stay tests | `Files::advance`, the validator, parts of `Net` |

A wrapper around a machine that submits I/O holds real logic: what a completion means is offset arithmetic over parsed
bytes, and the proof does not reach it. Such a wrapper needs an exploration of its own, which Longshore has.

Longshore's pilot `generate-tcp-deadlines` plans the first form for `Deadlines`. None of its 21 tasks is started, and it
names TLA+, TLAPS and `gen`, which the open change removes: it is written again for Rocq and `rust_gen` before it starts.

## What changes in UltraState's plan

In `add-cluster-from-rocq`, now:

- Task 4.7 builds `--unsigned` and lifts the limit of constants as far as the wider signed type allows.
- Task 10.2 describes, in `docs/another_repository.md`, a crate from Rocq in another repository and the first form
  above: the generated crate inside the other repository, wrapped by the type that calls it.

After it, in this order, each a change of its own, before the plan for Longshore:

1. **Tables and functions from Rocq**: gaps 3, 4 and 5.
2. **The single machine**: gaps 6, 7 and 10.
3. **Sockets in the simulator**: gaps 8 and 9, by moving code from `longshore_sim`.

Gaps 11 and 12 wait for what the first application shows.

The decisions that are the owner's are collected in one pull request, "Decisions for the owner", with a recommendation
for each.
