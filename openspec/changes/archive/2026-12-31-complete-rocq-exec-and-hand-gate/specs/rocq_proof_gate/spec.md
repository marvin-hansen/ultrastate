## ADDED Requirements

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

## MODIFIED Requirements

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
