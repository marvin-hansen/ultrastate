## MODIFIED Requirements

### Requirement: A crate for tests alone
The crate `ultrastate_sim` SHALL have no dependencies and SHALL name no I/O interface. It SHALL
enforce `#![deny(unsafe_code)]`, SHALL NOT be published, and SHALL carry attribution in `NOTICE`
for every component moved from Longshore. No crate that is published SHALL name it outside
`[dev-dependencies]`.

#### Scenario: The dependencies
- **WHEN** `cargo tree -p ultrastate_sim -e normal` runs
- **THEN** it lists the crate alone

#### Scenario: A published crate tests with it
- **WHEN** a crate that names `ultrastate_sim` under `[dev-dependencies]` is packaged
- **THEN** the packaged manifest does not name it, and packaging succeeds without `ultrastate_sim`
  on crates.io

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
- **WHEN** a program hands the same chooser to the disk and to the simulated sockets or packet link
- **THEN** one list of answers decides both, in the order of the calls

#### Scenario: A zero-rate fault draws nothing
- **WHEN** a scripted chooser drives sockets, a packet link, or a disk with a fault rate set to zero
- **THEN** no decision is recorded for that fault and that fault does not fire

#### Scenario: A list from another run
- **WHEN** an answer of the list is out of range for the decision asked
- **THEN** the chooser says at which place the run departed from the list

### Requirement: A digest that merges only what is alike
Each simulated component SHALL digest everything that can change what it does next: `Disk`,
`Sockets`, `PacketLink`, `Machine`, `Cluster`, and `IoQueue` SHALL take in file contents and
durability, socket states and unread buffers, relative packet-boundary offsets, active routes and
cuts, in-flight queue slots, clock state, and placed faults while they wait. It SHALL leave out
what only records the past, such as trace hashes, lifetime counters, diagnostic packet-length logs,
and monotonic submission counters once no placed fault waits. A disk digest kept from an earlier
call SHALL be dropped when the contents change, and a test mode SHALL compare every kept digest
with a fresh one.

#### Scenario: The same contents by another way
- **WHEN** two disks reach the same contents by different operations
- **THEN** their digests are equal

#### Scenario: One durable bit
- **WHEN** two disks differ in one durable bit that a read can reach
- **THEN** their digests differ

#### Scenario: Equivalent socket and queue states reached differently
- **WHEN** two `Sockets` or `IoQueue` instances reach the same buffered bytes, relative packet-mark
  offsets, states, and pending slots via different histories with no waiting placed fault
- **THEN** their digests are equal

#### Scenario: One unread network byte differs
- **WHEN** two `Sockets` or `PacketLink` instances differ only in one unread byte waiting for a
  receiver
- **THEN** their digests differ

### Requirement: Memory at construction only
Every simulated type SHALL allocate when it is built, from stated sizes, and not in a runtime call:
`Disk`, `PacketLink`, `Sockets` (including routes, cuts, and placed faults), `Clock`, `Machine`,
`Cluster`, `ScriptedPeer`, and `IoQueue`. A write past the size of a file SHALL be refused as on a
full disk, and a queue, route table, cut table, or packet slot pool that is full SHALL refuse the
new entry without allocating.

#### Scenario: A sealed run
- **WHEN** a run of every disk, socket, packet-link, cluster, peer, and `IoQueue` operation, every
  fault, a cut and heal, a power loss, and a digest takes place under an allocator that aborts
- **THEN** it ends without an abort

## ADDED Requirements

### Requirement: Extended disk faults, direct alignment, and data-only sync
`Disk` SHALL support byte-granular short writes (separate from sector-aligned short writes so
existing sector-cut traces stay unchanged), mid-file short reads (by rate and by placed fault),
`OpenFlags::direct` alignment validation returning `DiskError::Invalid` on misaligned file offsets
or transfer lengths (defaulting to `false`), and `Disk::datasync` flushing file data and file-size
metadata without syncing unrelated directory entries. `Disk::datasync` SHALL fail under
`Fault::SYNC_FAIL` and placed faults identically to `Disk::sync`.

