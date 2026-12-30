(* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
 *
 * Licensed under the Apache License, Version 2.0 (the "License").
 * SPDX-License-Identifier: Apache-2.0
 *)
From Stdlib Require Import ZArith Lia List Bool.
From UltraState Require Import Ranges Majority Update Finite Cluster.
From Proof Require Import Spec.
Import ListNotations.
Open Scope Z_scope.

Section Exec.
Context {C : Constants}.

Definition Node_eqb (a b : Node) : bool :=
  (me a =? me b) &&
  (forallb (fun x => outcome a x =? outcome b x) (zr 0 MaxNumber) &&
    ((lastTried a =? lastTried b) &&
      ((nextBal a =? nextBal b) &&
        (forallb (fun x => prevBal a x =? prevBal b x) (zr 0 MaxNumber) &&
          (forallb (fun x => prevDec a x =? prevDec b x) (zr 0 MaxNumber) &&
            (Status_eqb (status a) (status b) &&
              (forallb (fun x => Bool.eqb (senders a x) (senders b x)) (members N) &&
                (forallb (fun x => Vote_eqb (maxVote a x) (maxVote b x)) (zr 0 MaxNumber) &&
                  (forallb (fun x => Bool.eqb (quorum a x) (quorum b x)) (members N) &&
                    (forallb (fun x => decree a x =? decree b x) (zr 0 MaxNumber) &&
                      forallb (fun x => forallb (fun x0 => Bool.eqb (voters a x x0) (voters b x x0)) (members N))
                        (zr 0 MaxNumber))))))))))).
Definition Message_eqb (a b : Message) : bool :=
  match a, b with
  | NextBallot a1 a2 a3, NextBallot b1 b2 b3 => (a1 =? b1) && ((a2 =? b2) && (a3 =? b3))
  | LastVote a1 a2 a3 a4 a5, LastVote b1 b2 b3 b4 b5 =>
    (a1 =? b1) && ((a2 =? b2) && ((a3 =? b3) && (list_eqb Vote_eqb a4 b4 && list_eqb Z.eqb a5 b5)))
  | BeginBallot a1 a2 a3 a4 a5, BeginBallot b1 b2 b3 b4 b5 =>
    (a1 =? b1) && ((a2 =? b2) && (list_eqb Bool.eqb a3 b3 && ((a4 =? b4) && (a5 =? b5))))
  | Voted a1 a2 a3 a4, Voted b1 b2 b3 b4 => (a1 =? b1) && ((a2 =? b2) && ((a3 =? b3) && (a4 =? b4)))
  | Success a1 a2 a3, Success b1 b2 b3 => (a1 =? b1) && ((a2 =? b2) && (a3 =? b3))
  | _, _ => false
  end.

Lemma Status_eqb_ok : forall a b, decides (a = b) (Status_eqb a b).
Proof. decide_constructors. Qed.
Lemma Vote_eqb_ok : forall a b, decides (a = b) (Vote_eqb a b).
Proof. unfold Vote_eqb. decide_fields ltac:(first [ apply Status_eqb_ok | apply d_pair | apply d_list ]). Qed.
Lemma NodeEq_ok : forall a b, decides (NodeEq a b) (Node_eqb a b).
Proof. intros. unfold NodeEq, Node_eqb. decide_by ltac:(first [ apply Status_eqb_ok | apply Vote_eqb_ok | apply d_pair | apply d_list ]). Qed.
Lemma Message_eqb_ok : forall a b, decides (a = b) (Message_eqb a b).
Proof. decide_fields ltac:(first [ apply Status_eqb_ok | apply Vote_eqb_ok | apply d_pair | apply d_list ]). Qed.
Ltac equal := first [ apply Status_eqb_ok | apply Vote_eqb_ok | apply Message_eqb_ok | apply d_pair | apply d_list ].

(* A state whose sets are lists, and the state of the specification it stands for. *)
Record StateX := mkStateX { nodesX : Z -> Node; netX : list Message; votesX : Z -> Z -> list (Z * Z) }.
Definition den (sx : StateX) : State :=
  mkState (nodesX sx) (fun y => In y (netX sx)) (fun q q0 y => In y (votesX sx q q0)).
(* The same state: the same values and the same elements in each set. *)
Definition Same (a b : State) : Prop :=
  (forall q, Legislator q -> nodes a q = nodes b q) /\
  (forall y, net a y <-> net b y) /\
  (forall q, Legislator q -> forall q0, 0 <= q0 <= MaxNumber -> forall y, votes a q q0 y <-> votes b q q0 y).

