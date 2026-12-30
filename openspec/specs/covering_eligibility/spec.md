# covering_eligibility Specification

## Purpose
Static analysis in `ultrastate_tla` determining whether a cluster specification satisfies the monotonic-network, `Step`-independence, and history-stuttering conditions for covering search, and partitioning its `always` claims into `preserved` and `not_covered`.
## Requirements
### Requirement: Static covering-eligibility analysis
`ultrastate_tla` SHALL provide a static covering-eligibility check over `ClusterShape` and the resolved TLA+ AST. A
cluster SHALL be eligible for monotonic-network covering search only when:
1. `net` is initialized to `{}` and updated in `Take` solely by monotonic union with sent messages;
2. `Step` and all operators it calls do not reference `net`;
3. every history variable's update in `Take` does not reference `net`, and either is syntactically guaranteed to
   leave the history unchanged whenever `r.node = nodes[p]` (`Stuttering::Always`) or does not read `e`, `r.out`, or
   bare `r` (`Stuttering::Checked`, requiring runtime `Covering::is_still` verification on every kept state).

For each `always` claim, the check SHALL determine whether the claim or any operator it calls references `net`. Claims
that do not reference `net` SHALL be classified as `preserved`; claims that do reference `net` SHALL be excluded from
`preserved` and reported as `not_covered`. Duplicate claim names SHALL be deduplicated. The check inspects module-level
definitions, not configuration replacements.

#### Scenario: Eligible cluster with net-independent claims
- **WHEN** the eligibility check runs on `election`, `paxos_single`, `paxos_multi`, or `vsr`
- **THEN** the cluster is accepted as eligible (`Always` for `election`, `paxos_single`, `paxos_multi`; `Checked` for
  `vsr`) and all safety claims that do not read `net` are listed in `preserved`

#### Scenario: Claim reading net is excluded from preserved
- **WHEN** an otherwise eligible cluster declares an `always` claim that reads `net`
- **THEN** the cluster stays eligible, and the check places that claim in `not_covered` instead of `preserved`

### Requirement: Planted eligibility violations are refused
The eligibility check SHALL refuse any cluster violating monotonicity, `Step` independence from `net`, history
independence from `net`, or history independence from `e`/`r.out`/bare `r` without a stuttering guard, naming the
offending variable or operator and its source location. Each planted violation SHALL be tested and listed in
`conformance/refused/covering.txt`.

#### Scenario: Step reads net
- **WHEN** `Step` or an operator called by `Step` references `net`
- **THEN** the check refuses covering and names the offending operator and location

#### Scenario: History variable reads net
- **WHEN** a history variable's update in `Take` references `net`
- **THEN** the check refuses covering and names the history variable and location

#### Scenario: History variable changes on stuttering step via event or outbox
- **WHEN** a history variable's update in `Take` reads `e`, `r.out`, or bare `r` without a guard proving `h' = h` when
  `r.node = nodes[p]`
- **THEN** the check refuses covering and names the history variable and location

#### Scenario: Non-monotonic net update
- **WHEN** `Take` removes a message from `net` or replaces `net` without preserving existing elements
- **THEN** the check refuses covering and names `net` and its update location

