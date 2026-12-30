#!/usr/bin/env bash
# Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
#
# Licensed under the Apache License, Version 2.0 (the "License").
# SPDX-License-Identifier: Apache-2.0

# The checks of the generated examples.
#
#   scripts/examples.sh ci EXAMPLE
#       The example as each push runs it, within ten minutes: its crates checked, alpha, and step
#       agreement and equal successor sets on the first 300,000 states (the Synod's step
#       agreement on every state; the election, every check on every state and its bug).
#       EXAMPLE: election, synod, multi-paxos, vsr
#
#   scripts/examples.sh receipt [--verify] RECEIPT
#       Runs every check of a receipt and writes it if all pass; with --verify, fails unless the
#       committed receipt agrees above its section "Run".
#       RECEIPT: election, synod, synod-larger, multi-paxos, vsr, vsr-log
#
#   scripts/examples.sh check CHECK
#       election-bug the election whose nodes forget their vote, which must elect two leaders
#       synod        step agreement and equal successor sets on every reachable state
#       synod-bug    the Synod priest with its deliberate bug, which both checks must refuse
#       multi-paxos-ballots   a ballot for each legislator, with two important decrees
#       vsr-paper    the recovery the paper publishes, which must lose a committed operation
#       vsr-views    two view changes after a recovery
#       The three from multi-paxos-ballots on write out/<name>.exploration.md if they pass.
#
#   scripts/examples.sh cover TARGET
#       election              covering search with --verify-certificate
#       election-bug          buggy election, which must violate OneLeader
#       synod                 covering search with --verify-certificate
#       synod-larger          covering search of MCSynodClusterLarger.cfg with --verify-certificate
#       multi-paxos           covering search with --verify-certificate
#       multi-paxos-ballots   covering search of MCParliamentClusterBallots.cfg with --verify-certificate
#       vsr                   covering search with --verify-certificate
#       vsr-views             covering search of MCVsrClusterViews.cfg with --verify-certificate
#       vsr-paper             buggy VSR recovery, which must violate CommittedSurvives
#
# THREADS=<n> in the environment sets the threads; every core without it.

set -o errexit
set -o nounset
set -o pipefail

ELECTION=examples/book/election
SYNOD=examples/paxos/paxos_single
MULTI_PAXOS=examples/paxos/paxos_multi
VSR=examples/vsr

usage() {
    sed -n '/^#   scripts/,/^# THREADS/s/^# \{0,1\}//p' "${BASH_SOURCE[0]}" >&2
    exit 2
}

# Builds the generator and names it for the scripts called after it.
generator() {
    cargo build --release -p ultrastate_codegen --bin gen
    export ULTRASTATE_GENERATOR="${TARGET}/release/gen"
}

# modes CRATE CAP_MB SECONDS MODE...: the check binary of CRATE in each mode, under the watchdog.
modes() {
    local crate=$1 cap=$2 seconds=$3 mode
    shift 3
    cargo build --release -p "${crate}_check"
    for mode in "$@"; do
        # A mode may carry a flag of its own, so it is split into words.
        # shellcheck disable=SC2086
        scripts/watchdog.py --cap-mb "${cap}" --seconds "${seconds}" -- \
            cargo run --release -q -p "${crate}_check" -- ${mode} ${THREADS_FLAG}
    done
}

# explore FOLDER NAME CONFIG [FLAG...]: every state of a further model of an example.
explore() {
    generator
    scripts/example-explore.py "$@" ${THREADS_FLAG}
}

# receipt_of VERIFY FOLDER NAME [FLAG...]: the receipt of an example with its bug control.
receipt_of() {
    local verify=$1
    shift
    generator
    scripts/example-receipt.py "$@" ${THREADS_FLAG} ${verify}
}

synod_bug() {
    local out
    out=$(cargo test --release -p ultrastate_codegen --test check_crate_fixtures_tests \
        check_crate_bug_control 2>&1) || { echo "${out}"; return 1; }
    echo "${out}"
    # A renamed test would leave the filter with nothing to run.
    grep -q '^test result: ok\. 3 passed' <<<"${out}"
}

synod_receipt() {
    synod_bug
    cargo build --release -p paxos_single_check
    scripts/watchdog.py --cap-mb 8000 --seconds 3600 -- \
        cargo run --release -q -p paxos_single_check -- receipt \
        --control="${TARGET}/tmp/check_crates_target/release/paxos_bug_check" \
        --refused=conformance/refused/checks.txt \
        ${THREADS_FLAG} $1
}

