## MODIFIED Requirements

### Requirement: A covering search
The crate SHALL offer a search that keeps, of the states with equal *control*, only those that no other kept state
*covers*. The model SHALL give the control of a state, whether one state covers another of equal control, and for each
property whether it is *preserved*: when it holds in a state, it holds in each state that one covers. The documentation
SHALL state what a model must satisfy for the result to be sound, and that the search does not check it.

The search SHALL compare controls whole, not by fingerprint. It SHALL store each control once, avoid cloning full
states on expansion, reuse action scratch buffers, and order each control's antichain bucket by descending `rank` so
impossible subsumption checks are skipped. It SHALL support single-threaded execution, sharded multi-threaded
execution via `CoveringSearch::threads(n)`, and optional symmetry reduction via `Representative`.

It SHALL report a violation of any property in a kept state, with a path to it. When it completes without one, it
SHALL report the preserved properties as covered and SHALL name every other property as not covered. It SHALL count the
states kept, visited, and expanded, and SHALL NOT call them the reachable states. A run ended by a bound SHALL fail and
name the bound. A model with an `eventually` or a `sometimes` property, or with fairness, SHALL be refused.

#### Scenario: Every reachable state is covered
- **WHEN** a model that satisfies the conditions is explored in full and by the covering search
- **THEN** each reachable state is covered by a kept state, and each kept state is reachable

#### Scenario: A kept state is overtaken
- **WHEN** the search reaches a state that covers one it kept and has not expanded
- **THEN** it drops the earlier state without expanding it

#### Scenario: A property that is not preserved
- **WHEN** the search completes on a model with a property declared as not preserved, and no kept state violates it
- **THEN** the report names the property as not covered, and does not say that it holds

#### Scenario: A violation
- **WHEN** a kept state violates a property, preserved or not
- **THEN** the report names the property and gives a path that leads from an initial state to that state

#### Scenario: A property about behaviours
- **WHEN** the model has an `eventually` property
- **THEN** the search is refused before it starts, and the error names the property

#### Scenario: A model that breaks the conditions
- **WHEN** a model's step depends on the part of the state that the order compares
- **THEN** the comparison with the full exploration, which the tests of the search make, fails

## ADDED Requirements

### Requirement: Multi-threaded covering search
`CoveringSearch::threads(n)` SHALL shard controls across `n` worker threads by hashing `Control`, giving each worker
exclusive ownership of its shard's antichains and rank-ordered queue. Workers SHALL exchange cross-shard successors in
batched queues and terminate only when all queues and in-flight batches are empty. Worker panics SHALL fail the search
with `SweepError::Panicked`, and `max_states` and `timeout` bounds SHALL stop all workers and report the bound.

#### Scenario: Multi-threaded parity with single-threaded search
- **WHEN** a model is explored with `threads(1)` and with `threads(4)`
- **THEN** both runs return equivalent kept sets, identical preserved-property classifications, and identical violated
  preserved properties (non-preserved properties stay in `not_covered` or `violations`, never `covered`)

#### Scenario: A worker thread panics
- **WHEN** a model panics inside one worker thread during a multi-threaded covering search
- **THEN** the search stops and returns `SweepError::Panicked`

#### Scenario: A bound ends a multi-threaded run
- **WHEN** the aggregate visited states reach `max_states` or elapsed time reaches `timeout`
- **THEN** all workers stop and the search returns `SweepError::Bounded` naming that bound

### Requirement: Covering search with symmetry
For a model whose state implements `Representative`, `CoveringSearch` SHALL offer opt-in symmetry composition that
canonicalizes initial states and in-bounds successors before computing `control`, `covers`, and property checks. The
documentation SHALL state that symmetry must preserve `covers`, preserve every `preserved` property, and commute with
transitions up to covering. Symmetry with fairness or non-`always` properties SHALL be refused.

#### Scenario: Symmetry reduces distinct controls
- **WHEN** a model with interchangeable values is run with covering and symmetry enabled
- **THEN** every un-symmetrized reachable state has its representative covered by a kept state, and every kept state is
  reachable

#### Scenario: Symmetry refused with fairness
- **WHEN** a model declaring fairness enables covering search with symmetry
- **THEN** the search is refused before expansion starts
