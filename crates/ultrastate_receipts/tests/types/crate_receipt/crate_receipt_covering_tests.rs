// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use ultrastate_receipts::{CrateReceipt, Record, Status, CHECKS, COVERING};

use crate::utils_tests::toy_checkout::{FAR, OTHER, PLAIN, TOY};
use crate::utils_tests::ToyCheckout;

const COV: &str = "examples/toy/out/toy_cov.covering.md";

fn valid_covering_body(checkout: &ToyCheckout) -> String {
    let lines: Vec<String> = CrateReceipt::new(checkout.root().join(COV))
        .checkout("MCFar.cfg", checkout.root())
        .unwrap()
        .into_iter()
        .map(|((kind, name), value)| {
            format!(
                "- {kind} `{name}`: `{}`",
                value.unwrap_or_else(|| "c".repeat(64))
            )
        })
        .collect();
    format!(
        "# Covering exploration of `toy_cov`\n\
\n\
## Model\n\
\n\
- Configuration: `MCFar.cfg`, root module `MCFar`\n\
- Bounds: N = 3\n\
\n\
## Claims\n\
\n\
- **Covering exploration.** `ultrastate_sweep` ran covering search: 10 kept, 25 visited, 18 expanded, 4 controls, 20 steps, depth 6.\n\
- **Preserved (covered).** `Safe` holds under covering.\n\
- **Not covered.** `Sent`.\n\
\n\
## Not claimed\n\
\n\
- Liveness or fairness properties: covering checks `always` properties only.\n\
- `edges` against `tla-rs`.\n\
- Shortest counterexamples: covering does not guarantee minimal trace length.\n\
- Full reachable state count: `kept` and `visited` are covering counts.\n\
\n\
## Sources\n\
\n\
{}\n\
\n\
## Run\n\
\n\
- Threads: 4\n\
- Symmetry: no\n\
- Certificate: verified (0.012 s)\n\
- Compare: 42 full, 0 uncovered, 0 unreachable\n\
- cover: 0.5 s\n\n",
        lines.join("\n")
    )
}

fn write_covering(checkout: &ToyCheckout, body: &str) {
    let _file = checkout.put(COV, &Record::seal(body).unwrap());
}

fn compare_cov(checkout: &ToyCheckout) -> (Status, Vec<String>) {
    let comparison = CrateReceipt::new(checkout.root().join(COV))
        .compare(checkout.root())
        .unwrap();
    (comparison.status(), comparison.problems().to_vec())
}

#[test]
fn valid_covering_record_is_current_and_isolated_from_checks_txt() {
    let checkout = ToyCheckout::new();
    let _cov = checkout.put("conformance/refused/covering.txt", "crate\tcheck\terror\n");
    write_covering(&checkout, &valid_covering_body(&checkout));
    assert!(CrateReceipt::new(checkout.root().join(COV)).is_covering());
    assert!(!CrateReceipt::new(checkout.root().join(TOY)).is_covering());
    assert_eq!(compare_cov(&checkout), (Status::Current, Vec::new()));

    // Changing covering.txt stales only .covering.md, never .receipt.md or .exploration.md.
    checkout.append("conformance/refused/covering.txt", "c\tk\te\n");
    assert_eq!(compare_cov(&checkout).0, Status::Stale);
    for full in [TOY, OTHER, FAR, PLAIN] {
        assert_eq!(
            CrateReceipt::new(checkout.root().join(full))
                .compare(checkout.root())
                .unwrap()
                .status(),
            Status::Current,
            "{full}"
        );
    }

    // Restoring covering.txt and changing checks.txt leaves .covering.md current.
    let _restored = checkout.put("conformance/refused/covering.txt", "crate\tcheck\terror\n");
    checkout.append(CHECKS, "c\tk\te\n");
    assert_eq!(compare_cov(&checkout).0, Status::Current);
}

#[test]
fn edited_or_spec_changed_covering_record_is_detected() {
    let checkout = ToyCheckout::new();
    let _cov = checkout.put("conformance/refused/covering.txt", "crate\tcheck\terror\n");
    write_covering(&checkout, &valid_covering_body(&checkout));
    checkout.edit(COV);
    assert_eq!(compare_cov(&checkout).0, Status::Edited);

    write_covering(&checkout, &valid_covering_body(&checkout));
    checkout.append("examples/toy/spec/Toy.tla", "\\* changed\n");
    let (status, problems) = compare_cov(&checkout);
    assert_eq!(status, Status::Stale);
    assert!(
        problems.iter().any(|p| p.contains("Toy.tla")),
        "{problems:?}"
    );
}

