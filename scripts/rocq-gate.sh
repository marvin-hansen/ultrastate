#!/usr/bin/env bash
# Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
#
# Licensed under the Apache License, Version 2.0 (the "License").
# SPDX-License-Identifier: Apache-2.0

# Prove specifications in Rocq and record what is proved, in rocq/rocq.receipt.md of each.
#
#   scripts/rocq-gate.sh [--self-test] [--root DIR] [FOLDER]... [--only NAME...]
#
# A FOLDER holds a proof in its folder `rocq/`. Without one the gate takes each proof whose record is
# edited or stale, and does nothing where every record is current. A proof without a record is only
# checked when it is named.
#
# For a proof that is the translation of a TLA+ specification, it first fails unless `rocq/out/` is
# what `rocq_gen` generates, and computes the cases of the comparison into the build folder,
# `target/rocq/<folder>/cases/`. Then the gate, `ultrastate_receipts gate`, runs Rocq for what the
# record does not know: the comparison, each lemma and the theorem.
#
# `--self-test` first shows that the gate refuses the errors planted in conformance/fixtures/rocq.
# `--only` checks the claims named alone: lemmas, `theorem`, `executable` or `comparison`.
# `--root` takes the proofs, `rocq-version`, `rocq-axioms.txt` and the lists from another repository,
# and the shared library from this one. FOLDER and DIR start at the current folder.
#
# Needs Rocq at the version of `rocq-version` in the PATH. The binaries are `ULTRASTATE_RECEIPTS` and
# `ULTRASTATE_ROCQ_GEN` when set, else the workspace's release build, which this builds.
#
# Exits 0 when all is proved, 1 when something is not, 2 when it could not run.
set -euo pipefail

ROOT=$(cd "$(dirname "$0")/.." && pwd)
USAGE="usage: $0 [--self-test] [--root DIR] [FOLDER]... [--only NAME...]"

refuse() {
    echo "$USAGE" >&2
    echo "rocq-gate: $1" >&2
    exit 2
}

self_test=""
root=$ROOT
folders=()
only=()
while [ $# -gt 0 ]; do
    case "$1" in
        --self-test) self_test=yes ;;
        --root)
            [ $# -ge 2 ] || refuse "--root needs a value"
            root=$2
            shift
            ;;
        --only)
            [ $# -ge 2 ] || refuse "--only needs a name"
            only=("$@")
            break
            ;;
        -h | --help)
            sed -n '7,/^set -euo/p' "$0" | sed '$d' | sed 's/^# \{0,1\}//'
            exit 0
            ;;
        -*) refuse "unknown argument \`$1\`" ;;
        *) folders+=("$1") ;;
    esac
    shift
done
[ ${#only[@]} -eq 0 ] || [ ${#folders[@]} -gt 0 ] || refuse "--only goes with a folder"
[ -d "$root" ] || refuse "$root is no folder"
root=$(cd "$root" && pwd -P)

# The binaries: those the environment names, else the workspace's release build.
receipts=${ULTRASTATE_RECEIPTS:-}
generator=${ULTRASTATE_ROCQ_GEN:-}
if [ -z "$receipts" ] || [ -z "$generator" ]; then
    cargo build --quiet --release --manifest-path "$ROOT/Cargo.toml" \
        -p ultrastate_receipts -p ultrastate_rocq || exit 2
    target=${CARGO_TARGET_DIR:-$ROOT/target}
    case "$target" in
        /*) ;;
        *) target=$PWD/$target ;;
    esac
    receipts=${receipts:-$target/release/ultrastate_receipts}
    generator=${generator:-$target/release/rocq_gen}
fi
at_root=(--root "$root" --library "$ROOT/rocq/lib")

if [ -n "$self_test" ]; then
    "$receipts" gate --self-test --root "$ROOT"
fi

if [ ${#folders[@]} -eq 0 ]; then
    stale=$("$receipts" stale --targets rocq "${at_root[@]}") || exit 2
    while IFS= read -r folder; do
        folders+=("$root/$folder")
    done < <(tr '}' '\n' <<<"$stale" | sed -n 's|.*"file": "\(.*\)/rocq/rocq\.receipt\.md".*|\1|p')
    if [ ${#folders[@]} -eq 0 ]; then
        echo "rocq-gate: every record is current"
        exit 0
    fi
fi

status=0
for folder in "${folders[@]}"; do
    [ -f "$folder/rocq/proof.txt" ] || refuse "$folder holds no rocq/proof.txt"
    folder=$(cd "$folder" && pwd -P)
    cases=()
    if ! grep -Eq '^[[:space:]]*source[[:space:]]+rocq([[:space:]#]|$)' "$folder/rocq/proof.txt"; then
        if ! "$generator" --check "$folder/rocq"; then
            echo "rocq-gate: generate $folder/rocq/out again: rocq_gen $folder/rocq" >&2
            status=1
            continue
        fi
        cases=(--cases "$root/target/rocq/${folder#"$root"/}/cases")
        mkdir -p "${cases[1]}"
        # What the cases are computed from is noted first: a change after this makes them old.
        "$receipts" names rocq "$folder" "${at_root[@]}" >"${cases[1]}/sources.txt" || exit 2
        "$generator" --cases "${cases[1]}" "$folder/rocq" || exit 2
    fi
    code=0
    "$receipts" gate "${at_root[@]}" "$folder" ${cases[@]+"${cases[@]}"} ${only[@]+"${only[@]}"} || code=$?
    [ "$code" -le 1 ] || exit "$code"
    [ "$code" -eq 0 ] || status=1
done
exit "$status"