Definition local_events : list Event :=
  flat_map (fun a1 => [TryNewBallot a1]) (zr 0 MaxBallot) ++
  flat_map (fun a1 => flat_map (fun a2 => [Propose a1 a2]) (zr 0 MaxDecree)) (zr 0 MaxNumber) ++
  [Forget].

Definition initX : StateX := mkStateX (fun q => InitNode q) [] (fun q q0 => []).
Definition takeX (p : Z) (e : Event) (sx : StateX) : list StateX :=
  let r := Step (nodesX sx p) e in
  if negb (Node_eqb (node r) (nodesX sx p)) ||
     negb (forallb (fun m => existsb (Message_eqb m) (netX sx)) (out r))
  then [mkStateX (upd (nodesX sx) p (node r)) (netX sx ++ out r)
          (fun q q0 =>
              if forallb (fun x => prevBal (node r) x =? prevBal (nodesX sx p) x) (zr 0 MaxNumber) &&
                forallb (fun x => prevDec (node r) x =? prevDec (nodesX sx p) x) (zr 0 MaxNumber)
              then votesX sx q q0
              else if q =? p
              then if negb (prevBal (node r) q0 =? prevBal (nodesX sx p) q0) ||
                  negb (prevDec (node r) q0 =? prevDec (nodesX sx p) q0)
                then votesX sx p q0 ++ [(prevBal (node r) q0, prevDec (node r) q0)]
                else votesX sx p q0
              else votesX sx q q0)]
  else [].
Definition nextX (sx : StateX) : list StateX :=
  successors N local_events of_message to_of netX takeX sx.

(* The two forms agree. *)
Lemma local_events_ok : forall e, LocalEventOK e <-> In e local_events.
Proof.
  intros e. unfold local_events. split.
  - destruct e; simpl LocalEventOK; intros H; try contradiction; in_union.
  - intros H. from_union; simpl; in_domains.
Qed.
Lemma guard_ok : forall p e sx, let r := Step (nodesX sx p) e in
  decides (~ NodeEq (node r) (nodesX sx p) \/ ~ (forall m, In m (out r) -> In m (netX sx)))
    (negb (Node_eqb (node r) (nodesX sx p)) ||
     negb (forallb (fun m => existsb (Message_eqb m) (netX sx)) (out r))).
Proof.
  intros. apply d_or; apply d_not; [apply NodeEq_ok|]. apply d_all_in. intros. apply d_in, Message_eqb_ok.
Qed.

Theorem init_ok : Init (den initX) /\ forall st, Init st -> Same st (den initX).
Proof.
  split; [unfold Init; simpl; conjuncts; auto|]. unfold Init, Same. simpl. intros st H.
  repeat match goal with H : _ /\ _ |- _ => destruct H end. conjuncts; initial.
Qed.
(* Every listed successor is one. *)
Lemma take_sound : forall p e sx y, In y (takeX p e sx) -> Take p e (den sx) (den y).
Proof.
  intros p e sx y H. unfold takeX in H.
  destruct (_ || _) eqn:G in H; [|destruct H]. apply (guard_ok p e sx) in G. destruct H as [<-|[]].
  unfold Take. split; [exact G|]. simpl. conjuncts; intros; [reflexivity | ..]; same_elements e.
Qed.
(* No other is one. *)
Lemma take_complete : forall p e sx st, Take p e (den sx) st -> exists y, In y (takeX p e sx) /\ Same st (den y).
Proof.
  intros p e sx st [G E]. unfold takeX. apply (guard_ok p e sx) in G. simpl in G. rewrite G.
  eexists. split; [left; reflexivity|]. unfold Same. simpl in *.
  repeat match goal with H : _ /\ _ |- _ => destruct H end.
  conjuncts; intros; rewrite_next; [reflexivity | ..]; same_elements e.
Qed.
Theorem next_sound : forall sx y, In y (nextX sx) -> Next (den sx) (den y).
Proof.
  intros sx y H. apply successors_in in H.
  destruct H as [p [Hp [[e [He H]]|[m [Hm [Ht H]]]]]]; exists p; (split; [exact Hp|]).
  - left. exists e. split; [apply local_events_ok, He | apply take_sound, H].
  - right. exists m. split; [exact Hm|]. split; [exact Ht | apply take_sound, H].
