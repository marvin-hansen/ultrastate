# rocq_translation Specification

## Purpose
Compare generated Rocq translations against TLA+ specifications evaluated by tla-rs across initial states, steps, cluster successors, assumptions, and properties.
## Requirements
### Requirement: The translation agrees with the specification
The generated translation SHALL be compared with its TLA+ specification as `tla-rs` evaluates it, on `InitNode`, `Step`,
`Init`, the full set of successors under `Next` with the network and every history variable, the assumptions on the constants
and the truth value of each property. The expected values SHALL come from `tla-rs` alone, and Rocq SHALL compute the
translation's. One disagreement SHALL refuse the translation.

#### Scenario: A guard is reversed
- **WHEN** the translation's `Step` tests `<` where the specification has `<=`
- **THEN** the comparison fails

#### Scenario: A history variable is not updated
- **WHEN** the translation's `Next` leaves a history variable unchanged that the specification updates
- **THEN** the comparison fails, though every case of `Step` agrees

#### Scenario: An action is missing
- **WHEN** the translation's `Next` lacks one action of the specification
- **THEN** the comparison fails

#### Scenario: An assumption is stronger
- **WHEN** the translation assumes more of a constant than the specification does
- **THEN** the comparison fails at a configuration that the specification admits

### Requirement: The cases tell a wrong translation apart
`rocq_gen` SHALL refuse to write cases in which an arm of `Step` or an action of `Next` is never taken or never disabled, in
which a property is never false or never true, in which the assumptions never hold, or whose configurations give a constant
one value only. A conjunct of a property that no case shows false by itself SHALL be reported.

#### Scenario: A property translated as True
- **WHEN** the translation states a property as `True`
- **THEN** the comparison fails, on a state in which the property is false

#### Scenario: A number in the place of a constant
- **WHEN** the translation uses 3 where the specification has `N`
- **THEN** the comparison fails at the configuration in which `N` is not 3

#### Scenario: Only reachable states
- **WHEN** no chosen state makes a property false
- **THEN** `rocq_gen` names the property and writes no cases

### Requirement: The executable form is proved, not trusted
Where the translation states sets or `Next` as propositions, the comparison SHALL compute with an executable form that Rocq
has proved equivalent to them for every size. The gate SHALL state these equivalences itself, including `Next_same`,
`<Property>_same` and `<Property>_explored` for every property of `proof.txt` not skipped due to non-bound indexing,
and — when `proof.txt` declares an `invariant` so `out/inv/TypeOK_*.v` units exist — proving by `reflexivity` (with
those `TypeOK_*` units added to `probe_needs`) that `StateXOK sx` equals the conjunction of `TypeOK_v (den sx)` in
`State` field order. In translation-only mode (no `invariant`, no `out/inv/`), the gate SHALL omit the `TypeOK_v`
reflexivity tie because `Spec.v` defines no `TypeOK_v`.

#### Scenario: The executable form differs
- **WHEN** the executable form follows the specification and the propositions do not
- **THEN** the gate refuses the translation, as the equivalence it states is not proved

#### Scenario: StateXOK narrows or widens a domain
- **WHEN** `proof.txt` declares an `invariant` and `StateXOK` in `Exec.v` states a narrower or wider domain for a state variable than `TypeOK_v (den sx)`
- **THEN** the gate's `reflexivity` check fails and refuses the translation

#### Scenario: Translation-only mode without invariant
- **WHEN** `proof.txt` omits `invariant` so no `out/inv/TypeOK_*.v` exists
- **THEN** the gate omits the `TypeOK_v` reflexivity tie while still probing the remaining equivalences and `Next_same`

#### Scenario: Generated Next_same or property exploration theorem broken
- **WHEN** a generated `Exec.v` breaks `Next_same` or omits `<Property>_explored` for a bound-index property
- **THEN** `probe/equivalences.rs` fails compilation and refuses the translation

### Requirement: The comparison is current and its reach is stated
The record of a proof SHALL name the TLA+ modules and configurations of the comparison by SHA-256, the version of `tla-rs`,
and the number of cases compared and of pairs left out. It SHALL NOT claim agreement for a size that was not compared.

#### Scenario: The specification changed
- **WHEN** a module of the TLA+ specification changes after the comparison
- **THEN** the record is stale, and the gate refuses the old cases

