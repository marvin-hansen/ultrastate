## MODIFIED Requirements

### Requirement: One chooser for every decision
The disk, sockets, packet link, clock/cluster scheduling, and `IoQueue` SHALL ask every random
decision of a chooser that the caller hands in with the call (or supplies at construction for a
standalone link). The chooser SHALL draw from a seed, or take its answers from a list.
`ultrastate_sim::Fault` SHALL define the standard disk, network, and packet fault constants
(`CONNECT_REFUSED`, `RESET`, `SHORT_SEND`, `PARTIAL_RECV`, `DELAY`, `UDP_DROP`, `REORDER`, `LOSS`,
`DUPLICATE`, `POWER_LOSS`, and `PLACED`). A fault whose rate is zero SHALL draw nothing from the
chooser. `ultrastate_sweep` SHALL use the same chooser, so that a list of answers means the same to
the explorer and to the simulator.

#### Scenario: A seed repeats a run
- **WHEN** the same calls are made twice with choosers of the same seed
- **THEN** every result, every byte and the digest are the same

#### Scenario: One chooser for disk and network
- **WHEN** a program hands the same chooser to the disk, sockets, packet link, cluster, or
  `IoQueue`
- **THEN** one list of answers decides all of them, in the order of the calls

#### Scenario: A zero-rate fault draws nothing
- **WHEN** a scripted chooser drives sockets, a packet link, a disk, or `IoQueue` with a fault rate
  set to zero
- **THEN** no decision is recorded for that fault and that fault does not fire

#### Scenario: A list from another run
- **WHEN** an answer of the list is out of range for the decision asked
- **THEN** the chooser says at which place the run departed from the list

### Requirement: A digest that merges only what is alike
Each simulated component SHALL digest everything that can change what it does next: `Disk`,
`Sockets`, `PacketLink`, `Machine`, `Cluster`, and `IoQueue` SHALL take in file contents and
durability, socket states and unread bytes, relative packet-boundary offsets, canonicalized active
routes and cuts, pending `IoQueue` operations in canonical order (independent of slot index and
free list), and waiting placed faults. It SHALL leave out what only records the past, such as trace
hashes, lifetime counters, diagnostic packet-length logs, `PacketLink` free-list or raw slot
indices, and monotonic `IoQueue` submission counters once no placed fault waits. `Machine` and
`Cluster` SHALL additionally provide an untimed digest mode that omits monotonic `now_ns` and wall
`unix_secs` ticks for untimed exhaustive explorations.

#### Scenario: The same contents by another way
- **WHEN** two disks reach the same contents by different operations
- **THEN** their digests are equal

#### Scenario: One durable bit
- **WHEN** two disks differ in one durable bit that a read can reach
- **THEN** their digests differ

#### Scenario: Canonical `IoQueue` digest across slot reuse
- **WHEN** two `IoQueue` instances hold the same pending operations and payloads in different
  physical slot indices after different prior submit/poll histories with no waiting placed fault
- **THEN** their digests are equal

#### Scenario: Untimed digest merges idle clock ticks
- **WHEN** two `Machine` or `Cluster` instances have identical disk, socket, partition, and queue
  state and differ only in elapsed idle clock ticks
- **THEN** their untimed digests are equal while their timed digests differ

### Requirement: Memory at construction only
Every simulated type SHALL allocate when it is built, from stated sizes, and not in a runtime call:
`Disk`, `PacketLink`, `Sockets` (including routes, cuts, and placed faults), `Clock`, `Machine`,
`Cluster`, `ScriptedPeer`, and `IoQueue` (including its `QueueConfig` payload arena). A write past
the size of a file SHALL be refused as on a full disk, and a full `IoQueue` slot table or payload
arena, route table, cut table, or packet slot pool SHALL refuse the new entry without allocating.

#### Scenario: A sealed run
- **WHEN** a run of every disk, socket, hook, packet-link, clock, machine, cluster, peer, and
  `IoQueue` operation, every fault, a cut and heal, a power loss, and a digest takes place under an
  allocator that aborts
- **THEN** it ends without an abort

## ADDED Requirements

### Requirement: Multi-machine world, clocks, and asymmetric partitions
`ultrastate_sim` SHALL provide `Clock` (local drifted monotonic time derived from a single global
monotonic `global_now_ns`, plus a jumpable wall clock `wall_ns`/`unix_secs`), `Machine`
(independent `Disk`, `Clock`, and socket range with independent `process_exit`, `power_loss`,
wiped-disk restart, and stale-disk restore via `Disk::contents()`), and `Cluster` orchestrating
`N` machines over shared `Sockets` (distinct from point-to-point `PacketLink`) with asymmetric
one-way `cut_silent` (UDP drop, TCP `WouldBlock` stall), `cut_reset`, `heal`, and optional
duplicate processes bound to one node ID.

