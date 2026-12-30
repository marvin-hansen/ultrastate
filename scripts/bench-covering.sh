#!/usr/bin/env bash
# Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
#
# Licensed under the Apache License, Version 2.0 (the "License").
# SPDX-License-Identifier: Apache-2.0

# Runs the four committed check binaries in `plain` or `cover` mode at 1 thread and all cores,
# printing a Markdown table with states (or kept/visited/expanded), wall-clock time, and peak RSS.
#
#   scripts/bench-covering.sh [--mode plain|cover] [--examples "election paxos_single paxos_multi vsr"]
#       [--threads N] [--extra "..."]

set -o errexit
set -o nounset
set -o pipefail

MODE="plain"
EXAMPLES="election paxos_single paxos_multi vsr"
EXTRA=""
if command -v nproc >/dev/null 2>&1; then
    CORES=$(nproc)
else
    CORES=$(sysctl -n hw.ncpu)
fi
ALL_THREADS="${CORES}"

while [[ $# -gt 0 ]]; do
    case "$1" in
        --mode)
            MODE="$2"
            shift 2
            ;;
        --examples)
            EXAMPLES="$2"
            shift 2
            ;;
        --threads)
            ALL_THREADS="$2"
            shift 2
            ;;
        --extra)
            EXTRA="$2"
            shift 2
            ;;
        *)
            echo "usage: $0 [--mode plain|cover] [--examples \"...\"] [--threads N] [--extra \"...\"]" >&2
            exit 2
            ;;
    esac
done

case "${MODE}" in
    plain | cover) ;;
    *)
        echo "invalid --mode: ${MODE} (expected plain or cover)" >&2
        exit 2
        ;;
esac

cd "$(dirname "${BASH_SOURCE[0]}")/.."
TARGET="${CARGO_TARGET_DIR:-target}"
OS="$(uname -s)"

measure_one() {
    local example="$1"
    local threads="$2"
    local bin="${TARGET}/release/${example}_check"
    local out_file time_file wall rss summary status
    out_file=$(mktemp)
    time_file=$(mktemp)

    if [[ ! -x "${bin}" ]]; then
        echo "missing binary: ${bin} (run cargo build --release -p ${example}_check)" >&2
        rm -f "${out_file}" "${time_file}"
        return 1
    fi

    local cmd=("${bin}" "${MODE}" "--threads=${threads}")
    if [[ -n "${EXTRA}" ]]; then
        # shellcheck disable=SC2206
        local extra_arr=(${EXTRA})
        cmd+=("${extra_arr[@]}")
    fi

    if [[ "${OS}" == "Darwin" ]]; then
        if /usr/bin/time -l "${cmd[@]}" >"${out_file}" 2>"${time_file}"; then
            status=0
        else
            status=$?
        fi
        wall=$(awk '/[[:space:]]real[[:space:]]/{print $1; exit}' "${time_file}")
        rss=$(awk '/maximum resident set size/{printf "%.1f", $1 / 1048576; exit}' "${time_file}")
    else
        if /usr/bin/time -v "${cmd[@]}" >"${out_file}" 2>"${time_file}"; then
            status=0
        else
            status=$?
        fi
        wall=$(python3 -c '
import re, sys
t = open(sys.argv[1]).read()
m = re.search(r"Elapsed \(wall clock\) time.*: (?:(\d+):)?(\d+):([\d.]+)", t)
if m:
    h, mn, s = int(m.group(1) or 0), int(m.group(2)), float(m.group(3))
    print(f"{h*3600 + mn*60 + s:.3f}")
else:
    print("n/a")
' "${time_file}")
        rss=$(awk -F: '/Maximum resident set size/{gsub(/[^0-9]/, "", $2); printf "%.1f", $2 / 1024; exit}' "${time_file}")
    fi

    summary=$(tr '\n' ' ' <"${out_file}" | sed 's/  */ /g; s/^ //; s/ $//')
    if [[ "${status}" -ne 0 ]]; then
        echo "| \`${example}\` | \`${MODE}\` | ${threads} | FAILED (${status}) | ${wall:-n/a} | ${rss:-n/a} | ${summary} |"
        rm -f "${out_file}" "${time_file}"
        return "${status}"
    fi

    local count_field reported_sec
    reported_sec=$(python3 -c '
import re, sys
m = re.search(r"seconds[:=]\s*([\d.]+)", sys.argv[1])
print(m.group(1) if m else "")
' "${summary}")
    if [[ -n "${reported_sec}" ]]; then
        wall="${reported_sec}"
    fi
    count_field=$(python3 -c '
import re, sys
s = sys.argv[1]
mode = sys.argv[2]
if mode == "plain":
    m = re.search(r"states[:=]\s*(\d+)", s)
    d = re.search(r"depth[:=]\s*(\d+)", s)
    if m and d:
        print(f"states={m.group(1)}, depth={d.group(1)}")
    elif m:
        print(f"states={m.group(1)}")
    else:
        print(s[:60])
else:
    parts = []
    for key in ("kept", "visited", "expanded", "controls", "depth"):
        m = re.search(rf"{key}[:=]\s*(\d+)", s)
        if m:
            parts.append(f"{key}={m.group(1)}")
    print(", ".join(parts) if parts else s[:60])
' "${summary}" "${MODE}")

    echo "| \`${example}\` | \`${MODE}\` | ${threads} | ${count_field} | ${wall:-n/a} | ${rss:-n/a} |"
    rm -f "${out_file}" "${time_file}"
}

echo "| Example | Mode | Threads | Counts | Wall (s) | Peak RSS (MB) |"
echo "|---|---|---:|---|---:|---:|"
for example in ${EXAMPLES}; do
    measure_one "${example}" 1
    if [[ "${ALL_THREADS}" -gt 1 ]]; then
        measure_one "${example}" "${ALL_THREADS}"
    fi
done
