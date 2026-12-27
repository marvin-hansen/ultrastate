// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! A checkout with two small proofs, and a shell script that stands in for Rocq.
//!
//! The script notes every call. It takes a line `(*! <commands> *)` of a file as what compiling the
//! file does, and a line `(*? <commands> *)` as what Rocq prints on the gate's own file about it.
//! Without them it accepts the file, resting on no axiom, and counts three cases.

use std::path::PathBuf;
use std::time::Duration;

use ultrastate_receipts::{Caps, ClaimName, Proved, ReceiptError, RocqGate, RocqProof, RocqRecord};

use super::toy_rocq::name_of;
use super::Scratch;

/// The proof of a specification written in Rocq.
pub const COUNTER: &str = "examples/counter";
/// The proof of a translated specification.
pub const CLUSTER: &str = "examples/cluster";
/// The list of refused errors of this repository, with which the gate was built.
pub const REFUSED: &str = include_str!("../../../../conformance/refused/rocq.txt");

const ROCQ: &str = r#"#!/bin/sh
here=${0%/*}
case "$1" in
--version)
    cat "$here/version"
    exit 0 ;;
dep)
    echo dep >> "$here/calls"
    [ -f "$here/dep_fails" ] && { echo 'Error: no dep'; exit 1; }
    proof=$6
    shift 10
    echo 'Warning: a line: that lists nothing'
    for file; do
        [ -f "$here/dep_forgets" ] && [ "$file" = "$(cat "$here/dep_forgets")" ] && continue
        printf '%s' "$file" | sed 's/ /\\ /g; s/^\(.*\)\.v$/\1.vo \1.glob: \1.v/'
        sed -n "s|^From UltraState Require \([^ ]*\)\.\$|lib/\1.vo|p; s|^From Proof Require \([^ ]*\)\.\$|$proof/\1.vo|p" "$file" |
            sed 's/ /\\ /g; s/^/ /' | tr -d '\n'
        echo
    done
    exit 0 ;;
esac
for file; do :; done
echo "$file" >> "$here/calls"
printed='Closed under the global context'
case "$file" in
*/probes/Of_cases_*)
    about="${file%/probes/*}/compared/${file##*/Of_cases_}"
    printed="$printed
     = 3
     : nat" ;;
*/probes/*) about="${file%/probes/*}/files/${file##*/Of_}" ;;
*) about= ;;
esac
if [ -n "$about" ]; then
    own=$(sed -n 's/^(\*? \(.*\) \*)$/\1/p' "$about")
    if [ -n "$own" ]; then eval "$own"; else echo "$printed"; fi
else
    eval "$(sed -n 's/^(\*! \(.*\) \*)$/\1/p' "$file")"
fi
cat "$file" > "${file%.v}.vo"
"#;

const SPEC: &str = "\
From UltraState Require Cluster.
Inductive Message :=
| Full (to : Z) (from : Z)
| Two (a b : Z) (c : list (Z * Z)).

Inductive Event :=
| Tick
| Tell (server : Z)
| EvFull (to : Z) (from : Z).

