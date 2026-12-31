# rocq_proof_gate Specification

## Purpose
Plan, skip, run under resource caps, verify via Print Assumptions, and record Rocq proofs for both translated TLA+ and hand-written Rocq specifications.
## Requirements
### Requirement: A specification is proved by its theorem
The gate SHALL report and record a specification as proved only when its translation agrees with the TLA+ specification,
where it has one, and Rocq accepts the theorem, as the gate states it, that under the specification's assumptions on its constants every state
reachable from `Init` by `Next` satisfies the listed properties.

#### Scenario: Lemmas without a theorem
- **WHEN** every lemma of a folder is proved and there is no theorem
- **THEN** the gate reports the number of lemmas proved, does not call the specification proved, and exits 1

#### Scenario: An additional hypothesis
- **WHEN** the theorem assumes something that the specification does not
- **THEN** the gate refuses it

#### Scenario: A wrong translation
- **WHEN** every lemma and the theorem are proved and the comparison fails
- **THEN** the gate does not call the specification proved, and exits 1

### Requirement: Specifications written in Rocq
The gate SHALL prove a specification written in Rocq, without a TLA+ specification, by the same theorem and the same rules
for lemmas. Its record SHALL say that no TLA+ specification was compared. The gate SHALL refuse a folder that declares this
and holds a TLA+ module, and one without a proof that some constants satisfy the assumptions and that a state other than an
initial one is reachable.

#### Scenario: A component without TLA+
- **WHEN** a folder declares its specification to be the Rocq text and Rocq accepts its theorem
- **THEN** the gate exits 0, and the record names no comparison and says why

#### Scenario: Assumptions that contradict each other
- **WHEN** a specification written in Rocq assumes what no constants satisfy
- **THEN** its witness cannot be proved, and the gate does not call the specification proved

#### Scenario: A comparison left out
- **WHEN** a folder with a TLA+ invariant module declares its specification to be the Rocq text
- **THEN** the gate refuses it

### Requirement: What is unchanged never runs again
The gate SHALL skip the comparison, a lemma or the theorem while the record holds it and every file it rests on, every file of the
shared library, the listed axioms, the list of refused errors and the versions of its tools are those the record names. It SHALL NOT start Rocq for it.

#### Scenario: Nothing changed
- **WHEN** the gate runs on a folder whose record is current
- **THEN** it compiles nothing, reports every lemma as known, and exits 0

#### Scenario: One conjunct changed
- **WHEN** one conjunct of the invariant changes
- **THEN** the gate runs that conjunct's lemmas and those that rest on the whole invariant, and no other lemma

#### Scenario: The library changed
- **WHEN** a file of the shared library is changed, added or removed
- **THEN** the gate runs every lemma, the comparison and the theorem

#### Scenario: The specification changed and its translation did not
- **WHEN** a comment in the TLA+ specification changes
- **THEN** the gate runs the comparison and no lemma

### Requirement: Attempts in order
The gate SHALL try a lemma's attempts in the numeric order of their folders `attempt<n>`, stop at the first that Rocq
accepts, and record that one alone.

#### Scenario: A later attempt proves the lemma
- **WHEN** `attempt1/L.v` is refused and `attempt2/L.v` is accepted
- **THEN** the record holds `attempt2/L.v`, and the next run tries neither

### Requirement: Capped runs that leave no process behind
The gate SHALL kill every process a lemma's compilation started when their memory together exceeds the memory cap or the
run exceeds the time cap. When the gate itself ends, for whatever reason, no process of its runs SHALL remain.

#### Scenario: A lemma exceeds the memory cap
- **WHEN** a lemma's processes together exceed the memory cap
- **THEN** they are killed, the lemma is reported as capped by memory, and it is not recorded

#### Scenario: The gate is killed
- **WHEN** the gate is ended by SIGINT or SIGKILL while lemmas compile
- **THEN** no process of these compilations remains

### Requirement: Only closed proofs are recorded
The gate SHALL record a lemma only when Rocq compiled it and `Print Assumptions` reports it closed under the global context
or resting only on axioms that `rocq-axioms.txt` lists. It SHALL report a capped lemma as unknown, never as refused.

#### Scenario: An Admitted lemma
- **WHEN** a lemma file compiles and its lemma ends in `Admitted`
- **THEN** the lemma is reported as open and is not recorded

#### Scenario: A capped or refused lemma
- **WHEN** a lemma is refused by Rocq or capped
- **THEN** the record holds no line for it

### Requirement: Pinned Rocq version
The gate SHALL compare the installed Rocq with the version in `rocq-version` at the root, and exit 2 without compiling
anything when they differ.

#### Scenario: Version mismatch
- **WHEN** `rocq --version` reports another version than the pinned one
- **THEN** the gate names both and exits 2

### Requirement: Planted errors are refused
`gate --self-test` SHALL run every case of `conformance/refused/rocq.txt`, errors in a translation, in a proof, and in
a hand-written `Exec.v` (`hand-shadowed-spec`, `hand-same-omits-var`, `hand-weaker-complete`, `hand-admitted-eventx`),
and fail unless each ends in the outcome the list names. The list, the fixtures and the gate SHALL hold the same cases.

