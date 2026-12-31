// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The isolated 9-statement probe for a hand-written `Exec.v`.

use super::printed;
use super::printed_state::StateField;

/// Builds the probe file that checks a hand-written `Exec.v` without importing `Spec` or `Exec`.
///
/// Every specification and executable symbol is referenced by its fully qualified module name so
/// shadowing inside `Exec.v` cannot change any statement. `ReachableX` is expanded literally.
pub(in crate::types::rocq_gate) fn executable(
    fields: &[StateField],
    properties: &[String],
) -> String {
    let mut stated = step_statements(properties);
    for field in fields {
        stated.extend(field_statements(field));
    }
    stated.extend(simulation_statements(properties));
    let mut text = "\
From Stdlib Require List.
From UltraState Require Finite Cluster.
From Proof Require Spec Exec.
"
    .to_owned();
    let mut names = Vec::new();
    for (at, (statement, proof)) in stated.iter().enumerate() {
        let name = format!("proved_{}", at + 1);
        text.push_str(&format!(
            "Lemma {name} : forall C : Proof.Spec.Constants,\n  {statement}.\nProof. {proof} Qed.\n"
        ));
        names.push(name);
    }
    text.push_str(&format!("Definition proved := ({}).\n", names.join(", ")));
    text + &printed("proved")
}

fn step_statements(properties: &[String]) -> Vec<(String, String)> {
    let mut stated = vec![
        (
            "Proof.Spec.Init (Proof.Exec.den Proof.Exec.initX) /\\ \
             forall st, Proof.Spec.Init st -> Proof.Exec.Same st (Proof.Exec.den Proof.Exec.initX)"
                .to_owned(),
            "intros C. exact Proof.Exec.init_ok.".to_owned(),
        ),
        (
            "forall sx y, Stdlib.Lists.List.In y (Proof.Exec.nextX sx) -> \
             Proof.Spec.Next (Proof.Exec.den sx) (Proof.Exec.den y)"
                .to_owned(),
            "intros C. exact Proof.Exec.next_sound.".to_owned(),
        ),
        (
            "forall sx st, Proof.Spec.Next (Proof.Exec.den sx) st -> \
             exists y, Stdlib.Lists.List.In y (Proof.Exec.nextX sx) /\\ \
             Proof.Exec.Same st (Proof.Exec.den y)"
                .to_owned(),
            "intros C. exact Proof.Exec.next_complete.".to_owned(),
        ),
    ];
    for property in properties {
        stated.push((
            format!(
                "forall sx, UltraState.Finite.decides \
                 (Proof.Spec.{property} (Proof.Exec.den sx)) (Proof.Exec.{property}X sx)"
            ),
            format!("intros C. exact Proof.Exec.{property}_ok."),
        ));
    }
    stated
}

fn field_statements(field: &StateField) -> [(String, String); 2] {
    let name = field.name();
    let same_proof = format!(
        "intros C a b H. unfold Proof.Exec.Same in H. \
         repeat match goal with K : _ /\\ _ |- _ => destruct K end. \
         first [ assumption | fail 1 \"Same does not compare the variable {name}\" ]."
    );
    if field.is_set() {
        [
            (
                format!(
                    "forall sx y, Proof.Spec.{name} (Proof.Exec.den sx) y <-> \
                     Stdlib.Lists.List.In y (Proof.Exec.{name}X sx)"
                ),
                "intros C sx y. reflexivity.".to_owned(),
            ),
            (
                format!(
                    "forall a b, Proof.Exec.Same a b -> \
                     forall y, Proof.Spec.{name} a y <-> Proof.Spec.{name} b y"
                ),
                same_proof,
            ),
        ]
    } else {
        [
            (
                format!("forall sx, Proof.Spec.{name} (Proof.Exec.den sx) = Proof.Exec.{name}X sx"),
                "intros C sx. reflexivity.".to_owned(),
            ),
            (
                format!(
                    "forall a b, Proof.Exec.Same a b -> Proof.Spec.{name} a = Proof.Spec.{name} b"
                ),
                same_proof,
            ),
        ]
    }
}

fn simulation_statements(properties: &[String]) -> Vec<(String, String)> {
    let mut stated = vec![(
        "forall a b a', Proof.Exec.Same a b -> Proof.Spec.Next a a' -> \
         exists b', Proof.Spec.Next b b' /\\ Proof.Exec.Same a' b'"
            .to_owned(),
        "intros C. exact Proof.Exec.Next_same.".to_owned(),
    )];
    for property in properties {
        stated.push((
            format!(
                "forall a b, Proof.Exec.Same a b -> Proof.Spec.{property} a -> Proof.Spec.{property} b"
            ),
            format!("intros C. exact Proof.Exec.{property}_same."),
        ));
        stated.push((
            format!(
                "(forall sx, UltraState.Cluster.Reachable \
                 (fun x => x = Proof.Exec.initX) \
                 (fun x y => Stdlib.Lists.List.In y (Proof.Exec.nextX x)) sx -> \
                 Proof.Exec.{property}X sx = true) -> \
                 forall st, UltraState.Cluster.Reachable Proof.Spec.Init Proof.Spec.Next st -> \
                 Proof.Spec.{property} st"
            ),
            format!("intros C. exact Proof.Exec.{property}_explored."),
        ));
    }
    stated
}
