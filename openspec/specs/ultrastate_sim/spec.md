# ultrastate_sim Specification

## Purpose
`ultrastate_sim` simulates a disk for tests: files and directories, what is written and what is durable, power loss
and faults, each decision drawn from a chooser that an exploration can enumerate. Longshore's simulator uses it, and
`ultrastate_sweep` takes its chooser from it.
## Requirements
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

### Requirement: Written is not durable
The disk SHALL keep, for each file and each directory, what is written apart from what is durable. A sync of a file
SHALL make its earlier writes durable, and a sync of a directory its entries. A sync of one SHALL NOT make the other
durable.

After a power loss, the chooser SHALL decide for each write that no sync covers whether it is kept, lost, or cut at a
sector, and for each change to a directory whether it is kept or lost. A switch, off by default, SHALL let a power loss
keep any of the sectors of such a write, each on its own. The end of the process alone SHALL keep everything that was
written.

#### Scenario: A file synced, its directory not
- **WHEN** a file is created, written and synced, its directory is not, and the power fails
- **THEN** there is an answer after which the file is gone

#### Scenario: Two writes without a sync
- **WHEN** two writes are not synced and the power fails
- **THEN** there is an answer after which the later one is on the disk and the earlier one is not

#### Scenario: A name without a sync of the directory
- **WHEN** a file is renamed, its directory is not synced, and the power fails
- **THEN** there is an answer after which it has its old name, and one after which it has the new one

#### Scenario: Any sectors
- **WHEN** a write of several sectors is not synced, the switch is on, and the power fails
- **THEN** there is an answer after which a later sector is on the disk and an earlier one is not

#### Scenario: The process ends
- **WHEN** a write is not synced and the process ends
- **THEN** the next start reads what was written

### Requirement: Faults by rate and by place
The disk SHALL inject each of its faults at a given rate, and SHALL inject one at exactly the n-th operation on request.
The faults SHALL include: a write that is short, torn, lost or misdirected, reported or not; a sector that cannot be
read; a flipped bit; a misdirected read; a failed sync; a refused reservation; a refused punch. The documentation of
each SHALL name the real failure it stands for.

A placed fault SHALL be able to fail an operation that does nothing, and to fail one that did its work nevertheless. The
disk SHALL count each kind of fault, and SHALL say where the last misdirected writes and reads went.

The caller SHALL number the operations, so that an operation submitted first and finished later keeps its number.

#### Scenario: A failed sync
- **WHEN** a sync fails
- **THEN** it reports an error, and a read still shows the writes it should have covered, but they are never durable,
  also after a later sync succeeds

#### Scenario: Failed, but done
- **WHEN** a rename is placed to fail after its work
- **THEN** it reports an error, and the file has its new name

#### Scenario: A placed fault
- **WHEN** a fault is placed on operation 3 and operations 1 to 5 run
- **THEN** it strikes operation 3 and no other

### Requirement: Files opened for durable writes
A completed write to a file opened for durable writes SHALL be durable without a sync, whole, and SHALL fail as a sync
does. The name of the file SHALL still need a sync of its directory. The documentation SHALL say in what this is
stronger than a real system: such a write also makes the file's earlier writes durable, and is never torn.

#### Scenario: Durable without a sync
- **WHEN** a write to such a file completes, its name is durable, and the power fails
- **THEN** every answer leaves the write on the disk, whole

#### Scenario: The same write to another file
- **WHEN** the same write goes to a file not opened so, and the power fails
- **THEN** there is an answer after which it is gone

### Requirement: Contents without history
The disk SHALL give what its files and directories hold, as a read would show it, as a value, and SHALL say whether all
of it is durable. It SHALL start from such a value, with all of it durable. The value SHALL hold nothing of how the
contents came about: no clock, no counter, no number of an operation.

#### Scenario: A crash and a start
- **WHEN** a program starts, writes again what is there already, syncs it, crashes, and starts again
- **THEN** the contents equal those after the first start

#### Scenario: A start from contents
- **WHEN** all contents of a disk are durable, another disk is started from them, and both get the same calls and
  answers
- **THEN** both give the same results

#### Scenario: Something is not durable
- **WHEN** the contents are taken while a write is not synced
- **THEN** the disk says that not all of them are durable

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

### Requirement: A full list of unsynced writes is reported
The disk SHALL count, in every build, the writes and the changes to directories that it made durable for want of room,
so that a check can refuse to call such a run complete. It keeps those that no sync covers in lists of stated size. When
a list is full, its oldest entry becomes durable, and no power loss can undo it any more. A write that is larger than
the whole list becomes durable at once.

#### Scenario: One write too many
- **WHEN** the list holds two writes and a third is made without a sync
- **THEN** the disk reports one write made durable for want of room

#### Scenario: Enough room
- **WHEN** no list was ever full
- **THEN** the disk reports none, and every unsynced write can still be lost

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

