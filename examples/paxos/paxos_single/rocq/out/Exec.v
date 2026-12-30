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
  ((outcome a =? outcome b) &&
    ((lastTried a =? lastTried b) &&
      ((prevBal a =? prevBal b) &&
        ((prevDec a =? prevDec b) &&
          ((nextBal a =? nextBal b) &&
            (Status_eqb (status a) (status b) &&
              (forallb (fun x => VoteSlot_eqb (prevVotes a x) (prevVotes b x)) (members N) &&
                (forallb (fun x => Bool.eqb (quorum a x) (quorum b x)) (members N) &&
                  (forallb (fun x => Bool.eqb (voters a x) (voters b x)) (members N) && (decree a =? decree b)))))))))).
Definition Message_eqb (a b : Message) : bool :=
  match a, b with
  | NextBallot a1 a2, NextBallot b1 b2 => (a1 =? b1) && (a2 =? b2)
  | LastVote a1 a2 a3 a4 a5, LastVote b1 b2 b3 b4 b5 =>
    (a1 =? b1) && ((a2 =? b2) && ((a3 =? b3) && ((a4 =? b4) && (a5 =? b5))))
  | BeginBallot a1 a2 a3, BeginBallot b1 b2 b3 => (a1 =? b1) && ((a2 =? b2) && (a3 =? b3))
  | Voted a1 a2 a3, Voted b1 b2 b3 => (a1 =? b1) && ((a2 =? b2) && (a3 =? b3))
  | Success a1 a2, Success b1 b2 => (a1 =? b1) && (a2 =? b2)
  | _, _ => false
  end.

Lemma Status_eqb_ok : forall a b, decides (a = b) (Status_eqb a b).
Proof. decide_constructors. Qed.
Lemma VoteSlot_eqb_ok : forall a b, decides (a = b) (VoteSlot_eqb a b).
Proof. unfold VoteSlot_eqb. decide_fields ltac:(first [ apply Status_eqb_ok | apply d_pair | apply d_list ]). Qed.
Lemma NodeEq_ok : forall a b, decides (NodeEq a b) (Node_eqb a b).
Proof. intros. unfold NodeEq, Node_eqb. decide_by ltac:(first [ apply Status_eqb_ok | apply VoteSlot_eqb_ok | apply d_pair | apply d_list ]). Qed.
Lemma Message_eqb_ok : forall a b, decides (a = b) (Message_eqb a b).
Proof. decide_fields ltac:(first [ apply Status_eqb_ok | apply VoteSlot_eqb_ok | apply d_pair | apply d_list ]). Qed.
Ltac equal := first [ apply Status_eqb_ok | apply VoteSlot_eqb_ok | apply Message_eqb_ok | apply d_pair | apply d_list ].

(* A state whose sets are lists, and the state of the specification it stands for. *)
Record StateX := mkStateX { nodesX : Z -> Node; netX : list Message; votesX : Z -> list (Z * Z) }.
Definition den (sx : StateX) : State :=
  mkState (nodesX sx) (fun y => In y (netX sx)) (fun q y => In y (votesX sx q)).
(* The same state: the same values and the same elements in each set. *)
Definition Same (a b : State) : Prop :=
  (forall q, Priest q -> nodes a q = nodes b q) /\
  (forall y, net a y <-> net b y) /\
  (forall q, Priest q -> forall y, votes a q y <-> votes b q y).

Definition local_events : list Event :=
  flat_map (fun a1 => [TryNewBallot a1]) (zr 0 MaxBallot) ++
  flat_map (fun a1 => [SendNextBallot a1]) (members N) ++
  flat_map (fun a1 => [SendBeginBallot a1]) (members N) ++
  flat_map (fun a1 => [SendSuccess a1]) (members N) ++
  flat_map (fun a1 => flat_map (fun a2 => [StartPolling (mem a1) a2]) (zr 0 MaxDecree)) (subsets (members N)) ++
  [SendLastVote] ++
  [SendVoted] ++
  [Succeed] ++
  [Forget].