Qed.
Theorem next_complete : forall sx st, Next (den sx) st -> exists y, In y (nextX sx) /\ Same st (den y).
Proof.
  intros sx st [p [Hp [[e [He H]]|[m [Hm [Ht H]]]]]]; apply take_complete in H; destruct H as [y [Hy HS]]; exists y;
    (split; [apply successors_in; exists p; split; [exact Hp|] | exact HS]).
  - left. exists e. split; [apply local_events_ok, He | exact Hy].
  - right. exists m. auto.
Qed.

(* The properties, decided. *)
Definition ConsistentX (sx : StateX) : bool :=
  forallb
    (fun p =>
        forallb
          (fun q =>
              forallb
                (fun i =>
                    negb (negb (outcome (nodesX sx p) i =? NoDecree) && negb (outcome (nodesX sx q) i =? NoDecree)) ||
                    (outcome (nodesX sx p) i =? outcome (nodesX sx q) i)) (zr 0 MaxNumber)) (members N)) (members N).
Theorem Consistent_ok : forall sx, decides (Consistent (den sx)) (ConsistentX sx).
Proof. intros. unfold Consistent, ConsistentX. cbn [nodes net votes den]. decide_by ltac:(first [ equal ]). Qed.
Definition ChosenInX (sx : StateX) (i : Z) (b : Z) (d : Z) : bool :=
  existsb
    (fun Q0 =>
        majb N (mem Q0) &&
        forallb (fun p => negb (mem Q0 p) || existsb ((pair_eqb Z.eqb Z.eqb) (b, d)) (votesX sx p i)) (members N))
    (subsets (members N)).
Theorem ChosenIn_ok : forall sx i b d, decides (ChosenIn (den sx) i b d) (ChosenInX sx i b d).
Proof. intros. unfold ChosenIn, ChosenInX. cbn [nodes net votes den]. decide_by ltac:(first [ apply Consistent_ok | equal ]). Qed.
Definition ChosenX (sx : StateX) (i : Z) (x : Z) : bool :=
  ((0 <=? x) && (x <=? MaxDecree)) && existsb (fun b => ChosenInX sx i b x) (zr 0 MaxBallot).
Theorem Chosen_ok : forall sx i x, decides (Chosen (den sx) i x) (ChosenX sx i x).
Proof. intros. unfold Chosen, ChosenX. cbn [nodes net votes den]. decide_by ltac:(first [ apply Consistent_ok | apply ChosenIn_ok | equal ]). Qed.
Definition OutcomeChosenX (sx : StateX) : bool :=
  forallb
    (fun p =>
        forallb
          (fun i => negb (negb (outcome (nodesX sx p) i =? NoDecree)) || ChosenX sx i (outcome (nodesX sx p) i))
          (zr 0 MaxNumber)) (members N).
Theorem OutcomeChosen_ok : forall sx, decides (OutcomeChosen (den sx)) (OutcomeChosenX sx).
Proof. intros. unfold OutcomeChosen, OutcomeChosenX. cbn [nodes net votes den]. decide_by ltac:(first [ apply Consistent_ok | apply ChosenIn_ok | apply Chosen_ok | equal ]). Qed.
Definition OrderingX (sx : StateX) : bool :=
  forallb
    (fun x =>
        forallb
          (fun k =>
              negb
                (Status_eqb (status (nodesX sx x)) Polling &&
                  (IsImportant (decree (nodesX sx x) k) && (dec (maxVote (nodesX sx x) k) =? NoDecree))) ||
              forallb
                (fun i =>
                    forallb
                      (fun c =>
                          forallb
                            (fun d =>
                                negb ((k <=? i) && ((c <? lastTried (nodesX sx x)) && IsImportant d)) ||
                                negb (ChosenInX sx i c d)) (zr 0 MaxDecree)) (zr 0 MaxBallot)) (zr 0 MaxNumber))
          (zr 0 MaxNumber)) (members N).
Theorem Ordering_ok : forall sx, decides (Ordering (den sx)) (OrderingX sx).
Proof. intros. unfold Ordering, OrderingX. cbn [nodes net votes den]. decide_by ltac:(first [ apply Consistent_ok | apply ChosenIn_ok | apply Chosen_ok | apply OutcomeChosen_ok | equal ]). Qed.
Definition AssumptionsX : bool :=
  ((0 <=? N) && negb (N =? 0)) &&
  ((0 <=? MaxBallot) && ((0 <=? MaxDecree) && ((0 <=? MaxNumber) && Bool.eqb Buggy false))).
Theorem Assumptions_ok : decides Assumptions AssumptionsX.
Proof. unfold Assumptions, AssumptionsX. decide_by equal. Qed.

End Exec.