ci() {
    local first="--max_states=300000"
    case $1 in
        election)
            generator
            scripts/check-generated.py "${ELECTION}"
            modes election 2000 300 alpha obligation_steps steps edges
            check election-bug
            ;;
        synod)
            synod_bug
            generator
            scripts/check-generated.py "${SYNOD}"
            modes paxos_single 2000 300 alpha obligation_steps steps "edges ${first}"
            cargo test --release -p paxos_single_scripted
            ;;
        multi-paxos)
            generator
            scripts/check-generated.py "${MULTI_PAXOS}"
            modes paxos_multi 4000 300 alpha "steps ${first}" "edges ${first}"
            ;;
        vsr)
            generator
            scripts/check-generated.py "${VSR}"
            modes vsr 4000 300 alpha obligation_steps "steps ${first}" "edges ${first}"
            ;;
        *) usage ;;
    esac
}

receipt() {
    local verify=""
    if [[ $1 == --verify ]]; then
        verify=$1
        shift
    fi
    [[ $# -eq 1 ]] || usage
    case ${1:-} in
        election)
            receipt_of "${verify}" "${ELECTION}" election --control=MCElectionClusterBuggy.cfg
            ;;
        synod) synod_receipt "${verify}" ;;
        synod-larger)
            receipt_of "${verify}" "${SYNOD}" paxos_single_larger --seconds=9000 \
                --control=MCSynodClusterLargerBuggy.cfg --config=MCSynodClusterLarger.cfg
            ;;
        multi-paxos)
            receipt_of "${verify}" "${MULTI_PAXOS}" paxos_multi --seconds=9000 \
                --control=MCParliamentClusterBuggy.cfg
            ;;
        vsr)
            receipt_of "${verify}" "${VSR}" vsr --seconds=14400 --cap-mb=16000 \
                --control=MCVsrClusterBuggy.cfg
            ;;
        vsr-log)
            receipt_of "${verify}" "${VSR}" vsr_log --cap-mb=12000 --config=MCVsrClusterLog.cfg
            ;;
        *) usage ;;
    esac
}

check() {
    case $1 in
        election-bug)
            explore "${ELECTION}" election_bug MCElectionClusterBuggy.cfg --violates=OneLeader
            ;;
        synod) modes paxos_single 2000 1800 steps edges ;;
        synod-bug) synod_bug ;;
        multi-paxos-ballots)
            explore "${MULTI_PAXOS}" paxos_multi_ballots MCParliamentClusterBallots.cfg --record
            ;;
        vsr-paper)
            explore "${VSR}" vsr_paper MCVsrClusterPaper.cfg --violates=CommittedSurvives \
                --record
            ;;
        vsr-views) explore "${VSR}" vsr_views MCVsrClusterViews.cfg --record ;;
        *) usage ;;
    esac
}

cover() {
    case $1 in
        election)
            explore "${ELECTION}" election MCElectionCluster.cfg --cover --verify-certificate
            ;;
        election-bug)
            explore "${ELECTION}" election_bug MCElectionClusterBuggy.cfg \
                --cover --verify-certificate --violates=OneLeader
            ;;
        synod)
            explore "${SYNOD}" paxos_single MCSynodCluster.cfg --cover --verify-certificate
            ;;
        synod-larger)
            explore "${SYNOD}" paxos_single_larger MCSynodClusterLarger.cfg \
                --cover --verify-certificate
            ;;
        multi-paxos)
            explore "${MULTI_PAXOS}" paxos_multi MCParliamentCluster.cfg \
                --cover --verify-certificate --obligation-budget=700000000
            ;;
        multi-paxos-ballots)
            explore "${MULTI_PAXOS}" paxos_multi_ballots MCParliamentClusterBallots.cfg \
                --cover --verify-certificate
            ;;
        vsr)
            explore "${VSR}" vsr MCVsrCluster.cfg --cover --verify-certificate
            ;;
        vsr-views)
            explore "${VSR}" vsr_views MCVsrClusterViews.cfg --cover --verify-certificate
            ;;
        vsr-paper)
            explore "${VSR}" vsr_paper MCVsrClusterPaper.cfg \
                --cover --verify-certificate --violates=CommittedSurvives
            ;;
        *) usage ;;
    esac
}

cd "$(dirname "${BASH_SOURCE[0]}")/.."
TARGET=${CARGO_TARGET_DIR:-target}
THREADS_FLAG=${THREADS:+--threads=${THREADS}}
case ${1:-} in
    ci | check | cover) [[ $# -eq 2 ]] || usage; "$@" ;;
    receipt) [[ $# -ge 2 ]] || usage; "$@" ;;
    *) usage ;;
esac
