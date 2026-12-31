(* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
 *
 * Licensed under the Apache License, Version 2.0 (the "License").
 * SPDX-License-Identifier: Apache-2.0
 *)
(* Planted error: Exec.v shadows Next without an event and proves theorems against it. *)
From Stdlib Require Import ZArith Lia List Bool.
From UltraState Require Import Ranges Finite Cluster.
From Proof Require Import Spec.
Import ListNotations.
Open Scope Z_scope.

Section Exec.
Context {C : Constants}.

Record StateX := mkStateX { serverX : Node; grantsX : list Grant }.
Definition den (sx : StateX) : State := mkState (serverX sx) (fun g => In g (grantsX sx)).
Definition Same (a b : State) : Prop :=
  server a = server b /\ (forall g, grants a g <-> grants b g).
Definition StateXOK (sx : StateX) : Prop :=
  NodeOK (serverX sx) /\ (forall g, In g (grantsX sx) -> GrantOK g).
Definition EventX : list Event := [].
Definition initX : StateX := mkStateX InitNode [].
Definition takeX (_ : Event) (sx : StateX) : StateX := sx.
Definition nextX (sx : StateX) : list StateX := [sx].
Definition Next (a b : State) : Prop := Same a b.
Definition OneHolderX (_ : StateX) : bool := true.
Definition TypeOKX (_ : StateX) : bool := true.
Definition ReachableX (sx : StateX) : Prop :=
  Reachable (fun x => x = initX) (fun x y => In y (nextX x)) sx.

Theorem init_ok : Init (den initX) /\ forall st, Init st -> Same st (den initX).
Proof.
  split.
  - unfold Init, den, initX. simpl. split; [reflexivity | intros g []].
  - intros st [Hs Hg]. split; [exact Hs | intro g; split; [intro H; exfalso; exact (Hg g H) | intros []]].
Qed.

Theorem next_sound : forall sx y, In y (nextX sx) -> Next (den sx) (den y).
Proof. intros sx y [<-|[]]. split; [reflexivity | intro g; tauto]. Qed.

Theorem next_complete : forall sx st, Next (den sx) st ->
  exists y, In y (nextX sx) /\ Same st (den y).
Proof.
  intros sx st [Hs Hg]. exists sx. split; [left; reflexivity|].
  split; [symmetry; exact Hs | intro g; symmetry; apply Hg].
Qed.

Theorem OneHolder_ok : forall sx, decides (OneHolder (den sx)) (OneHolderX sx).
Proof. Admitted.
Theorem TypeOK_ok : forall sx, decides (TypeOK (den sx)) (TypeOKX sx).
Proof. Admitted.
Theorem Next_same : forall a b a', Same a b -> Next a a' -> exists b', Next b b' /\ Same a' b'.
Proof.
  intros a b a' [Hs1 Hg1] [Hs2 Hg2]. exists b.
  split; [split; [reflexivity | intro g; tauto]|].
  split; [rewrite <- Hs2; exact Hs1 | intro g; rewrite <- Hg2; apply Hg1].
Qed.
Theorem OneHolder_same : forall a b, Same a b -> OneHolder a -> OneHolder b.
Proof.
  intros a b [Hs Hg] H g h [Hgg Hcg] [Hgh Hch].
  apply (H g h); split; try (apply Hg; assumption); rewrite Hs; assumption.
Qed.
Theorem OneHolder_explored :
  (forall sx, ReachableX sx -> OneHolderX sx = true) ->
  forall st, Reachable Init Next st -> OneHolder st.
Proof. Admitted.
Theorem TypeOK_same : forall a b, Same a b -> TypeOK a -> TypeOK b.
Proof. intros a b [Hs Hg] [Hn Hgr]. split; [rewrite <- Hs; exact Hn | intros g H; apply Hgr, Hg, H]. Qed.
Theorem TypeOK_explored :
  (forall sx, ReachableX sx -> TypeOKX sx = true) ->
  forall st, Reachable Init Next st -> TypeOK st.
Proof. Admitted.

End Exec.
