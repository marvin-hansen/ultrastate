# rocq_generation Specification

## Purpose
Generate Rocq translations, executable forms, tactics, lemmas, and safety theorems from TLA+ specifications and their inductive invariants.
## Requirements
### Requirement: Rocq text from the specification and its invariant
`rocq_gen` SHALL write, from a TLA+ specification, its inductive invariant and the list of properties to prove, the
translation, its executable form, the tactic for this specification, the lemmas and the theorem. The same input SHALL give
the same text. A person SHALL NOT need to write Rocq for a specification whose lemmas the tactic proves.

#### Scenario: raft_transfer
- **WHEN** `rocq_gen` runs on `raft_transfer` with its invariant
- **THEN** Rocq accepts every generated lemma and the theorem, and no file in the proof was written by hand in Rocq

#### Scenario: The output is not what the generator writes
- **WHEN** a generated file was edited and `rocq_gen --check` runs
- **THEN** it names the file, exits with an error and changes nothing

### Requirement: Proofs for every size
The generated text SHALL keep the specification's constants symbolic. No number from a configuration SHALL appear in it.

#### Scenario: Another configuration
- **WHEN** a configuration's sizes change
- **THEN** the generated translation, lemmas and theorem do not change

### Requirement: Step stays a program
The generated `InitNode`, `Step` and the definitions they use SHALL be computable and free of propositions, and each type
SHALL come with a predicate that states the domain of every field.

#### Scenario: Step is computed
- **WHEN** Rocq evaluates the translated `Step` on a node and an event
- **THEN** it yields the next node and the messages, without an axiom or a proof in the way

### Requirement: A construct without a rule is refused
`rocq_gen` SHALL refuse a specification that uses a construct it has no rule for, name the construct and its place, and
write nothing.

#### Scenario: An unknown construct
- **WHEN** `Step` uses an operator that no rule translates
- **THEN** `rocq_gen` names it with module, line and column, and the folder is as before

### Requirement: Clusters and single machines
`rocq_gen` SHALL translate a cluster of nodes that exchange messages, with history variables, and a single machine given by
`InitNode` and `Step` alone.

#### Scenario: A single machine
- **WHEN** a specification has a `Step` and no cluster
- **THEN** the theorem speaks of every state that steps by any sequence of its events reach

### Requirement: One lemma per conjunct and kind of event
The generator SHALL split the invariant into conjuncts and write one lemma for each conjunct at the initial state and at
each kind of event, a kind for each type of message. Each lemma SHALL have a first attempt from the typing facts and its own
conjunct and a second from the whole invariant, both with the same conclusion.
That the invariant implies a property SHALL be a lemma too, attempted once from the whole invariant.

#### Scenario: A failure names its cause
- **WHEN** a conjunct is not preserved by one type of message
- **THEN** exactly the lemma of this conjunct and this message stays unproved

### Requirement: Lemmas by hand
A file `hand/<Lemma>.v` SHALL take the place of the generated attempts at that lemma, and SHALL be accepted only with the
generated conclusion. The generator SHALL leave hand-written files untouched and refuse one that names no generated lemma.

#### Scenario: A conjunct was renamed
- **WHEN** `hand/` holds a lemma of a conjunct that the invariant no longer has
- **THEN** `rocq_gen` names the file and exits with an error

### Requirement: The invariant is tried on small models first
Before it writes, `rocq_gen` SHALL check at the listed configurations that the initial states satisfy the invariant and that
no compared step from a state that satisfies it breaks a conjunct.

#### Scenario: A conjunct that a step breaks
- **WHEN** a state satisfies the invariant and one of its successors does not
- **THEN** `rocq_gen` names the conjunct, the event and the state, and writes nothing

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

