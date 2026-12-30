## MODIFIED Requirements

### Requirement: A crate for tests alone
The crate `ultrastate_sim` SHALL have no dependencies and SHALL name no I/O interface. It SHALL
enforce `#![deny(unsafe_code)]`, SHALL declare `rust-version = "1.89"` (matching Longshore's
MSRV), SHALL NOT be published, and SHALL carry attribution in `NOTICE` for every component moved
from Longshore. No crate that is published SHALL name it outside `[dev-dependencies]`.

#### Scenario: The dependencies
- **WHEN** `cargo tree -p ultrastate_sim -e normal` runs
- **THEN** it lists the crate alone

#### Scenario: A published crate tests with it
- **WHEN** a crate that names `ultrastate_sim` under `[dev-dependencies]` is packaged
- **THEN** the packaged manifest does not name it, and packaging succeeds without `ultrastate_sim`
  on crates.io

#### Scenario: MSRV preserved for Longshore
- **WHEN** `crates/ultrastate_sim/Cargo.toml` is inspected and built under Rust `1.89`
- **THEN** it declares `rust-version = "1.89"` and compiles cleanly

### Requirement: One chooser for every decision
The disk, sockets, and packet link SHALL ask every random decision of a chooser that the caller
hands in with the call (or supplies at construction for a standalone link). The chooser SHALL draw
from a seed, or take its answers from a list. `ultrastate_sim::Fault` SHALL define the standard
disk, network, and packet fault constants (`CONNECT_REFUSED`, `RESET`, `SHORT_SEND`,
`PARTIAL_RECV`, `DELAY`, `UDP_DROP`, `REORDER`, `LOSS`, `DUPLICATE`, `POWER_LOSS`, and `PLACED`).
A fault whose rate is zero SHALL draw nothing from the chooser. `ultrastate_sweep` SHALL use the
same chooser, so that a list of answers means the same to the explorer and to the simulator.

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
`Sockets`, and `PacketLink` SHALL take in file contents and durability, socket states and unread
bytes, relative packet-boundary offsets, canonicalized active routes and cuts, and waiting placed
faults. It SHALL leave out what only records the past, such as trace hashes, lifetime counters,
diagnostic packet-length logs, and `PacketLink` free-list or raw slot indices. A disk digest kept
from an earlier call SHALL be dropped when the contents change, and a test mode SHALL compare
every kept digest with a fresh one.

#### Scenario: The same contents by another way
- **WHEN** two disks reach the same contents by different operations
- **THEN** their digests are equal

#### Scenario: One durable bit
- **WHEN** two disks differ in one durable bit that a read can reach
- **THEN** their digests differ

#### Scenario: Equivalent socket and packet-link states reached differently
- **WHEN** two `Sockets` or `PacketLink` instances hold the same unread bytes, logical packet
  order, relative packet-mark offsets, states, and active routes/cuts after different send/recv
  histories with no waiting placed fault
- **THEN** their digests are equal

#### Scenario: One unread network byte differs
- **WHEN** two `Sockets` or `PacketLink` instances differ only in one unread byte waiting for a
  receiver
- **THEN** their digests differ

### Requirement: Memory at construction only
Every simulated type SHALL allocate when it is built, from stated sizes, and not in a runtime call:
`Disk`, `PacketLink`, and `Sockets` (including routes, cuts, and placed faults). A write past the
size of a file SHALL be refused as on a full disk, and a route table, cut table, placed-fault
table, or packet slot pool that is full SHALL refuse the new entry without allocating.

#### Scenario: A sealed run
- **WHEN** a run of every disk, socket, hook, and packet-link operation, every fault, a cut and
  heal, a power loss, and a digest takes place under an allocator that aborts
- **THEN** it ends without an abort

## ADDED Requirements

### Requirement: Extended disk faults, direct alignment, and data-only sync
`Disk` SHALL support opt-in byte-granular short writes (rate and `PlacedFault::ByteShortWrite`,
cutting in `1..len` when `len >= 2` and disabled inside sectors on `OpenFlags::direct` handles),
mid-file short reads (rate and `PlacedFault::ShortRead`, cutting in `1..avail` when `avail >= 2`
and acting as `Fail` on non-reads), `OpenFlags::direct` (default `false`, enforcing `sector_size`
alignment of `file_off`, `len`, and buffer pointer on `read`/`write`, per-piece length and pointer
on `write_gather`, and `file_off`/`len` on `punch`, returning `DiskError::Invalid` on mismatch),
and `Disk::datasync` (refusing directory handles with `DiskError::Invalid` and flushing file data
and retrieval size on regular files, failing under `Fault::SYNC_FAIL` and placed faults identically
to `Disk::sync`).

#### Scenario: Byte-granular short write and mid-file short read
- **WHEN** byte-granular short writes or mid-file short reads are enabled on a non-direct handle
  and a transfer of at least 2 bytes runs
- **THEN** the transfer returns a positive count strictly smaller than requested (not restricted to
  a sector boundary) and transfers exactly that prefix

