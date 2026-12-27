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

Definition Message_eqb (a b : Message) : bool :=
  match a, b with
  | TimeoutNow a1 a2, TimeoutNow b1 b2 => (a1 =? b1) && (a2 =? b2)
  end.

Lemma Node_eqb_ok : forall a b, decides (a = b) (Node_eqb a b).
Proof. unfold Node_eqb. decide_fields ltac:(first [ apply d_pair | apply d_list ]). Qed.
Lemma NodeEq_ok : forall a b, decides (NodeEq a b) (Node_eqb a b).
Proof. intros. unfold NodeEq, Node_eqb. decide_by ltac:(first [ apply Node_eqb_ok | apply d_pair | apply d_list ]). Qed.
Lemma Message_eqb_ok : forall a b, decides (a = b) (Message_eqb a b).
Proof. decide_fields ltac:(first [ apply Node_eqb_ok | apply d_pair | apply d_list ]). Qed.
Ltac equal := first [ apply Node_eqb_ok | apply Message_eqb_ok | apply d_pair | apply d_list ].

(* A state whose sets are lists, and the state of the specification it stands for. *)
Record StateX := mkStateX {
  nodesX : Z -> Node; netX : list Message; begunX : list (Z * Z * Z); heldX : list (Z * Z) }.
Definition den (sx : StateX) : State :=
  mkState (nodesX sx) (fun y => In y (netX sx)) (fun y => In y (begunX sx)) (fun y => In y (heldX sx)).
(* The same state: the same values and the same elements in each set. *)
Definition Same (a b : State) : Prop :=
  (forall q, Server q -> nodes a q = nodes b q) /\
  (forall y, net a y <-> net b y) /\
  (forall y, begun a y <-> begun b y) /\
  (forall y, held a y <-> held b y).

Definition local_events : list Event :=
  flat_map (fun a1 => flat_map (fun a2 => [Raft a1 a2]) bools) (zr 0 MaxTerm) ++
  flat_map (fun a1 => [Transfer a1]) (members N) ++
  flat_map (fun a1 => [Holds a1]) (members N) ++
  [Abort] ++
  [Restart].

Definition initX : StateX := mkStateX (fun q => InitNode q) [] [] [].
Definition takeX (p : Z) (e : Event) (sx : StateX) : list StateX :=
  let r := Step (nodesX sx p) e in
  if negb (Node_eqb (node r) (nodesX sx p)) ||
     negb (forallb (fun m => existsb (Message_eqb m) (netX sx)) (out r))
  then [mkStateX (upd (nodesX sx) p (node r)) (netX sx ++ out r)
          match e with
          | Transfer _ =>
            if negb (target (node r) =? target (nodesX sx p))
            then begunX sx ++ [(term (node r), p, target (node r))]
            else begunX sx
          | _ => begunX sx
          end
          match e with
          | Holds e_server =>
            if e_server =? target (nodesX sx p) then heldX sx ++ [(term (nodesX sx p), e_server)] else heldX sx
          | _ => heldX sx
          end]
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
Definition EndsWithItsTermX (sx : StateX) : bool :=
  forallb
    (fun p =>
        negb (negb (target (nodesX sx p) =? Nil)) ||
        leads (nodesX sx p) &&
        existsb ((pair_eqb (pair_eqb Z.eqb Z.eqb) Z.eqb) (term (nodesX sx p), p, target (nodesX sx p))) (begunX sx))
    (members N).
Theorem EndsWithItsTerm_ok : forall sx, decides (EndsWithItsTerm (den sx)) (EndsWithItsTermX sx).
Proof. intros. unfold EndsWithItsTerm, EndsWithItsTermX. cbn [nodes net begun held den]. decide_by ltac:(first [ equal ]). Qed.
Definition StandsWhenReadyX (sx : StateX) : bool :=
  forallb
    (fun p => negb (stand (nodesX sx p)) || existsb ((pair_eqb Z.eqb Z.eqb) (term (nodesX sx p), p)) (heldX sx))
    (members N).
Theorem StandsWhenReady_ok : forall sx, decides (StandsWhenReady (den sx)) (StandsWhenReadyX sx).
Proof. intros. unfold StandsWhenReady, StandsWhenReadyX. cbn [nodes net begun held den]. decide_by ltac:(first [ apply EndsWithItsTerm_ok | equal ]). Qed.
Definition AssumptionsX : bool := ((0 <=? N) && negb (N =? 0)) && ((0 <=? MaxTerm) && Bool.eqb Buggy false).
Theorem Assumptions_ok : decides Assumptions AssumptionsX.
Proof. unfold Assumptions, AssumptionsX. decide_by equal. Qed.

End Exec.
