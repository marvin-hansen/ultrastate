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
  forallb (fun x => due a x =? due b x) (members Slots) && ((first a =? first b) && Bool.eqb (fresh a) (fresh b)).
Definition Message_eqb (a b : Message) : bool :=
  match a, b with
  | Expired a1, Expired b1 => a1 =? b1
  end.

Lemma NodeEq_ok : forall a b, decides (NodeEq a b) (Node_eqb a b).
Proof. intros. unfold NodeEq, Node_eqb. decide_by ltac:(first [ apply d_pair | apply d_list ]). Qed.
Lemma Message_eqb_ok : forall a b, decides (a = b) (Message_eqb a b).
Proof. decide_fields ltac:(first [ apply d_pair | apply d_list ]). Qed.
Ltac equal := first [ apply Message_eqb_ok | apply d_pair | apply d_list ].

(* A state whose sets are lists, and the state of the specification it stands for. *)
Record StateX := mkStateX { tableX : Node }.
Definition den (sx : StateX) : State :=
  mkState (tableX sx).
(* The same state: the same values and the same elements in each set. *)
Definition Same (a b : State) : Prop :=
  (table a = table b).

Definition EventX : list Event :=
  flat_map (fun a1 => flat_map (fun a2 => [Arm a1 a2]) (zr 0 MaxTime)) (members Slots) ++
  flat_map (fun a1 => [Disarm a1]) (members Slots) ++
  flat_map (fun a1 => [Expire a1]) (zr 0 MaxTime).

Definition initX : StateX := mkStateX InitNode.
Definition takeX (e : Event) (sx : StateX) : StateX := mkStateX (node (Step (tableX sx) e)).
Definition nextX (sx : StateX) : list StateX := map (fun e => takeX e sx) EventX.

(* The domain of each variable of StateX, unfolded in State order. *)
Definition StateXOK (sx : StateX) : Prop := NodeOK (tableX sx).

(* The two forms agree. *)
Lemma EventX_ok : forall e, EventOK e <-> In e EventX.
Proof.
  intros e. unfold EventX. split.
  - destruct e; simpl EventOK; intros H; in_union.
  - intros H. from_union; simpl; in_domains.
Qed.

Theorem init_ok : Init (den initX) /\ forall st, Init st -> Same st (den initX).
Proof. split; [reflexivity | intros st H; exact H]. Qed.
Theorem next_sound : forall sx y, In y (nextX sx) -> Next (den sx) (den y).
Proof.
  intros sx y H. apply in_map_iff in H. destruct H as [e [<- He]]. exists e.
  split; [apply EventX_ok, He | reflexivity].
Qed.
Theorem next_complete : forall sx st, Next (den sx) st -> exists y, In y (nextX sx) /\ Same st (den y).
Proof.
  intros sx st [e [He H]]. exists (takeX e sx). split; [|exact H].
  apply in_map_iff. exists e. split; [reflexivity | apply EventX_ok, He].
Qed.

(* The properties, decided. *)
Definition FirstIsEarliestX (sx : StateX) : bool :=
  negb (fresh (tableX sx)) ||
  existsb (fun x => due (tableX sx) x =? first (tableX sx)) (members Slots) &&
  forallb (fun x0 => first (tableX sx) <=? due (tableX sx) x0) (members Slots).
Theorem FirstIsEarliest_ok : forall sx, decides (FirstIsEarliest (den sx)) (FirstIsEarliestX sx).
Proof. intros. unfold FirstIsEarliest, FirstIsEarliestX. cbn [table den]. decide_by ltac:(first [ equal ]). Qed.
Definition NoneEarlierX (sx : StateX) : bool :=
  forallb (fun x => first (tableX sx) <=? due (tableX sx) x) (members Slots).
Theorem NoneEarlier_ok : forall sx, decides (NoneEarlier (den sx)) (NoneEarlierX sx).
Proof. intros. unfold NoneEarlier, NoneEarlierX. cbn [table den]. decide_by ltac:(first [ apply FirstIsEarliest_ok | equal ]). Qed.
Definition AssumptionsX : bool := ((0 <=? Slots) && negb (Slots =? 0)) && (0 <=? MaxTime).
Theorem Assumptions_ok : decides Assumptions AssumptionsX.
Proof. unfold Assumptions, AssumptionsX. decide_by equal. Qed.

(* Same states behave alike, and exploration covers Reachable. *)
Lemma Same_refl : forall a, Same a a.
Proof. intros a. unfold Same. reflexivity. Qed.
Lemma Same_sym : forall a b, Same a b -> Same b a.
Proof. intros a b H. unfold Same in *. symmetry. exact H. Qed.
Lemma Same_trans : forall a b c, Same a b -> Same b c -> Same a c.
Proof. intros a b c H1 H2. unfold Same in *. etransitivity; eassumption. Qed.

Theorem Next_same : forall a b a', Same a b -> Next a a' -> exists b', Next b b' /\ Same a' b'.
Proof.
  intros a b a' HS [e [He HT]]. exists a'. split; [exists e; split; [exact He|] | exact (Same_refl a')].
  unfold Take in *. unfold Same in HS. rewrite <- HS. exact HT.
Qed.
Definition ReachableX (sx : StateX) : Prop :=
  Reachable (fun x => x = initX) (fun x y => In y (nextX x)) sx.

Lemma reachable_exec : forall st, Reachable Init Next st -> exists sx, ReachableX sx /\ Same st (den sx).
Proof.
  intros st H. induction H as [st HI | st st' _ [sx [HR HS]] HN].
  - exists initX. split; [apply RInit; reflexivity | exact (proj2 init_ok st HI)].
  - destruct (Next_same st (den sx) st' HS HN) as [b' [HN' HS']].
    destruct (next_complete sx b' HN') as [y [Hy HSy]].
    exists y. split; [exact (RNext _ _ sx y HR Hy) | exact (Same_trans st' b' (den y) HS' HSy)].
Qed.
Theorem FirstIsEarliest_same : forall a b, Same a b -> FirstIsEarliest a -> FirstIsEarliest b.
Proof. intros. unfold Same in *. unfold FirstIsEarliest in *. rewrite <- H. assumption. Qed.
Theorem FirstIsEarliest_explored : (forall sx, ReachableX sx -> FirstIsEarliestX sx = true) -> forall st, Reachable Init Next st -> FirstIsEarliest st.
Proof.
  intros Hall st HR. destruct (reachable_exec st HR) as [sx [HX HS]].
  eapply FirstIsEarliest_same; [exact (Same_sym st (den sx) HS)|].
  apply FirstIsEarliest_ok. apply Hall. exact HX.
Qed.
Theorem NoneEarlier_same : forall a b, Same a b -> NoneEarlier a -> NoneEarlier b.
Proof. intros. unfold Same in *. unfold NoneEarlier in *. rewrite <- H. assumption. Qed.
Theorem NoneEarlier_explored : (forall sx, ReachableX sx -> NoneEarlierX sx = true) -> forall st, Reachable Init Next st -> NoneEarlier st.
Proof.
  intros Hall st HR. destruct (reachable_exec st HR) as [sx [HX HS]].
  eapply NoneEarlier_same; [exact (Same_sym st (den sx) HS)|].
  apply NoneEarlier_ok. apply Hall. exact HX.
Qed.

End Exec.