#### Scenario: Single-byte transfer is not cut shorter
- **WHEN** `ByteShortWrite` or `ShortRead` triggers on a 1-byte write or read
- **THEN** the disk transfers the single byte whole rather than returning zero or failing

#### Scenario: Direct I/O alignment enforced on offset, length, buffer, gather pieces, and punch
- **WHEN** a file is opened with `OpenFlags::direct` and a `read`/`write` uses a misaligned file
  offset, length, or buffer pointer, a `write_gather` includes a misaligned piece length or
  pointer, or a `punch` uses a misaligned offset or length
- **THEN** the disk returns `DiskError::Invalid` and leaves file contents unchanged

#### Scenario: Direct handle disables intra-sector byte-granular short writes
- **WHEN** byte-granular short writes are configured on a handle opened with `OpenFlags::direct`
- **THEN** writes are not cut inside a sector boundary

#### Scenario: Data-only sync refuses directory handles
- **WHEN** `Disk::datasync` is called on an open directory handle
- **THEN** the disk returns `DiskError::Invalid`, whereas `Disk::sync` succeeds on that handle

#### Scenario: Existing zero-rate traces unchanged
- **WHEN** `byte_short_write` and `short_read` rates are zero and `OpenFlags::direct` is false
- **THEN** the disk draws no extra decisions and produces the same results as before

### Requirement: Deterministic packet link
`ultrastate_sim` SHALL provide `PacketLink` (with `End`, `PacketSizes`, `PacketFaults`,
`PacketCounts`, and `PacketError`) carrying whole packets between two ends using fixed
pre-allocated slots and queues. It SHALL support `with_chooser` alongside `new`, loss, duplication,
delay, and reordering driven by a `Chooser`, `next_due`, slot-placement `counts`, a FNV-style
`trace_hash`, and canonical `Digest`.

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
with `NetFaultCounters`, `PlacedNetFault` (`Fail`, `ConnectRefused`, `Reset`, `ShortSend`,
`PartialRecv`, `BitFlip`, `UdpDrop`), numbered IP and Unix stream sockets, UDP datagrams,
`SO_REUSEPORT` listeners, routes with segment sizes and path limits, stream packet-boundary marks
(`end_sends`, boundary queries, and diagnostic packet-length logs compiled out under
`cfg(ultrastate_explore)`), `cut_reset`, `cut_silent`, and `heal`. On UDP, `cut_silent` SHALL drop
datagrams silently until `heal`; on TCP streams, `cut_silent` SHALL stall new connects and
`send`/`recv` on open streams with `NetError::WouldBlock` so `heal` never introduces a mid-stream
byte hole.

#### Scenario: Stream and datagram round-trip with packet marks
- **WHEN** a client connects over IP or Unix streams (or binds/connects UDP), sends payloads, and
  receives them
- **THEN** stream sockets deliver bytes in order with accurate packet-boundary marks and UDP
  sockets preserve datagram boundaries

#### Scenario: Reset cut versus TCP-safe silent cut
- **WHEN** `cut_reset` cuts an open connection versus `cut_silent` cutting traffic from A to B on
  TCP and UDP
- **THEN** `cut_reset` resets both endpoints with `NetError::ConnectionReset`, UDP `cut_silent`
  drops datagrams silently until `heal`, and TCP `cut_silent` stalls new connects and open-stream
  `send`/`recv` with `NetError::WouldBlock` until `heal` without losing mid-stream bytes

#### Scenario: Placed network faults and mismatched operations
- **WHEN** a `PlacedNetFault` is placed on caller operation number `n`
- **THEN** it strikes operation `n` and no other, counts the fault in `NetFaultCounters`, acts as
  `Fail` on mismatched operations, and delivers 1-byte transfers whole for `ShortSend` or
  `PartialRecv`

### Requirement: Two-phase socket hooks for external zero-copy engines
`Sockets` SHALL expose minimal low-level hooks (`accept_into_range` with client-reset on no free
slot, `recv_state`, `maybe_reset`, `packet_marks_ahead`, `take_rx`, and woken-peer reporting on
`send`) so external zero-copy adapters such as `longshore_sim`'s `ops_armed.rs` and `area.rs`
preserve exact `Chooser` draw order without moving receive-area management into `ultrastate_sim`.

#### Scenario: Armed accept range exhaustion resets client
- **WHEN** `accept_into_range` finds no free slot in the supplied range while a client is connecting
- **THEN** it returns `NetError::NoFileSlots` and transitions the connecting client to closed/reset

#### Scenario: Two-phase receive preserves reset-before-buffer ordering
- **WHEN** an external adapter checks `recv_state`, calls `maybe_reset`, checks ring availability,
  queries `packet_marks_ahead`, and then calls `take_rx`
- **THEN** `Fault::RESET` is drawn before buffer exhaustion and packet boundaries match the drained
  bytes without duplicating socket state outside `Sockets`
