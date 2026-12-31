## MODIFIED Requirements

### Requirement: Rocq proof records
A Rocq proof record SHALL name, for the comparison, each proved lemma, the theorem, and (for a `source rocq` folder
with `rocq/Exec.v`) the `executable` claim after the theorem, every file it rests on by SHA-256 (including `Exec.v`),
and SHALL name every file of the shared library by SHA-256, the versions of Rocq and `tla-rs`, the listed axioms and
`conformance/refused/rocq.txt`. It SHALL be sealed like every record. `check` and `stale` SHALL compare it with the checkout
without running Rocq or `tla-rs`. No line SHALL record a failure or a run stopped by a cap.

#### Scenario: A current record
- **WHEN** nothing the record names changed
- **THEN** `check` reports it current

#### Scenario: The shared library changed
- **WHEN** a file of the shared library changes, is added or is removed
- **THEN** `check` reports the record stale and names the file

#### Scenario: No library to compare with
- **WHEN** `check --root` runs on another repository without `--library`
- **THEN** it reports the Rocq record stale and gives this reason

#### Scenario: The list of refused errors is stricter
- **WHEN** `conformance/refused/rocq.txt` gains a line
- **THEN** every Rocq record is stale, and no TLAPS record is

#### Scenario: Hand-written Exec.v changed or newly added
- **WHEN** `rocq/Exec.v` changes or is newly added in a `source rocq` folder whose record lacks or seals an older `executable` claim
- **THEN** `check` reports the record stale and names `Exec.v` (or the missing `executable` claim)
