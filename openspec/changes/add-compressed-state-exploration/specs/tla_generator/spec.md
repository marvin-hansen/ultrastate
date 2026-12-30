## ADDED Requirements

### Requirement: Bitset superset on MessageSet
Generated cluster crates SHALL provide `MessageSet::is_superset(self, other: Self) -> bool` as a word-wise bitwise
comparison over the bitset words. It SHALL remain `no_std`, allocate nothing, and contain no panic path.

#### Scenario: Superset check matches set inclusion
- **WHEN** `MessageSet::is_superset` runs on subsets and supersets spanning multiple `u64` words
- **THEN** it returns `true` if and only if every bit set in `other` is set in `self`

### Requirement: Generated Covering implementation and cover check mode
When `ultrastate_tla`'s static eligibility check accepts a cluster, `gen` SHALL emit `impl Covering for <Model>` in the
generated check crate with `Control` holding `nodes` and all history fields, `covers(a, b)` calling
`a.net().is_superset(b.net())`, `rank(s)` returning `s.net().len()`, and `preserved()` returning the eligible `always`
claims. When the cluster is ineligible, `gen` SHALL omit `impl Covering`.

Generated `<name>_check` binaries SHALL provide `CheckMode::Cover` accepting `--threads=<n>`, `--verify-certificate`,
and `--compare` (running full BFS alongside covering search to assert zero uncovered reachable states, zero
unreachable kept states, and identical violated property names). Existing check modes (`alpha`, `obligation_steps`,
`steps`, `edges`, `receipt`) SHALL remain unchanged.

#### Scenario: Eligible cluster generates cover mode
- **WHEN** `gen` generates a check crate for `vsr`
- **THEN** the crate compiles with `impl Covering`, runs `cover --threads=<n> --verify-certificate`, and passes
  `--compare` on small models

#### Scenario: Ineligible cluster refuses cover mode
- **WHEN** a cluster fails the static eligibility check and `cover` mode is requested
- **THEN** `gen` omits `impl Covering` and the check crate refuses the `cover` run with the eligibility reason

#### Scenario: Planted error in generated Covering or is_superset
- **WHEN** a test drops a history field from `Control` or flips a bit check in `MessageSet::is_superset`
- **THEN** `--compare` or the `is_superset` unit test fails and refuses the crate
