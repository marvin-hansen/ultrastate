(* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
 *
 * Licensed under the Apache License, Version 2.0 (the "License").
 * SPDX-License-Identifier: Apache-2.0
 *)
(* Planted error: next_complete speaks only of listed events instead of Spec.Next. *)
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
Definition OneHolderX (_ : StateX) : bool := true.
Definition TypeOKX (_ : StateX) : bool := true.
Definition ReachableX (sx : StateX) : Prop :=
  Reachable (fun x => x = initX) (fun x y => In y (nextX x)) sx.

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
  - intros st [Hs Hg]. split; [exact Hs | intro g; split; [intro H; exfalso; exact (Hg g H) | intros []]].
Qed.

Theorem next_sound : forall sx y, In y (nextX sx) -> Next (den sx) (den y).
Proof. Admitted.

Theorem next_complete : forall sx st, (exists e, In e EventX /\ Take e (den sx) st) ->
  exists y, In y (nextX sx) /\ Same st (den y).
Proof.
  intros sx st [e [He [Hs1 Hg1]]]. exists (takeX e sx). split.
  - unfold nextX. apply (in_map (fun e0 => takeX e0 sx)), He.
  - destruct (takeX_ok e sx) as [Hs2 Hg2].
    split; [rewrite Hs1, Hs2; reflexivity | intro g; rewrite Hg1, Hg2; tauto].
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
