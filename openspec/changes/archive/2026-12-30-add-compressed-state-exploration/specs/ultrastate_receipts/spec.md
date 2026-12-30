## ADDED Requirements

### Requirement: Covering exploration records and dedicated refusal list
Covering runs SHALL record their planted negative tests in a dedicated list, `conformance/refused/covering.txt`,
separate from `conformance/refused/checks.txt`. Adding lines to `conformance/refused/covering.txt` SHALL NOT invalidate
existing committed full-exploration receipts.

`ultrastate_receipts` SHALL support `"covered"` exploration records that name the specification inputs, configuration,
`kept`, `visited`, `expanded`, `controls`, `depth`, `preserved`, `not_covered`, `threads`, `symmetry`, certificate
verification status, and the SHA-256 of `conformance/refused/covering.txt`. A `"covered"` record SHALL NOT label
`kept` or `visited` as full reachable `"states"`, and SHALL state that covering does not verify liveness/fairness,
`edges` against `tla-rs`, or shortest counterexamples.

#### Scenario: Existing full receipts remain current
- **WHEN** `conformance/refused/covering.txt` is added or extended while `conformance/refused/checks.txt` is unchanged
- **THEN** `make check-receipts` reports all committed full-exploration receipts as still current

#### Scenario: Covered record differs from a full receipt
- **WHEN** a `"covered"` record is written and checked by `ultrastate_receipts`
- **THEN** it reports `kept`/`visited`/`expanded`/`controls`, names `conformance/refused/covering.txt`, and is stale
  if `covering.txt` or a named specification input changes

#### Scenario: Edited covered record is refused
- **WHEN** a `"covered"` record is edited by hand
- **THEN** `ultrastate_receipts` flags it as edited, matching the sealing rules of existing records
