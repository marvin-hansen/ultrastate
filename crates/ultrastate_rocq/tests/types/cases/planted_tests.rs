// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Each error of the translation that the design lists, planted in the generated text: Rocq
//! refuses it, either in the proofs of `Exec.v` or in the cases.

use std::path::{Path, PathBuf};

use ultrastate_rocq::Translation;

use crate::utils_tests::rocq::{compile, compiled_library, has_rocq};
use crate::utils_tests::{
    copied_counter, counter_cases, counter_rocq, replace_in, replaced, scratch,
};

/// Who must refuse a planted error.
#[derive(Clone, Copy, Debug)]
enum Refuser {
    /// The proofs of `Exec.v`, that it computes what `Spec.v` states.
    Exec,
    /// A file of cases whose name begins so.
    Cases(&'static str),
}

/// A planted error: its name, the replacements in `Spec.v` and in `Exec.v`, and who refuses it.
struct Plant {
    name: &'static str,
    spec: &'static [(&'static str, &'static str)],
    exec: &'static [(&'static str, &'static str)],
    refuser: Refuser,
}

const PLANTS: [Plant; 8] = [
    Plant {
        name: "a reversed guard in Step",
        spec: &[("if count s <? Max", "if negb (count s <? Max)")],
        exec: &[],
        refuser: Refuser::Cases("One_steps"),
    },
    Plant {
        name: "a history variable not updated",
        spec: &[(
            "if count (nodes st p) =? Max then full st x \\/ x = p else full st x",
            "full st x",
        )],
        exec: &[
            (
                "if count (nodesX sx p) =? Max then fullX sx ++ [p] else fullX sx",
                "fullX sx",
            ),
            (
                "  - set (rb := Step (nodes b p) e).\n    exists (mkState (upd (nodes b) p (node rb)) (fun m => net b m \\/ In m (out rb))\n  (fun x =>\n      match e with\n      | Tell _ => if count (nodes b p) =? Max then full b x \\/ x = p else full b x\n      | _ => full b x\n      end)).",
                "  - set (rb := Step (nodes b p) e).\n    exists (mkState (upd (nodes b) p (node rb)) (fun m => net b m \\/ In m (out rb))\n  (fun x =>\n      match e with\n      | Tell _ => full b x\n      | _ => full b x\n      end)).",
            ),
            (
                "  - set (e := of_message m). set (rb := Step (nodes b p) e).\n    exists (mkState (upd (nodes b) p (node rb)) (fun m => net b m \\/ In m (out rb))\n  (fun x =>\n      match e with\n      | Tell _ => if count (nodes b p) =? Max then full b x \\/ x = p else full b x\n      | _ => full b x\n      end)).",
                "  - set (e := of_message m). set (rb := Step (nodes b p) e).\n    exists (mkState (upd (nodes b) p (node rb)) (fun m => net b m \\/ In m (out rb))\n  (fun x =>\n      match e with\n      | Tell _ => full b x\n      | _ => full b x\n      end)).",
            ),
        ],
        refuser: Refuser::Cases("One_states"),
    },
    Plant {
        name: "an action missing from Next",
        spec: &[("  | Tick => True\n", "")],
        exec: &[("[Tick] ++\n  ", "")],
        refuser: Refuser::Cases("One_states"),
    },
    Plant {
        name: "an additional initial state",
        spec: &[("(forall m, ~ net st m) /\\ ", "")],
        exec: &[],
        refuser: Refuser::Exec,
    },
    Plant {
        name: "a property translated as True",
        spec: &[(
            "Definition FullIsFull (st : State) : Prop := forall p, Server p -> full st p -> count (nodes st p) = Max.",
            "Definition FullIsFull (st : State) : Prop := True.",
        )],
        exec: &[(
            "Definition FullIsFullX (sx : StateX) : bool :=\n  forallb (fun p => negb (existsb (Z.eqb p) (fullX sx)) || (count (nodesX sx p) =? Max)) (members N).",
            "Definition FullIsFullX (sx : StateX) : bool := true.",
        )],
        refuser: Refuser::Cases("One_states"),
    },
    Plant {
        name: "a number in place of a constant",
        spec: &[("if count s <? Max", "if count s <? 1")],
        exec: &[],
        refuser: Refuser::Cases("One_steps"),
    },
    Plant {
        name: "an added assumption",
        spec: &[("0 <= Max.", "0 <= Max /\\ N = 2.")],
        exec: &[("(0 <=? Max).", "((0 <=? Max) && (N =? 2)).")],
        refuser: Refuser::Cases("One_start"),
    },
    Plant {
        name: "an Exec.v that differs from Spec.v",
        spec: &[],
        exec: &[("(count (nodesX sx p) =? Max)", "true")],
        refuser: Refuser::Exec,
    },
];

/// A folder with `spec`, `exec` and the cases of the `counter` fixture, and the files to compile
/// in order.
fn folder(at: &Path, spec: &str, exec: &str) -> (PathBuf, Vec<String>) {
    std::fs::create_dir_all(at).unwrap();
    std::fs::write(at.join("Spec.v"), spec).unwrap();
    std::fs::write(at.join("Exec.v"), exec).unwrap();
    let mut files = vec!["Spec.v".to_owned(), "Exec.v".to_owned()];
    for (name, text) in counter_cases().files() {
        std::fs::write(at.join(name), text).unwrap();
        files.push(name.to_owned());
    }
    (at.to_path_buf(), files)
}

/// `Spec.v` and `Exec.v` of the `counter` fixture with its `Tick` written as `Quiet(s)`: a newer
/// specification than the one of the cases.
fn newer(scratch: &Path) -> (String, String) {
    let rocq = copied_counter(&scratch.join("newer"));
    replace_in(
        &rocq.join("../spec/Counter.tla"),
        "IF s.count < Max THEN Quiet([s EXCEPT !.count = @ + 1]) ELSE Quiet(s)",
        "Quiet(s)",
    );
    let translation = Translation::read(&rocq).unwrap();
    (translation.spec().unwrap(), translation.exec().unwrap())
}

#[test]
fn rocq_refuses_each_planted_error_of_the_translation() {
    if !has_rocq("rocq_refuses_each_planted_error_of_the_translation") {
        return;
    }
    let scratch = scratch("planted");
    let lib = compiled_library(&scratch);
    let translation = Translation::read(&counter_rocq()).unwrap();
    let (spec, exec) = (translation.spec().unwrap(), translation.exec().unwrap());
    let planted = |text: &str, edits: &[(&str, &str)]| {
        let each = edits.iter();
        each.fold(text.to_owned(), |text, (old, new)| {
            replaced(&text, old, new)
        })
    };
    let mut folders = Vec::new();
    let mut add = |name: &str, (at, files): (PathBuf, Vec<String>)| {
        folders.push((name.to_owned(), at, files));
    };
    add("none", folder(&scratch.join("none"), &spec, &exec));
    for plant in &PLANTS {
        let at = scratch.join(plant.name.replace(' ', "_"));
        let texts = (planted(&spec, plant.spec), planted(&exec, plant.exec));
        add(plant.name, folder(&at, &texts.0, &texts.1));
    }
    let (newer_spec, newer_exec) = newer(&scratch);
    let of_older = folder(&scratch.join("older"), &newer_spec, &newer_exec);
    add("cases of an older specification", of_older);
    let compiled = compile(&lib, folders);
    let none = &compiled["none"];
    assert_eq!(none.refused, None, "{}", none.output);
    let older = &compiled["cases of an older specification"];
    let by = older.refused.as_deref().unwrap_or_default();
    assert!(by.starts_with("One_steps"), "{}", older.output);
    for plant in &PLANTS {
        let result = &compiled[plant.name];
        let refused = result.refused.as_deref();
        let is_refused = match plant.refuser {
            Refuser::Exec => refused == Some("Exec.v"),
            Refuser::Cases(file) => refused.is_some_and(|name| name.starts_with(file)),
        };
        assert!(
            is_refused,
            "{}: refused by {refused:?}\n{}",
            plant.name, result.output
        );
    }
}
