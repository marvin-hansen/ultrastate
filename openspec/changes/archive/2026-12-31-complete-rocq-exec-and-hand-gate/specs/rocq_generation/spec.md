## ADDED Requirements

### Requirement: Executable simulation and exploration theorems
Generated `Exec.v` SHALL prove `Next_same`, `<Property>_same`, and `<Property>_explored` for every size, linking
`ReachableX` (states reachable from `initX` via `nextX`) to `Reachable Init Next`. When a property indexes a state
function by an expression that is not a variable bound in the property (such as `nodes[nodes[p].heard]`), `rocq_gen`
SHALL omit `<Property>_same` and `<Property>_explored` and emit an explanatory comment in their place.

#### Scenario: Cluster or single-machine property over bound indices
- **WHEN** `rocq_gen` generates `Exec.v` for a specification whose properties index state functions only by bound variables
- **THEN** `Exec.v` defines and proves `Next_same`, `<Property>_same`, and `<Property>_explored` for each property

#### Scenario: Property indexing a state function by a non-bound expression
- **WHEN** a property reads `nodes[nodes[p].heard]`
- **THEN** `Exec.v` omits `<Property>_same` and `<Property>_explored` for that property and emits a comment explaining why

### Requirement: Executable state domain predicate StateXOK
Generated `Exec.v` SHALL define `StateXOK (sx : StateX) : Prop` as one conjunction of unfolded `TypeOK_v (den sx)` in
the field order of `State`, covering `NodeOK` for nodes, `MessageOK` for network messages, and element bounds (plus
sequence length for sequences) for histories. `rocq_gen` SHALL refuse a state variable for which `TypeOK` lacks a
`v \in S` or `v \subseteq S` conjunct. When `proof.txt` omits `invariant`, `rocq_gen` SHALL read `TypeOK` directly
from the TLA+ module and write `Spec.v`, `Exec.v` (including `StateXOK`), and comparison cases without lemmas.

#### Scenario: Every state variable has a TypeOK conjunct
- **WHEN** `rocq_gen` runs on a specification whose `TypeOK` bounds every variable of `State`
- **THEN** `Exec.v` defines `StateXOK` with one unfolded conjunct per variable in `State` order

#### Scenario: State variable missing from TypeOK
- **WHEN** a state variable has no `v \in S` or `v \subseteq S` conjunct in `TypeOK`
- **THEN** `rocq_gen` refuses the specification, names the variable, and writes nothing

#### Scenario: Translation-only proof.txt without invariant
- **WHEN** `proof.txt` has no `invariant` line
- **THEN** `rocq_gen` reads `TypeOK` from the TLA+ module and writes `Spec.v`, `Exec.v` with `StateXOK`, and cases, with no lemma files

### Requirement: Optional computed stillness predicate stillX
When `rocq/core.txt` declares `still computed` for a cluster specification, generated `Exec.v` SHALL emit `stillX`
(deciding whether every offered event that leaves the node unchanged and sends no message lacking from the network
leaves each history variable unchanged) and `stillX_ok`. `rocq_gen` SHALL refuse `still computed` on a single machine
or when a history variable's update cannot be decided.

#### Scenario: Cluster declaring still computed
- **WHEN** `rocq/core.txt` declares `still computed` for a cluster with decidable history updates
- **THEN** `Exec.v` defines `stillX` and proves `stillX_ok`

#### Scenario: Single machine declaring still computed
- **WHEN** `rocq/core.txt` declares `still computed` for a single machine
- **THEN** `rocq_gen` refuses the declaration and writes nothing

#### Scenario: History update cannot be decided
- **WHEN** `rocq/core.txt` declares `still computed` for a cluster with an undecidable history update
- **THEN** `rocq_gen` refuses the specification and writes nothing
