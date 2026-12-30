# Overview

Generate the core of an algorithm or protocol as Rust from a machine-verified specification, so that the Rust code is equivalent to the verified specification. This moves the effort to the design stage, where a change is cheap.

The second stage tests the generated crate exhaustively: `ultrastate_sweep` explores every reachable state within the declared input bounds, and `ultrastate_statechart`'s coverage shows which of the state machine's transitions the exploration took. This catches what the specification cannot see, such as stack overflows or exhausted recursion.

## Building and Running

Prefer per-crate commands during development (`cargo build -p <crate>`, `cargo test -p <crate>`). Run repo-wide targets when a change set is complete:

* `make build`: Builds the workspace incrementally
* `make test`: Runs all workspace tests (slow)
* `make check-receipts`: Compares each receipt and proof record with the files it names (fast; runs no check)
* `make fix`: Runs `clippy --fix` and fails on any remaining warnings, matching CI
* `make format`: Formats all code with `cargo fmt`

## Code Conventions

* Allocate memory during construction; nothing allocates on the data path after setup.
* Keep files under roughly 400 lines; split by responsibility before that.
* Include the Apache 2.0 header on every source file (`scripts/license-headers.py`).
* Use static dispatch; avoid `dyn`, trait objects, and dynamic dispatch.
* Public types: keep all fields private and expose constructors, getters, and setters as needed. Private types may use public fields within their module scope.
* Do not use a `prelude` module.

## Code Documentation

1. Document what the code does, never its history or justification.
2. Use clear, exact language and verify each statement against the actual code.
3. Explain only non-obvious aspects or decisions.

Use `@docs/writting_guides/ParamedicEditing.md` as the editing guide for clarity.

## Testing

* Aim for near-100% test coverage of added or edited files, skipping only unreachable code.
* Never fix a test to make a broken or incorrect API pass. If a cleaner architecture is needed, update the API and its tests together; if a bug requires a large breaking refactor, ask how to proceed.

### Closing a hole in a check

When a check accepts an error it should refuse:

1. Plant the error in a test and see it pass the check.
2. Correct the check until it refuses the error.
3. List the error in `conformance/refused/`: `checks.txt` for receipt checks, `covering.txt` for covering checks, `gate.txt` for the conformance gate, `proofs.txt` for the TLAPS proof gate, `rocq.txt` for the Rocq proof gate.

A receipt names the SHA-256 of its list, so the new line makes stale every receipt that the weaker check wrote.

### Mutation testing

`scripts/mutants.sh` runs `cargo mutants` to verify that tests pin decisions in numeric kernels, tolerance gates, and index arithmetic.

* Equivalent mutants belong in `.cargo/mutants.toml`, each with the measurement that settles it. Any unlisted survivor is a gap.
* Escape regex metacharacters (`+`, `*`, `||`) in `.cargo/mutants.toml` and verify with the `comm` check in that file so each entry matches only the intended mutant. Where no single-mutant pattern exists, document the equivalence in prose and leave the mutant in the report.

## Module and Test Layout

Each crate follows this structure:

* `src/errors/mod.rs` — one file per error type
* `src/traits/mod.rs` — one file per trait
* `src/types/mod.rs` — one file (or folder module) per type
* `src/extensions/mod.rs`, `src/utils/mod.rs` — optional trait defaults and utilities
* `src/utils_tests/mod.rs` — shared test helpers

One type, one module:

* Small types (< ~25 lines): `src/types/<type_name>.rs`
* Larger types: `src/types/<type_name>/mod.rs` for definition and constructors, with trait groups in separate files (e.g. `<type_name>_debug.rs`, `<type_name>_part_eq.rs`).

Export all public errors, traits, and types from `src/lib.rs`, keeping internal modules private. Import from the crate root (e.g. `use ultrastate_statechart::Graph;`).

Mirror the `src/` tree under `tests/` with `<name>_tests.rs` (e.g. `tests/errors/normal_error/normal_error_tests.rs`), registering every test module in its parent `mod.rs` with `#[cfg(test)]`.