Record State := mkState { nodes : Z -> Node; net : Message -> Prop; count : Z; votes : (Z -> Z) -> Z -> Prop }.
Definition Next (st st' : State) : Prop :=
  exists p, Server p /\\
    ((exists e, LocalEventOK e /\\ Take p e st st') \\/
     (exists m, net st m /\\ to_of m = p /\\ Take p (of_message m) st st')).
Definition Assumptions : Prop := True.
";

const FILES: [(&str, &str); 30] = [
    ("rocq-version", "9.3.1\n"),
    ("rocq-axioms.txt", "# listed\nProof.Spec.listed # why\n"),
    ("conformance/refused/rocq.txt", REFUSED),
    ("conformance/pins", "tla-rs = aaaa\n"),
    ("bin/version", "The Rocq Prover, version 9.3.1\ncompiled with OCaml\n"),
    ("rocq/lib/Cluster.v", "(* cluster *)\n"),
    ("rocq/lib/Unused.v", "(* unused *)\n"),
    ("examples/counter/rocq/proof.txt", "source rocq\nproperty Bounded\nproperty Low\n"),
    ("examples/counter/rocq/Spec.v", "From UltraState Require Cluster.\n"),
    ("examples/counter/rocq/Safety.v", "From Proof Require Step.\nFrom Proof Require Keep.\n"),
    ("examples/counter/rocq/Witness.v", "From Proof Require Spec.\n"),
    ("examples/counter/rocq/hand/Step.v", "From Proof Require Spec.\n"),
    ("examples/counter/rocq/out/attempt1/Keep.v", "(*! echo 'Error: the first'; exit 1 *)\n"),
    ("examples/counter/rocq/out/attempt2/Keep.v", "From Proof Require Spec.\n(* 2 *)\n"),
    ("examples/counter/rocq/out/attempt10/Keep.v", "From Proof Require Spec.\n(* 10 *)\n"),
    ("examples/cluster/config.path", "spec = spec\nconfig = config\nlib = spec\npaper = spec\nout = out\n"),
    ("examples/cluster/spec/Toy.tla", "---- MODULE Toy ----\n====\n"),
    ("examples/cluster/rocq/ToyInvariant.tla", "---- MODULE ToyInvariant ----\nEXTENDS Toy\n====\n"),
    (
        "examples/cluster/rocq/proof.txt",
        "module ToyInvariant\ninvariant Inv\nproperty Safe\nconfiguration config/2-One.cfg\n",
    ),
    ("examples/cluster/rocq/config/2-One.cfg", "CONSTANT N = 1\n"),
    ("examples/cluster/rocq/out/Spec.v", SPEC),
    ("examples/cluster/rocq/out/Exec.v", "From Proof Require Spec.\n"),
    ("examples/cluster/rocq/out/inv/A.v", "From Proof Require Spec.\n(* A *)\n"),
    ("examples/cluster/rocq/out/inv/A_B.v", "From Proof Require Spec.\n(* A_B *)\n"),
    ("examples/cluster/rocq/out/Inv.v", "From Proof Require A.\nFrom Proof Require A_B.\n"),
    ("examples/cluster/rocq/out/attempt1/I_A.v", "From Proof Require A.\n"),
    ("examples/cluster/rocq/out/attempt1/L_A_Tick.v", "From Proof Require A.\n"),
    ("examples/cluster/rocq/out/attempt1/L_A_B_Full.v", "From Proof Require Inv.\n"),
    ("examples/cluster/rocq/out/attempt1/P_Safe.v", "From Proof Require A_B.\n"),
    (
        "examples/cluster/rocq/out/Safety.v",
        "From Proof Require I_A.\nFrom Proof Require L_A_Tick.\nFrom Proof Require L_A_B_Full.\nFrom Proof Require P_Safe.\n",
    ),
];

/// The checkout, with the cases of the translated specification in its folder `cases`.
pub struct ToyGate {
    /// The checkout's folder.
    pub scratch: Scratch,
}

impl ToyGate {
    /// The checkout, without a record.
    pub fn new() -> Self {
        let scratch = Scratch::new();
        for (path, text) in FILES {
            let _file = scratch.put(path, text);
        }
        let rocq = scratch.put("bin/rocq", ROCQ);
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(rocq, std::fs::Permissions::from_mode(0o755)).unwrap();
        }
        let toy = Self { scratch };
        toy.compute_cases();
        toy
    }

    /// Writes cases computed from the specification as it is now.
    pub fn compute_cases(&self) {
        let names =
            ["start", "steps_1", "states_1", "states_2"].map(|kind| format!("C2_One_{kind}.v"));
        for name in &names {
            let _file = self
                .scratch
                .put(&format!("cases/{name}"), "From Proof Require Exec.\n");
        }
        let _index = self
            .scratch
            .put("cases/cases.txt", &(names.join("\n") + "\n"));
        let sources = self.proof(CLUSTER).compared_sources().unwrap();
        let sources: String = sources.iter().map(|line| format!("{line}\n")).collect();
        let _origin = self.scratch.put("cases/sources.txt", &sources);
    }

    /// The gate on the checkout with the stand-in.
    pub fn gate(&self) -> RocqGate {
        let root = self.scratch.root();
        RocqGate::new(root)
            .with_rocq(root.join("bin/rocq"))
            .with_cases(root.join("cases"))
            .with_jobs(4, Caps::new(1024, Duration::from_secs(60)))
    }

    /// The proof in `folder`.
    pub fn proof(&self, folder: &str) -> RocqProof {
        let root = self.scratch.root();
        RocqProof::new(root.join(folder), root, None)
    }

    /// What `gate` finds of the proof in `folder`, and its report.
    pub fn try_prove(
        &self,
        gate: &RocqGate,
        folder: &str,
    ) -> Result<(Proved, String), ReceiptError> {
        let mut out = Vec::new();
        let proved = gate.prove(&self.scratch.root().join(folder), &mut out)?;
        Ok((proved, String::from_utf8(out).unwrap()))
    }

    /// As [`Self::try_prove`], by the gate of [`Self::gate`] with the claims `only`; forgets the
    /// calls of the stand-in before.
    pub fn prove(&self, folder: &str, only: &[&str]) -> (Proved, String) {
        let _forgotten = std::fs::remove_file(self.scratch.root().join("bin/calls"));
        let only = only.iter().map(|name| (*name).to_owned()).collect();
        self.try_prove(&self.gate().with_only(only), folder)
            .unwrap()
    }

    /// The names of the files that the stand-in compiled since, sorted, each with its folder in
    /// the build folder; `dep` for the listing.
    pub fn calls(&self) -> Vec<String> {
        let file = self.scratch.root().join("bin/calls");
        let text = std::fs::read_to_string(file).unwrap_or_default();
        let mut found: Vec<String> = text
            .lines()
            .map(|line| {
                let parts: Vec<&str> = line.rsplit('/').take(2).collect();
                parts.into_iter().rev().collect::<Vec<_>>().join("/")
            })
            .collect();
        found.sort();
        found
    }

    /// The lemmas that the stand-in's calls tried, each as often as it was compiled.
    pub fn compiled(&self) -> Vec<String> {
        let calls = self.calls();
        let files = calls.iter().filter_map(|call| call.strip_prefix("files/"));
        files
            .map(|file| file.trim_end_matches(".v").to_owned())
            .collect()
    }

    /// The claims that the record of the proof in `folder` holds, by name.
    pub fn known(&self, folder: &str) -> Vec<String> {
        let record = RocqRecord::open(self.proof(folder)).unwrap();
        record.known().iter().map(name_of).collect()
    }

    /// Replaces the file at `path` by `text`.
    pub fn put(&self, path: &str, text: &str) -> PathBuf {
        self.scratch.put(path, text)
    }

    /// The gate's own file on `name` of the proof in `folder`.
    pub fn probe(&self, folder: &str, name: &str) -> String {
        self.scratch
            .read(&format!("target/rocq/{folder}/probes/Of_{name}.v"))
    }
}

/// How the lemma `name` ended in `proved`, as the report says it.
pub fn lemma_of(proved: &Proved, name: &str) -> String {
    claim_of(proved, &ClaimName::Lemma(name.to_owned()))
}

/// How `claim` ended in `proved`, as the report says it.
pub fn claim_of(proved: &Proved, claim: &ClaimName) -> String {
    proved.outcomes()[claim].to_string()
}
