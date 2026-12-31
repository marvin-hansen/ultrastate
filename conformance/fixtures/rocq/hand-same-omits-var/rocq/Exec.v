(* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
 *
 * Licensed under the Apache License, Version 2.0 (the "License").
 * SPDX-License-Identifier: Apache-2.0
 *)
(* Planted error: Same omits the server field. *)
From Stdlib Require Import ZArith Lia List Bool.
From UltraState Require Import Ranges Finite Cluster.
From Proof Require Import Spec.
Import ListNotations.
Open Scope Z_scope.

Section Exec.
Context {C : Constants}.

Record StateX := mkStateX { serverX : Node; grantsX : list Grant }.
Definition den (sx : StateX) : State := mkState (serverX sx) (fun g => In g (grantsX sx)).
Definition Same (a b : State) : Prop := forall g, grants a g <-> grants b g.
Definition StateXOK (sx : StateX) : Prop :=
  NodeOK (serverX sx) /\ (forall g, In g (grantsX sx) -> GrantOK g).
Definition EventX : list Event :=
  flat_map (fun t => [Tick t]) (zr 0 MaxTime) ++
  flat_map (fun c => [Acquire c]) (zr 0 (Clients - 1)) ++
  flat_map (fun c => [Release c]) (zr 0 (Clients - 1)).
Definition initX : StateX := mkStateX InitNode [].
Definition takeX (e : Event) (sx : StateX) : StateX :=
  let r := Step (serverX sx) e in
  mkStateX (node r)
    (match e with
     | Release c => filter (fun g => negb (client g =? c)) (grantsX sx)
     | _ => grantsX sx ++ out r
     end).
Definition nextX (sx : StateX) : list StateX := map (fun e => takeX e sx) EventX.
Definition MayActX (sx : StateX) (g : Grant) : bool := now (serverX sx) - Drift <? until g.
Definition OneHolderX (sx : StateX) : bool :=
  forallb (fun g =>
    forallb (fun h =>
      negb (MayActX sx g && MayActX sx h) || (client g =? client h))
      (grantsX sx))
    (grantsX sx).
Definition ClientX (c : Z) : bool := (0 <=? c) && (c <? Clients).
Definition NodeOKX (s : Node) : bool :=
  (0 <=? now s) && (now s <=? MaxTime) &&
  (ClientX (holder s) || (holder s =? Nil)) &&
  (0 <=? deadline s) && (deadline s <=? MaxTime + Duration).
Definition GrantOKX (g : Grant) : bool :=
  ClientX (client g) && (0 <=? until g) && (until g <=? MaxTime + Duration).
Definition TypeOKX (sx : StateX) : bool :=
  NodeOKX (serverX sx) && forallb GrantOKX (grantsX sx).
Definition ReachableX (sx : StateX) : Prop :=
  Reachable (fun x => x = initX) (fun x y => In y (nextX x)) sx.

Local Lemma EventX_ok : forall e, EventOK e <-> In e EventX.
Proof.
  intros e. unfold EventX. repeat rewrite in_app_iff.
  destruct e as [t|c|c]; simpl; unfold Client.
  - split.
    + intro H. left. apply in_flat_map. exists t. split; [apply zr_in; lia | left; reflexivity].
    + intros [H|[H|H]]; apply in_flat_map in H; destruct H as [x [Hx He]]; simpl in He;
        destruct He as [He|[]]; try discriminate.
      injection He as <-. apply zr_in in Hx. lia.
  - split.
    + intro H. right; left. apply in_flat_map. exists c. split; [apply zr_in; lia | left; reflexivity].
    + intros [H|[H|H]]; apply in_flat_map in H; destruct H as [x [Hx He]]; simpl in He;
        destruct He as [He|[]]; try discriminate.
      injection He as <-. apply zr_in in Hx. lia.
  - split.
    + intro H. right; right. apply in_flat_map. exists c. split; [apply zr_in; lia | left; reflexivity].
    + intros [H|[H|H]]; apply in_flat_map in H; destruct H as [x [Hx He]]; simpl in He;
        destruct He as [He|[]]; try discriminate.
      injection He as <-. apply zr_in in Hx. lia.
Qed.

Local Lemma takeX_ok : forall e sx, Take e (den sx) (den (takeX e sx)).
Proof.
  intros e sx. unfold Take, takeX, den. simpl. split; [reflexivity|].
  intros g. destruct e as [t|c|c]; try apply in_app_iff.
  rewrite filter_In. split; intros [Hg Hc]; split; try exact Hg.
  - apply negb_true_iff, Z.eqb_neq in Hc. exact Hc.
  - apply negb_true_iff, Z.eqb_neq. exact Hc.
Qed.

Theorem init_ok : Init (den initX) /\ forall st, Init st -> Same st (den initX).
Proof.
  split.
  - unfold Init, den, initX. simpl. split; [reflexivity | intros g []].
  - intros st [_ Hg] g. simpl. split; [intro H; exfalso; exact (Hg g H) | intros []].
Qed.

Theorem next_sound : forall sx y, In y (nextX sx) -> Next (den sx) (den y).
Proof.
  intros sx y Hy. unfold nextX in Hy. apply in_map_iff in Hy.
  destruct Hy as [e [<- He]]. exists e. split; [apply EventX_ok, He | apply takeX_ok].
Qed.

Theorem next_complete : forall sx st, Next (den sx) st ->
  exists y, In y (nextX sx) /\ Same st (den y).
Proof.
  intros sx st [e [He [_ Hg1]]]. exists (takeX e sx). split.
  - unfold nextX. apply (in_map (fun e0 => takeX e0 sx)), EventX_ok, He.
  - destruct (takeX_ok e sx) as [_ Hg2]. intro g. rewrite Hg1, Hg2. tauto.
Qed.

Theorem OneHolder_ok : forall sx, decides (OneHolder (den sx)) (OneHolderX sx).
Proof. Admitted.
Theorem TypeOK_ok : forall sx, decides (TypeOK (den sx)) (TypeOKX sx).
Proof. Admitted.
Theorem Next_same : forall a b a', Same a b -> Next a a' -> exists b', Next b b' /\ Same a' b'.
Proof. Admitted.
Theorem OneHolder_same : forall a b, Same a b -> OneHolder a -> OneHolder b.
Proof. Admitted.
Theorem OneHolder_explored :
  (forall sx, ReachableX sx -> OneHolderX sx = true) ->
  forall st, Reachable Init Next st -> OneHolder st.
Proof. Admitted.
Theorem TypeOK_same : forall a b, Same a b -> TypeOK a -> TypeOK b.
Proof. Admitted.
Theorem TypeOK_explored :
  (forall sx, ReachableX sx -> TypeOKX sx = true) ->
  forall st, Reachable Init Next st -> TypeOK st.
Proof. Admitted.

End Exec.