#### Scenario: A weakened gate
- **WHEN** the gate lacks the check that refuses a planted case
- **THEN** `gate --self-test` fails and names the case

#### Scenario: Hand-written Exec.v planted errors
- **WHEN** `gate --self-test` runs the 4 `hand-*` cases listed in `conformance/refused/rocq.txt`
- **THEN** `hand-shadowed-spec`, `hand-same-omits-var`, and `hand-weaker-complete` end as `executable refused`, and `hand-admitted-eventx` ends as `executable open`

### Requirement: The gate on another root
With `--root DIR` the gate SHALL take the proofs, `rocq-version`, `rocq-axioms.txt`, the list of refused errors and the
build folder from DIR, and the shared library from `--library`. It SHALL refuse a root whose list differs from
UltraState's.

#### Scenario: Another repository
- **WHEN** the gate runs with `--root` set to another repository and `--library` to the library of an UltraState checkout
- **THEN** it reads and writes that repository's records only

### Requirement: Build output outside the sources
The gate SHALL write compiled files into the build folder and none beside a source.

#### Scenario: After a run
- **WHEN** the gate has compiled lemmas
- **THEN** neither the proof folder nor the library holds a compiled file

### Requirement: Hand-written executable form claim
For a `source rocq` folder containing `rocq/Exec.v`, the gate SHALL require and decide `Exec.v` as one claim,
`executable` (selectable alone with `--only executable`, where exit status follows the requested claim alone;
`Plan::read` keeps `Exec.v` with `is_lemma = false` and `ClaimName::Executable::members()` holds `Exec`).
`RocqRecord::proved()` SHALL require both `Theorem` and `Executable` when `rocq/Exec.v` exists, and
`RocqProof::compare()` SHALL report an existing record lacking `executable` as `Stale`. The gate SHALL obtain
`Proof.Spec.State` only after `Spec.vo` compiles in `BuildFolder`, by invoking pinned `rocq` via `RocqTool` (scrubbing
`ROCQPATH`/`COQPATH`) under `Caps` via `Runner` (never by parsing raw `Spec.v` text), and SHALL refuse a `State` that
is not a record, has parameters, has no variables, or has a variable whose type is neither a plain value nor a set
`T -> Prop`. The gate SHALL compile an isolated probe file importing neither `Spec` nor `Exec` (referencing every
specification and executable symbol by full name) that proves all 9 obligations for every `C : Proof.Spec.Constants`:
`init_ok`, `next_sound`, `next_complete`, `<Property>_ok` per property, `den` equations per field, `Same` projections
per field, `Next_same`, `<Property>_same`, and `<Property>_explored` with `ReachableX` expanded explicitly as
`Reachable (fun x => x = initX) (fun x y => In y (nextX x))`. Each obligation SHALL be closed or rest only on axioms in
`rocq-axioms.txt`. The gate SHALL NOT require `NodeEq`, `Message_eqb`, or `AssumptionsX` in a hand-written `Exec.v`,
and SHALL leave `source rocq` folders without `Exec.v` unchanged.

#### Scenario: Hand-written lease executable form passes
- **WHEN** `scripts/rocq-gate.sh conformance/fixtures/rocq/lease --only executable` runs
- **THEN** the gate prints `Proof.Spec.State`, proves all 9 obligations in the isolated probe, checks `Print Assumptions`, and exits 0

#### Scenario: Folder without Exec.v
- **WHEN** a `source rocq` folder contains no `rocq/Exec.v`
- **THEN** the gate proves the folder as before and records no `executable` claim

#### Scenario: Shadowed Spec.Next in Exec.v
- **WHEN** `Exec.v` defines its own `Next` without an event and proves theorems against it
- **THEN** the isolated probe referencing `Proof.Spec.Next` fails and refuses the `executable` claim

#### Scenario: Same omits a state variable
- **WHEN** `Same` in `Exec.v` leaves out a variable of `State`
- **THEN** the gate's projection statement for that variable fails and refuses the `executable` claim

#### Scenario: Weaker next_complete theorem
- **WHEN** `next_complete` proves completeness only for listed events instead of `Proof.Spec.Next`
- **THEN** the gate's `next_complete` statement fails and refuses the `executable` claim

#### Scenario: Admitted lemma inside EventX
- **WHEN** `Exec.v` rests on an admitted lemma for an incomplete `EventX`
- **THEN** `Print Assumptions` reports the claim open and the gate does not record it

#### Scenario: Hand-written Exec.v added after existing receipt
- **WHEN** `rocq/Exec.v` is added to a `source rocq` folder whose existing `rocq.receipt.md` has no `executable` claim
- **THEN** `RocqProof::compare()` reports the record `Stale` and `RocqRecord::proved()` returns false until `executable` is proved

#### Scenario: Invalid State shape
- **WHEN** `Proof.Spec.State` is not a record, takes parameters, has no fields, or contains a function to `Node`
- **THEN** the gate refuses the `executable` claim before running the 9-statement probe

