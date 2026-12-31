// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//! What the gate states of each claim, in the files it writes itself.

use crate::utils_tests::toy_gate::{lemma_of, ToyGate, CLUSTER, COUNTER};

const SPEC: &str = "examples/cluster/rocq/out/Spec.v";

/// The text of the gate's file on `name` of the translated specification, with one space for all
/// white space.
fn probe(toy: &ToyGate, name: &str) -> String {
    let text = toy.probe(CLUSTER, name);
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// How the lemma `name` ends when the translated specification has it.
fn ended(toy: &ToyGate, name: &str) -> String {
    let file = format!("examples/cluster/rocq/hand/{name}.v");
    toy.put(&file, "From Proof Require Inv.\n");
    let (proved, _) = toy.prove(CLUSTER, &[name]);
    lemma_of(&proved, name)
}

#[test]
fn the_theorem_and_the_witness() {
    let toy = ToyGate::new();
    assert!(toy.prove(COUNTER, &[]).0.is_proved());
    let theorem = "\
From UltraState Require Cluster.
From Proof Require Spec.
Definition stated_Bounded : Prop :=
  forall C : Proof.Spec.Constants, Proof.Spec.Assumptions ->
  forall st, UltraState.Cluster.Reachable Proof.Spec.Init Proof.Spec.Next st ->
  Proof.Spec.Bounded st.
Definition stated_Low : Prop :=
  forall C : Proof.Spec.Constants, Proof.Spec.Assumptions ->
  forall st, UltraState.Cluster.Reachable Proof.Spec.Init Proof.Spec.Next st ->
  Proof.Spec.Low st.
From Proof Require Safety.
Definition proved_Bounded : stated_Bounded := @Proof.Safety.Bounded_safe.
Definition proved_Low : stated_Low := @Proof.Safety.Low_safe.
Definition proved := (proved_Bounded, proved_Low, tt).
Set Printing Fully Qualified.
Set Printing Width 100000.
Set Printing Depth 100000.
Print Assumptions proved.
";
    assert_eq!(toy.probe(COUNTER, "Safety"), theorem);
    let witness = toy.probe(COUNTER, "Witness");
    assert!(
        witness.contains(
            "Proof.Spec.Next st /\\ ~ Proof.Spec.Init st.\nFrom Proof Require Witness.\n"
        ),
        "{witness}"
    );
    assert!(witness.contains("\nDefinition proved : stated := @Proof.Witness.witness.\n"));
    let own = toy.probe(COUNTER, "Step");
    assert!(
        own.contains("\nDefinition proved := a_proof _ (@Proof.Step.Step).\n"),
        "{own}"
    );
}

#[test]
fn the_lemmas_of_a_cluster() {
    let toy = ToyGate::new();
    assert!(toy.prove(CLUSTER, &[]).0.is_proved());
    for (name, statement) in [
        ("I_A", "Require Import Spec A. Definition stated : Prop := forall C : Constants, Assumptions -> forall st, Init st -> A st. "),
        ("P_Safe", "Require Import Spec Inv. Definition stated : Prop := forall C : Constants, Assumptions -> forall st, Invariant st -> Safe st. "),
        ("L_A_Tick", "Require Import Spec Terms A A_B Inv. Definition stated : Prop := forall C : Constants, Assumptions -> forall st st' p, Invariant st -> Server p -> LocalEventOK (Tick) -> Take p (Tick) st st' -> A st'. "),
        // The longer of two conjuncts of which one begins with the other.
        ("L_A_B_Full", "forall st st' p a1 a2, Invariant st -> Server p -> net st (Full a1 a2) -> to_of (Full a1 a2) = p -> Take p (of_message (Full a1 a2)) st st' -> A_B st'. "),
    ] {
        let text = probe(&toy, name);
        assert!(text.contains(statement), "{text}");
        let loaded = format!("{statement}From Proof Require {name}. Lemma proved : stated. ");
        assert!(text.contains(&loaded), "{text}");
        assert!(text.contains(&format!("(@Proof.{name}.{name}")), "{text}");
        assert!(text.ends_with(" Print Assumptions proved."), "{text}");
    }
    assert!(probe(&toy, "cases_C2_One_start")
        .contains("Cases.C2_One_start.all_cases = true := Cases.C2_One_start.agree. "));
}

#[test]
fn the_arguments_of_an_event_and_of_a_message() {
    let toy = ToyGate::new();
    assert_eq!(ended(&toy, "L_A_Tell"), "proved");
    assert!(probe(&toy, "L_A_Tell").contains("LocalEventOK (Tell a1) -> Take p (Tell a1) st st'"));
    assert_eq!(ended(&toy, "L_A_Two"), "proved");
    assert!(probe(&toy, "L_A_Two").contains("net st (Two a1 a2 a3) -> "));
}

#[test]
fn the_lemmas_of_a_single_machine() {
    let toy = ToyGate::new();
    let text = toy.scratch.read(SPEC);
    let at = text.find("Definition Next").unwrap();
    let next =
        "Definition Next (st st' : State) : Prop := exists e, EventOK e /\\ Take e st st'.\nEnd Machine.\n";
    toy.put(SPEC, &(text[..at].to_owned() + next));
    assert_eq!(ended(&toy, "L_A_Tell"), "proved");
    let stated = probe(&toy, "L_A_Tell");
    let statement =
        "forall st st' a1, Invariant st -> EventOK (Tell a1) -> Take (Tell a1) st st' -> A st'.";
    assert!(stated.contains(statement), "{stated}");
    assert!(!stated.contains("take_moves"), "{stated}");
    // A message is no event of it.
    assert_eq!(
        ended(&toy, "L_A_Full"),
        "refused: L_A_Full is the name of no lemma of the generated proof"
    );
}

#[test]
fn names_of_no_lemma() {
    for name in [
        "I_Nothing",
        "P_Nothing",
        "L_Nothing_Tick",
        "L_A",
        "L_ATick",
        "L_A_Nothing",
        "Other",
    ] {
        let toy = ToyGate::new();
        let why = format!("refused: {name} is the name of no lemma of the generated proof");
        assert_eq!(ended(&toy, name), why);
    }
}

#[test]
fn a_spec_that_is_not_as_generated() {
    for (from, to) in [
        ("Definition Next (st st'", "Definition Next (a b"),
        ("exists p, ", "exists q, "),
        ("exists m, ", "exists n, "),
    ] {
        let toy = ToyGate::new();
        let text = toy.scratch.read(SPEC);
        assert!(text.contains(from));
        toy.put(SPEC, &text.replace(from, to));
        assert_eq!(
            ended(&toy, "L_A_Tick"),
            "refused: Spec.v has no Next as rocq_gen writes it"
        );
    }
}

#[test]
fn what_the_cases_compute_is_the_specification() {
    let toy = ToyGate::new();
    assert!(toy
        .prove(CLUSTER, &["comparison"])
        .0
        .outcomes()
        .values()
        .all(ultrastate_receipts::Outcome::holds));
    let text = probe(&toy, "Exec");
    let stated =
        |statement: &str| text.contains(&format!(" : forall C : Constants, {statement}. Proof. "));
    for statement in [
        "Init (den initX) /\\ forall st, Init st -> Same st (den initX)",
        "forall sx y, List.In y (nextX sx) -> Next (den sx) (den y)",
        "forall sx st, Next (den sx) st -> exists y, List.In y (nextX sx) /\\ Same st (den y)",
        "decides Assumptions AssumptionsX",
        "forall sx, decides (Safe (den sx)) (SafeX sx)",
        "forall sx, nodes (den sx) = nodesX sx",
        "forall a b, Same a b -> forall p, Server p -> nodes a p = nodes b p",
        "forall sx y, net (den sx) y <-> List.In y (netX sx)",
        "forall a b, Same a b -> forall y, net a y <-> net b y",
        "forall sx, count (den sx) = countX sx",
        "forall a b, Same a b -> count a = count b",
        "forall sx i1 y, votes (den sx) i1 y <-> List.In y (votesX sx i1)",
        "forall a b a', Same a b -> Next a a' -> exists b', Next b b' /\\ Same a' b'",
        "forall a b, Same a b -> Safe a -> Safe b",
        "(forall sx, Reachable (fun x => x = initX) (fun x y => List.In y (nextX x)) sx -> SafeX sx = true) -> forall st, Reachable Init Next st -> Safe st",
    ] {
        assert!(stated(statement), "{statement}\n{text}");
    }
    assert!(!text.contains("votes a"), "{text}");
    assert!(!text.contains("StateXOK"), "{text}");
    let count = text.matches("Lemma proved_").count();
    let all: Vec<String> = (1..=count).map(|at| format!("proved_{at}")).collect();
    assert!(text.contains(&format!("Definition proved := ({}). ", all.join(", "))));
}

#[test]
fn state_x_ok_is_tied_to_type_ok_units_and_omits_unbound_index_properties() {
    let toy = ToyGate::new();
    let spec = "\
From UltraState Require Cluster.
Record State := mkState { nodes : Z -> Node; net : Message -> Prop; full : Z -> Prop }.
Definition Init (st : State) : Prop :=
  (forall q, Server q -> nodes st q = InitNode q) /\\ (forall m, ~ net st m) /\\ (forall x, ~ full st x).
Definition Next (st st' : State) : Prop :=
  exists p, Server p /\\
    ((exists e, LocalEventOK e /\\ Take p e st st') \\/
     (exists m, net st m /\\ to_of m = p /\\ Take p (of_message m) st st')).
Definition HeardOfFull (st : State) : Prop :=
  forall p, Server p -> heard (nodes st p) <> Nil -> count (nodes st (heard (nodes st p))) = Max.
Definition FullIsFull (st : State) : Prop :=
  forall p, Server p -> full st p -> count (nodes st p) = Max.
Definition Assumptions : Prop := True.
";
    toy.put(SPEC, spec);
    toy.put(
        "examples/cluster/rocq/proof.txt",
        "module ToyInvariant\ninvariant Inv\nproperty HeardOfFull\nproperty FullIsFull\nconfiguration config/2-One.cfg\n",
    );
    toy.put(
        "examples/cluster/rocq/out/inv/TypeOK_nodes.v",
        "From Proof Require Spec.\n",
    );
    toy.put(
        "examples/cluster/rocq/out/inv/TypeOK_net.v",
        "From Proof Require Spec.\n",
    );
    toy.put(
        "examples/cluster/rocq/out/inv/TypeOK_full.v",
        "From Proof Require Spec.\n",
    );
    toy.compute_cases();
    let (proved, report) = toy.prove(CLUSTER, &["comparison"]);
    assert!(
        proved
            .outcomes()
            .values()
            .all(ultrastate_receipts::Outcome::holds),
        "{report}"
    );
    let text = probe(&toy, "Exec");
    assert!(
        text.contains(
            "forall sx, StateXOK sx = (TypeOK_nodes (den sx) /\\ TypeOK_net (den sx) /\\ TypeOK_full (den sx)). Proof. intros C sx. reflexivity. Qed."
        ),
        "{text}"
    );
    assert!(text.contains("Proof.Exec.Next_same"), "{text}");
    assert!(text.contains("Proof.Exec.FullIsFull_same"), "{text}");
    assert!(text.contains("Proof.Exec.FullIsFull_explored"), "{text}");
    assert!(!text.contains("HeardOfFull_same"), "{text}");
    assert!(!text.contains("HeardOfFull_explored"), "{text}");
}

#[test]
fn same_safety_checks_parenthesized_helpers_ranges_and_shadowing() {
    let toy = ToyGate::new();
    let spec = "\
From UltraState Require Cluster.
Record State := mkState { nodes : Z -> Node; net : Message -> Prop; votes : Z -> Z -> Z * Z -> Prop }.
Definition Init (st : State) : Prop :=
  (forall q, Legislator q -> nodes st q = InitNode q) /\\
  (forall m, ~ net st m) /\\
  (forall q q0 x, Legislator q -> 0 <= q0 <= MaxNumber -> ~ votes st q q0 x).
Definition Next (st st' : State) : Prop :=
  exists p, Legislator p /\\
    ((exists e, LocalEventOK e /\\ Take p e st st') \\/
     (exists m, net st m /\\ to_of m = p /\\ Take p (of_message m) st st')).
Definition Helper (st : State) (x y : Z) : Prop := count (nodes st x) = count (nodes st y).
Definition BadHelperArg (st : State) : Prop :=
  forall p, Legislator p -> Helper st (nodes st (bad p)) p.
Definition ChosenIn (st : State) (i b d : Z) : Prop :=
  forall p, Legislator p -> votes st p i (b, d).
Definition SafeMulti (st : State) : Prop :=
  forall p, Legislator p -> forall i, 0 <= i <= MaxNumber -> ChosenIn st i (outcome (nodes st p)) (outcome (nodes st p)).
Definition BadRange (st : State) : Prop :=
  forall p, Legislator p -> forall i, 0 <= i <= 999 -> ChosenIn st i 0 0.
Definition ShadowLet (st : State) : Prop :=
  forall p, Legislator p -> let p := 999 in count (nodes st p) = 0.
Definition ShadowInner (st : State) : Prop :=
  forall p, Legislator p -> (forall p, Legislator p -> count (nodes st p) = 0) /\\ count (nodes st p) = 0.
Definition Assumptions : Prop := True.
";
    toy.put(SPEC, spec);
    toy.put(
        "examples/cluster/rocq/proof.txt",
        "module ToyInvariant\nproperty BadHelperArg\nproperty SafeMulti\nproperty BadRange\nproperty ShadowLet\nproperty ShadowInner\nconfiguration config/2-One.cfg\n",
    );
    toy.put(
        "examples/cluster/rocq/out/inv/TypeOK_nodes.v",
        "From Proof Require Spec.\n",
    );
    toy.compute_cases();
    let (proved, report) = toy.prove(CLUSTER, &["comparison"]);
    assert!(
        proved
            .outcomes()
            .values()
            .all(ultrastate_receipts::Outcome::holds),
        "{report}"
    );
    let text = probe(&toy, "Exec");
    assert!(!text.contains("StateXOK"), "{text}");
    assert!(text.contains("Proof.Exec.SafeMulti_same"), "{text}");
    assert!(!text.contains("BadHelperArg_same"), "{text}");
    assert!(!text.contains("BadRange_same"), "{text}");
    assert!(!text.contains("ShadowLet_same"), "{text}");
    assert!(text.contains("Proof.Exec.ShadowInner_same"), "{text}");
}