#### Scenario: Byte-granular short write and mid-file short read
- **WHEN** byte-granular short writes or mid-file short reads are enabled and a multi-byte transfer
  runs
- **THEN** the write or read returns a positive count strictly smaller than requested (not forced
  to a sector boundary) and transfers exactly that prefix

#### Scenario: Misaligned direct transfer refused
- **WHEN** a file is opened with `OpenFlags::direct` and a read or write passes a file offset or
  length that is not a multiple of the configured sector size
- **THEN** the disk returns `DiskError::Invalid` and leaves file contents unchanged

#### Scenario: Data-only sync leaves directory entry unsynced
- **WHEN** a new file is created, written, synced with `Disk::datasync` (without syncing its parent
  directory), and power is lost
- **THEN** there is a chooser outcome after which the file's directory entry is absent

#### Scenario: Existing zero-rate traces unchanged
- **WHEN** the new byte-granular short-write and mid-file short-read rates are zero and
  `OpenFlags::direct` is false
- **THEN** the disk draws no extra decisions and produces the same results as before

### Requirement: Deterministic packet link
`ultrastate_sim` SHALL provide `PacketLink` (with `End`, `PacketSizes`, `PacketFaults`,
`PacketCounts`, and `PacketError`) carrying whole packets between two ends using fixed
pre-allocated slots and queues. It SHALL support loss, duplication, delay, and reordering driven by
a `Chooser`, report `next_due` and slot-placement `counts`, expose a FNV-style `trace_hash` over
packet events, and implement `Digest`.

#### Scenario: Fault-free ordered delivery
- **WHEN** packets are sent with `PacketFaults::NONE` and `turn` advances past `latency_ns`
- **THEN** every packet arrives once at the opposite end in send order with matching bytes

#### Scenario: Loss, duplication, delay, and reordering
- **WHEN** `PacketLink` runs with nonzero loss, duplicate, delay, and reorder rates for a fixed seed
- **THEN** repeated runs with the same seed produce the same deliveries, `counts`, and
  `trace_hash`, and every slot remains accounted for across free, queued, in-flight, and delivered

#### Scenario: Full queue or oversized packet
- **WHEN** a packet exceeds `packet_max` or no slot/transmit-queue entry is available
- **THEN** `send` returns `PacketError::TooLong` or `PacketError::Full` without altering link state

### Requirement: Plain-call simulated sockets and datagrams
`ultrastate_sim` SHALL provide plain-call `Sockets` configured by `NetConfig` and `NetFaults`,
supporting numbered IP and Unix stream sockets, UDP datagrams, `SO_REUSEPORT` listeners, routes
with segment sizes and path limits, stream packet-boundary marks (`end_sends` and boundary queries,
with diagnostic packet-length logs compiled out under `cfg(ultrastate_explore)`), faults by rate
and by placement (`CONNECT_REFUSED`, `RESET`, `SHORT_SEND`, `PARTIAL_RECV`, `BIT_FLIP`,
`UDP_DROP`), `cut_reset` (immediate RST matching Longshore), `cut_silent` (one-way black-hole drop
without RST), and `heal`. Calls that cannot finish immediately SHALL return `NetError::WouldBlock`.

#### Scenario: Stream and datagram round-trip with packet marks
- **WHEN** a client connects over IP or Unix streams (or binds/connects UDP), sends payloads, and
  receives them
- **THEN** stream sockets deliver bytes in order with accurate packet-boundary marks and UDP
  sockets preserve datagram boundaries

#### Scenario: Reset cut versus silent cut
- **WHEN** `cut_reset` cuts an open connection versus `cut_silent` cutting one direction from A to B
- **THEN** `cut_reset` resets both endpoints with `NetError::ConnectionReset`, whereas `cut_silent`
  drops traffic from A to B silently without resetting either endpoint until `heal`