#### Scenario: Global causality clock separate from drifted and jumping local clocks
- **WHEN** two machines run with different clock drift rates or one machine jumps its wall clock
  backward
- **THEN** each machine observes its own local monotonic/wall reading while network delivery
  ordering continues to follow the single `global_now_ns`

#### Scenario: Asymmetric silent partition and heal
- **WHEN** `Cluster` installs a one-way `cut_silent` from machine A to machine B
- **THEN** UDP traffic from A to B is dropped silently (and TCP traffic from A to B stalls with
  `NetError::WouldBlock`) while traffic from B to A continues to arrive until `heal` restores
  bidirectional delivery

#### Scenario: Wiped disk, stale disk, and duplicate process under one node ID
- **WHEN** a test wipes a machine's disk, restores an older `Disk::contents()` snapshot, or binds a
  second active process to an existing node ID
- **THEN** `Cluster` preserves independent per-machine and per-process state so tests can verify
  Rule 5 recovery and Rule 6 fencing

### Requirement: Scripted adversarial peers
`ultrastate_sim` SHALL provide a strictly protocol-agnostic, zero-allocation `ScriptedPeer`
configured from static or pre-allocated `PeerAction` entries (`Stall`, `Close`, `RecvThenClose`,
`Flood`, `SendBytes`, `FlipBit`, `ReplayLast`). It SHALL step passively against a `Sockets` slot or
`PacketLink` end using caller-supplied raw bytes without referencing any application protocol
header or cluster tag.

#### Scenario: Stall, close-before-reply, flood, and bit-flip scripts
- **WHEN** a client interacts with a `ScriptedPeer` scripted to stall, close before reply, flood
  bytes, or flip bit `n`
- **THEN** the peer executes each action deterministically using only pre-allocated storage and zero
  protocol dependencies

#### Scenario: Caller-supplied forged or replayed raw bytes
- **WHEN** a caller supplies raw bytes representing a forged, replayed, or foreign-group frame via
  `SendBytes` or `ReplayLast`
- **THEN** `ScriptedPeer` transmits those exact bytes so the receiver test can verify Rule 3
  rejection

### Requirement: Opt-in split start-and-poll I/O queue
`ultrastate_sim` SHALL provide an opt-in `IoQueue` configured by `QueueConfig` (`max_slots`,
`payload_arena_bytes`, `max_op_bytes`) layered strictly above plain-call `Disk` and `Sockets`
(with no `BufId` arena, armed zero-copy ops, SQE chains, or `Wake`). `submit` SHALL copy payloads
into the pre-allocated arena and return `Result<OpId, QueueError>` (`Full` or `TooLong` on
overflow) without executing the op; `poll` SHALL pick and execute the next ready op via `Chooser`.
`process_exit` SHALL drop pending disk ops while allowing `Chooser` to let pending network `Send`s
escape onto the wire; `power_loss` SHALL settle pending network `Send`s, pending disk mutations
(`Write`, `WriteGather`, `Rename`, `Remove`, `MakeDir`, `Truncate`, `Punch`, `Reserve`), and
pending `Sync`/`Datasync` ops via `Chooser` before invoking `Disk::power_loss`.

#### Scenario: Concurrent write and send crash exposes Rule 4
- **WHEN** a node submits a disk write and a network send to `IoQueue` before polling either, and
  `process_exit` or `power_loss` runs
- **THEN** there is a chooser outcome where the network send escapes onto the wire while the disk
  write is absent after restart

#### Scenario: Pending metadata mutation and sync settled on power loss
- **WHEN** a rename, unlink, truncate, punch, reserve, or sync is pending in `IoQueue` when
  `power_loss` runs
- **THEN** `Chooser` determines whether the mutation reached the disk before power cut rather than
  silently discarding every non-write op

#### Scenario: Out-of-order completion and arena overflow refusal
- **WHEN** two writes are submitted before either is polled, or a submission exceeds `max_slots` or
  `payload_arena_bytes` or `max_op_bytes`
- **THEN** there is a chooser outcome where the second write executes before the first, and an
  oversized or overflowing submission returns `QueueError::TooLong` or `QueueError::Full` without
  mutating queue state
