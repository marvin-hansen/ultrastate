#!/usr/bin/env python3
# Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
#
# Licensed under the Apache License, Version 2.0 (the "License").
# SPDX-License-Identifier: Apache-2.0
"""Explore a core generated from a further configuration of an example.

    ULTRASTATE_GENERATOR=target/release/gen scripts/example-explore.py \\
        examples/vsr vsr_views MCVsrClusterViews.cfg [--cover] [--verify-certificate] [--compare] \\
        [--violates=<claim>] [--record] [--claims=<claim>,...] [--obligation-budget=N] [--seconds=N] \\
        [--threads=N] [--cap-mb=N]

Without `--cover`, this runs `obligation_steps`, `steps --max_states=300000`, and `plain`. With
`--cover`, it runs covering search (`cover`), optionally verifying the certificate
(`--verify-certificate`) and comparing against full BFS (`--compare`).

With `--violates` the model is one that must fail: the script skips the obligations and the
comparisons, and fails unless the run is complete and reports the claim violated (and, under
`--cover`, passes any requested certificate or `--compare` check).

With `--claims` the exploration must evaluate each claim named. The generator leaves a claim that it
cannot translate out of the crate and does not fail, and the exploration would pass without it.

With `--record` a run that passes writes `out/<name>.exploration.md` (or `out/<name>.covering.md`
with `--cover`), whose text scripts/exploration_record.py gives. It writes nothing and fails when a
file it would name changed during the run, or (for full exploration) when the generator was built
with another `conformance/refused/checks.txt`.

Exits with the status of the first step that fails.
"""
import argparse
import sys

import exploration_record as record
import receipt_binary
import spec_paths
from example_crates import ROOT, build, generator_of, output_of

STEPS = [["obligation_steps"], ["steps", "--max_states=300000"]]


def violated(output):
    """The claims the report `output` of a complete exploration names as violated; none for an
    exploration that did not complete."""
    lines = record.report(output)
    if lines.get("ended") != "complete":
        return []
    return [claim for claim in lines.get("violated", "none").split(", ") if claim != "none"]


def depends(args, core=None):
    """What the file of the run depends on, as the checkout holds it, with the core in the folder
    `core` if given; ends the script when that cannot be told."""
    try:
        return record.depends(ROOT / args.example, args.config, core, covering=args.cover)
    except (OSError, ValueError) as error:
        kind = "covering" if args.cover else "exploration"
        sys.exit(f"no {kind} file for {args.name}: {error}")


def modes_for(args):
    """The check-binary modes and flags to execute for `args`."""
    if args.cover:
        mode = ["cover"]
        if args.verify_certificate:
            mode.append("--verify-certificate")
        if args.compare:
            mode.append("--compare")
        return [mode]
    return [["plain"]] if args.violates else STEPS + [["plain"]]


def check_cover_extras(args, lines, output):
    """Fails when a covering run printed failures or a requested check did not pass."""
    if lines.get("ended") != "complete":
        sys.exit(f"the covering search of {args.config} did not complete "
                 f"(ended: {lines.get('ended', 'missing')})")
    failures = [line.removeprefix("failure: ") for line in output.splitlines()
                if line.startswith("failure: ")]
    if failures:
        sys.exit(f"the covering run of {args.config} reported failures: {'; '.join(failures)}")
    if args.verify_certificate and lines.get("certificate") != "verified":
        sys.exit(f"the covering certificate of {args.config} was not verified")
    if args.compare and (lines.get("compare uncovered") != "0"
                         or lines.get("compare unreachable") != "0"):
        sys.exit(f"the covering comparison of {args.config} disagreed with full BFS")


def explore(args, run):
    """Runs the modes of the check binary that the command `run` starts, and returns the report of
    each; ends the script when one fails."""
    reports = {}
    threads = [f"--threads={args.threads}"] if args.threads else []
    for mode in modes_for(args):
        status, output = output_of([*run, *mode, *threads])
        if status != 0 and (not args.violates or status not in (0, 1)):
            sys.exit(status)
        reports[mode[0]] = record.report(output)
    if args.violates:
        if args.cover:
            check_cover_extras(args, reports["cover"], output)
        if args.violates not in violated(output):
            sys.exit(f"the model {args.config} must violate {args.violates}, and the run above "
                     "does not report it")
        print(f"{args.config} violates {args.violates}, as it must")
    return reports


