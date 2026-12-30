# covering_certificates Specification

## Purpose
Independent verification of covering-search certificates in `ultrastate_sweep`, checking initial coverage, successor coverage, property preservation, stillness, and symmetry canonicality over `kept()` without trusting frontier order, pruning, or concurrency.
## Requirements
### Requirement: Independent covering certificate verification
`CoveringReport::verify` SHALL verify `report.kept()` independently of `CoveringSearch`'s frontier, rank order,
pruning, and threading. It SHALL check that:
1. every kept state lies within the model's boundary and satisfies `is_still`;
2. every in-bounds initial state is covered by a kept state of equal control;
3. every in-bounds successor of every kept state is covered by a kept state of equal control;
4. every property in `covered()` is an `always` property of the model and holds on every kept state (models declaring
   fairness are refused).

When symmetry is enabled, `verify` SHALL canonicalize initial states and successors with `Representative` before
matching kept states, and SHALL verify that each kept state is already canonical. Controls SHALL be compared whole,
never by fingerprint.

#### Scenario: Valid covering report passes verification
- **WHEN** `CoveringSearch` completes on a sound model and `report.verify(&model)` runs
- **THEN** verification succeeds with `Ok(())`

#### Scenario: Valid covering report with symmetry passes verification
- **WHEN** `CoveringSearch` completes with symmetry enabled on a model satisfying the symmetry conditions and
  `report.verify(&model)` runs
- **THEN** verification succeeds with `Ok(())`

### Requirement: Planted invalid certificates are refused
`CoveringReport::verify` SHALL fail with an error naming the failed check and offending state whenever a certificate
omits coverage of an initial state, omits coverage of a successor, or contains a kept state violating a `covered()`
property. Each planted invalid certificate SHALL be tested and listed in `conformance/refused/covering.txt`.

#### Scenario: Missing initial state
- **WHEN** the kept state covering an initial state is dropped from the certificate
- **THEN** `verify` fails and reports the uncovered initial state

#### Scenario: Missing successor
- **WHEN** a kept state covering a reachable successor is dropped from the certificate
- **THEN** `verify` fails and reports the uncovered successor

#### Scenario: Violated preserved property
- **WHEN** a kept state in a report claiming no violations breaks a property listed in `covered()`
- **THEN** `verify` fails and names the violated property