#### Scenario: Network faults by rate and placement
- **WHEN** network faults are configured by rate or placed on an operation number
- **THEN** refused connects, resets, short sends, partial receives, bit flips, and dropped
  datagrams trigger deterministically from the chooser or placed entry

### Requirement: Multi-machine world, clocks, and asymmetric partitions
`ultrastate_sim` SHALL provide `Clock` (monotonic `now_ns`, wall `unix_secs`, drift rate, and
explicit forward/backward wall jumps), `Machine` (independent `Disk`, `Clock`, and socket range
with independent `process_exit`, `power_loss`, wiped-disk restart, and stale-disk restore), and
`Cluster` orchestrating multiple `Machine`s with asymmetric one-way silent or reset partitions and
optional duplicate processes bound to one node ID.

#### Scenario: Independent clock drift and backward jump
- **WHEN** two machines run with different clock drift rates or one machine jumps its wall clock
  backward
- **THEN** each machine observes its own clock reading without altering the other machine's clock

#### Scenario: Asymmetric silent partition and heal
- **WHEN** `Cluster` installs a one-way `cut_silent` from machine A to machine B
- **THEN** messages from A to B are dropped silently while messages from B to A continue to arrive
  until `heal` restores bidirectional delivery

#### Scenario: Duplicate process under one node ID
- **WHEN** a test starts a second process bound to a node ID while the prior process remains active
- **THEN** `Cluster` tracks both processes independently so tests can verify whether Rule 6 fencing
  prevents stale writes or messages

### Requirement: Scripted adversarial peers
`ultrastate_sim` SHALL provide a protocol-agnostic `ScriptedPeer` supporting deterministic scripts
that stall without replying, close before replying, accept/apply then close, flood bytes
continuously, flip a specified bit in an outgoing frame or datagram, and deliver forged, replayed,
or wrong-cluster-tag datagrams.

#### Scenario: Stall, close-before-reply, and bit-flip scripts
- **WHEN** a client interacts with a `ScriptedPeer` scripted to stall, close before reply, or flip
  bit `n`
- **THEN** the peer executes the scripted action deterministically without depending on any
  application protocol crate

#### Scenario: Forged or cross-group datagram rejected
- **WHEN** a `ScriptedPeer` sends a forged, replayed, or wrong-cluster-tag datagram to a node
- **THEN** the node receives the exact scripted bytes so the test can verify Rule 3 rejection

### Requirement: Opt-in split start-and-poll I/O queue
`ultrastate_sim` SHALL provide an opt-in, fixed-capacity `IoQueue` layered strictly above
plain-call `Disk` and `Sockets` (with no `BufId` arena, armed zero-copy ops, SQE chains, or `Wake`).
`submit` SHALL enqueue an operation and return an `OpId` without completing it; `poll` SHALL pick
and execute the next ready operation using the `Chooser` (supporting optional `DELAY` and `REORDER`
draws). `process_exit` SHALL drop pending operations; `power_loss` SHALL let the `Chooser` decide
for each submitted-but-uncompleted write whether it reached the disk's unsynced write log before
power cut.

#### Scenario: Crash between submit and completion exposes Rule 4
- **WHEN** a node submits a disk write, sends a message before `poll` completes that write, and
  power is lost
- **THEN** there is a chooser outcome where the message was delivered while the write is absent
  after restart

#### Scenario: Out-of-order completion of concurrent writes
- **WHEN** two writes are submitted to `IoQueue` before either is polled
- **THEN** there is a chooser outcome where the second write executes and completes before the
  first

#### Scenario: Process exit drops in-flight operations
- **WHEN** operations are pending in `IoQueue` and `process_exit` runs
- **THEN** all pending entries are dropped with no completions delivered while already-executed
  writes remain readable on the disk