def lacking(claims, check_crate):
    """Those of `claims` that the generated check crate does not evaluate."""
    evaluated = record.claims_of(check_crate)
    return [claim for claim in claims if claim not in evaluated]


def parse_args():
    parser = argparse.ArgumentParser(description="Explore a further model of an example.")
    parser.add_argument("example", help="the example's folder, from the repository's root")
    parser.add_argument("name", help="the name of the crate to generate")
    parser.add_argument("config", help="its configuration, by file name")
    parser.add_argument("--cover", action="store_true", help="run covering search instead of BFS")
    parser.add_argument("--verify-certificate", action="store_true",
                        help="verify the covering certificate (requires --cover)")
    parser.add_argument("--compare", action="store_true",
                        help="compare covering against full BFS (requires --cover)")
    parser.add_argument("--violates", help="a claim the exploration must find violated")
    parser.add_argument("--claims", type=lambda names: names.split(","), default=[],
                        help="claims the exploration must evaluate")
    parser.add_argument("--obligation-budget", type=int,
                        help="pass --obligation_budget=<N> to the generator")
    parser.add_argument("--record", action="store_true",
                        help="write out/<name>.exploration.md or out/<name>.covering.md")
    parser.add_argument("--seconds", type=int, default=1800)
    parser.add_argument("--threads", type=int)
    parser.add_argument("--cap-mb", type=int, default=14000)
    args = parser.parse_args()
    if (args.verify_certificate or args.compare) and not args.cover:
        parser.error("--verify-certificate and --compare require --cover")
    if args.obligation_budget is not None and args.obligation_budget <= 0:
        parser.error("--obligation-budget must be positive")
    if args.obligation_budget is not None and args.violates:
        parser.error("--obligation-budget cannot be used with --violates")
    return args, parser


def check_refused_list(args, named, check_crate):
    """Checks that the run's refused-error list matches expectations before running."""
    if args.cover:
        if not any(kind == record.ERRORS and name == record.COVERING for kind, name, _ in named):
            sys.exit(f"no covering file for {args.name}: missing {record.COVERING}")
    elif (record.ERRORS, record.CHECKS, record.refused_of(check_crate)) not in named:
        sys.exit(f"no exploration file for {args.name}: the generator was built with another "
                 f"{record.CHECKS}")


def main():
    args, parser = parse_args()
    generator = generator_of(parser)
    read = depends(args) if args.record else None
    flags = ["--skip_obligations"] if args.violates else (
        [f"--obligation_budget={args.obligation_budget}"]
        if args.obligation_budget is not None else [])
    release = build(generator, args.example, [(args.name, args.config, flags)])
    core = ROOT / args.example / ".receipt" / args.name
    check_crate = core.with_name(f"{args.name}_check")
    if missing := lacking(args.claims, check_crate):
        sys.exit(f"the generated crate does not evaluate {', '.join(missing)}")
    if args.record:
        named = depends(args, core)
        check_refused_list(args, named, check_crate)
    reports = explore(args, [ROOT / "scripts/watchdog.py", "--cap-mb", args.cap_mb, "--seconds",
                             args.seconds, "--", release / f"{args.name}_check"])
    if not args.record:
        return
    if [thing for thing in named if thing[0] != record.CORE] != read \
            or depends(args, core) != named:
        kind = "covering" if args.cover else "exploration"
        sys.exit(f"no {kind} file for {args.name}: a file it names changed during the run")
    out = spec_paths.read(ROOT / args.example)["out"]
    if args.cover:
        if reports["cover"].get("ended") != "complete":
            sys.exit(f"no covering file for {args.name}: covering search did not complete")
        file = out / f"{args.name}.covering.md"
        body = record.covering_text_of(args.name, args.config, named, record.bounds_of(core),
                                       reports, args.violates)
        receipt_binary.seal(file, body)
        print(f"covering: written to {file}")
    else:
        file = out / f"{args.name}.exploration.md"
        body = record.text_of(args.name, args.config, named, record.bounds_of(core),
                              record.claims_of(check_crate), reports, args.violates)
        receipt_binary.seal(file, body)
        print(f"exploration: written to {file}")


if __name__ == "__main__":
    main()