Definition initX : StateX := mkStateX (fun q => InitNode q) [] (fun q => []).
Definition takeX (p : Z) (e : Event) (sx : StateX) : list StateX :=
  let r := Step (nodesX sx p) e in
  if negb (Node_eqb (node r) (nodesX sx p)) ||
     negb (forallb (fun m => existsb (Message_eqb m) (netX sx)) (out r))
  then [mkStateX (upd (nodesX sx) p (node r)) (netX sx ++ out r)
          (fun q =>
              if negb (prevBal (node r) =? prevBal (nodesX sx p))
              then if q =? p then votesX sx q ++ [(prevBal (node r), prevDec (node r))] else votesX sx q
              else votesX sx q)]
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
              negb (negb (outcome (nodesX sx p) =? NoDecree) && negb (outcome (nodesX sx q) =? NoDecree)) ||
              (outcome (nodesX sx p) =? outcome (nodesX sx q))) (members N)) (members N).
Theorem Consistent_ok : forall sx, decides (Consistent (den sx)) (ConsistentX sx).
Proof. intros. unfold Consistent, ConsistentX. cbn [nodes net votes den]. decide_by ltac:(first [ equal ]). Qed.
Definition VotedForX (sx : StateX) (a : Z) (b : Z) (v : Z) : bool :=
  existsb ((pair_eqb Z.eqb Z.eqb) (b, v)) (votesX sx a).
Theorem VotedFor_ok : forall sx a b v, decides (VotedFor (den sx) a b v) (VotedForX sx a b v).
Proof. intros. unfold VotedFor, VotedForX. cbn [nodes net votes den]. decide_by ltac:(first [ apply Consistent_ok | equal ]). Qed.
Definition ChosenAtX (sx : StateX) (b : Z) (v : Z) : bool :=
  existsb (fun Q0 => majb N (mem Q0) && forallb (fun a => negb (mem Q0 a) || VotedForX sx a b v) (members N))
    (subsets (members N)).
Theorem ChosenAt_ok : forall sx b v, decides (ChosenAt (den sx) b v) (ChosenAtX sx b v).
Proof. intros. unfold ChosenAt, ChosenAtX. cbn [nodes net votes den]. decide_by ltac:(first [ apply Consistent_ok | apply VotedFor_ok | equal ]). Qed.
Definition chosenX (sx : StateX) (x : Z) : bool :=
  ((0 <=? x) && (x <=? MaxDecree)) && existsb (fun b => ChosenAtX sx b x) (zr 0 MaxBallot).
Theorem chosen_ok : forall sx x, decides (chosen (den sx) x) (chosenX sx x).
Proof. intros. unfold chosen, chosenX. cbn [nodes net votes den]. decide_by ltac:(first [ apply Consistent_ok | apply VotedFor_ok | apply ChosenAt_ok | equal ]). Qed.
Definition OutcomeChosenX (sx : StateX) : bool :=
  forallb (fun p => negb (negb (outcome (nodesX sx p) =? NoDecree)) || chosenX sx (outcome (nodesX sx p)))
    (members N).
Theorem OutcomeChosen_ok : forall sx, decides (OutcomeChosen (den sx)) (OutcomeChosenX sx).
Proof. intros. unfold OutcomeChosen, OutcomeChosenX. cbn [nodes net votes den]. decide_by ltac:(first [ apply Consistent_ok | apply VotedFor_ok | apply ChosenAt_ok | apply chosen_ok | equal ]). Qed.
Definition AssumptionsX : bool :=
  ((0 <=? N) && negb (N =? 0)) && ((0 <=? MaxBallot) && ((0 <=? MaxDecree) && Bool.eqb Buggy false)).
Theorem Assumptions_ok : decides Assumptions AssumptionsX.
Proof. unfold Assumptions, AssumptionsX. decide_by equal. Qed.

End Exec.
