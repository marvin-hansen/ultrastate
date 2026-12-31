## MODIFIED Requirements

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