fn assert_rejected(checkout: &ToyCheckout, cases: &[(String, &str)]) {
    for (body, expected) in cases {
        write_covering(checkout, body);
        let (status, problems) = compare_cov(checkout);
        assert_eq!(status, Status::Stale, "expected Stale for {expected}");
        assert!(
            problems.iter().any(|p| p.contains(expected)),
            "expected `{expected}` in {problems:?}"
        );
    }
}

#[test]
fn covering_record_rejects_state_mislabeling() {
    let checkout = ToyCheckout::new();
    let _cov = checkout.put("conformance/refused/covering.txt", "crate\tcheck\terror\n");
    let base = valid_covering_body(&checkout);
    let cases = [
        (
            base.replace("10 kept", "10 states"),
            "labels a count as `<N> states`",
        ),
        (
            base.replace("10 kept", "1,234 states"),
            "labels a count as `<N> states`",
        ),
        (
            base.replace("10 kept", "10_000 states"),
            "labels a count as `<N> states`",
        ),
        (
            base.replace("10 kept", "10 `states`"),
            "labels a count as `<N> states`",
        ),
        (
            base.replace("10 kept", "10 **states**"),
            "labels a count as `<N> states`",
        ),
        (
            base.replace("- Threads: 4", "- states: 10\n- Threads: 4"),
            "labels a count as bare `states:`",
        ),
        (
            base.replace("- Threads: 4", "* states: 10\n- Threads: 4"),
            "labels a count as bare `states:`",
        ),
        (
            base.replace("- Threads: 4", "1. states: 10\n- Threads: 4"),
            "labels a count as bare `states:`",
        ),
        (
            base.replace("- Threads: 4", "- **states:** 10\n- Threads: 4"),
            "labels a count as bare `states:`",
        ),
        (
            base.replace("- Threads: 4", "| states | 10 |\n- Threads: 4"),
            "labels a count as bare `states:`",
        ),
        (
            base.replace("ran covering search", "explored every reachable state"),
            "claims to explore every reachable state",
        ),
    ];
    assert_rejected(&checkout, &cases);
    let prose = base
        .replace(
            "are covering counts.",
            "are covering counts, states differ.",
        )
        .replace("- Bounds: N = 3", "- Bounds: 2 nodes, 3 states");
    write_covering(&checkout, &prose);
    assert_eq!(compare_cov(&checkout), (Status::Current, Vec::new()));
}

#[test]
fn covering_record_rejects_missing_fields_or_limitations() {
    let checkout = ToyCheckout::new();
    let _cov = checkout.put("conformance/refused/covering.txt", "crate\tcheck\terror\n");
    let base = valid_covering_body(&checkout);
    let cases = [
        (
            base.replace("10 kept, 25 visited, ", ""),
            "does not report `kept`",
        ),
        (
            base.replace("4 controls, ", ""),
            "does not report `controls`",
        ),
        (
            base.replace(
                "- **Preserved (covered).** `Safe` holds under covering.\n",
                "",
            ),
            "does not report `preserved` or `covered`",
        ),
        (
            base.replace("- Certificate: verified (0.012 s)\n", ""),
            "does not report `certificate`",
        ),
        (
            base.replace("- Certificate: verified (0.012 s)", "- Certificate: bogus"),
            "does not report `certificate`",
        ),
        (
            base.replace("Liveness or fairness", "Other"),
            "liveness/fairness",
        ),
        (
            base.replace("`edges` against `tla-rs`.", "edges: checked."),
            "edges against tla-rs",
        ),
        (
            base.replace("Shortest counterexamples", "Other"),
            "shortest counterexamples",
        ),
        (
            base.replace("## Not claimed", "## Not claimed yet"),
            "no `## Not claimed` section",
        ),
        (
            base.replace(
                "- Refused errors `conformance/refused/covering.txt`:",
                "- Refused errors `conformance/refused/checks.txt`:",
            ),
            "names no Refused errors `conformance/refused/covering.txt`",
        ),
    ];
    assert_rejected(&checkout, &cases);
    assert_eq!(COVERING, "conformance/refused/covering.txt");
}
