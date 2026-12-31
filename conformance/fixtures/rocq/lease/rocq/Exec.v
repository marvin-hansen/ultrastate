(* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
 *
 * Licensed under the Apache License, Version 2.0 (the "License").
 * SPDX-License-Identifier: Apache-2.0
 *)
(* Executable form of Lease (rules 1-11 of rocq/README.md). *)
From Stdlib Require Import ZArith Lia List Bool.
From UltraState Require Import Ranges Finite Cluster.
From Proof Require Import Spec.
Import ListNotations.
Open Scope Z_scope.

Section Exec.
Context {C : Constants}.

Record StateX := mkStateX { serverX : Node; grantsX : list Grant }.

Definition den (sx : StateX) : State :=
  mkState (serverX sx) (fun g => In g (grantsX sx)).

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

Definition nextX (sx : StateX) : list StateX :=
  map (fun e => takeX e sx) EventX.

Definition MayActX (sx : StateX) (g : Grant) : bool :=
  now (serverX sx) - Drift <? until g.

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
  intros g. destruct e as [t|c|c].
  - apply in_app_iff.
  - apply in_app_iff.
  - rewrite filter_In. split; intros [Hg Hc]; split; try exact Hg.
    + apply negb_true_iff, Z.eqb_neq in Hc. exact Hc.
    + apply negb_true_iff, Z.eqb_neq. exact Hc.
Qed.

Local Lemma Same_sym : forall a b, Same a b -> Same b a.
Proof.
  intros a b [Hs Hg]. unfold Same. split; [symmetry; exact Hs | intro g; symmetry; apply Hg].
Qed.

Local Lemma Same_trans : forall a b c, Same a b -> Same b c -> Same a c.
Proof.
  intros a b c [Hs1 Hg1] [Hs2 Hg2]. unfold Same.
  split; [etransitivity; eassumption | intro g; etransitivity; [apply Hg1 | apply Hg2]].
Qed.

Theorem init_ok : Init (den initX) /\ forall st, Init st -> Same st (den initX).
Proof.
  split.
  - unfold Init, den, initX. simpl. split; [reflexivity | intros g []].
  - intros st [Hs Hg]. unfold Same, den, initX. simpl.
    split; [exact Hs | intro g; split; [intro H; exfalso; exact (Hg g H) | intros []]].
Qed.

Theorem next_sound : forall sx y, In y (nextX sx) -> Next (den sx) (den y).
Proof.
  intros sx y Hy. unfold nextX in Hy. apply in_map_iff in Hy.
  destruct Hy as [e [<- He]]. exists e. split; [apply EventX_ok, He | apply takeX_ok].
Qed.

Theorem next_complete : forall sx st, Next (den sx) st ->
  exists y, In y (nextX sx) /\ Same st (den y).
Proof.
  intros sx st [e [He HT]]. exists (takeX e sx). split.
  - unfold nextX. apply (in_map (fun e0 => takeX e0 sx)), EventX_ok, He.
  - pose proof (takeX_ok e sx) as HX.
    unfold Take in HT, HX. destruct HT as [Hs1 Hg1], HX as [Hs2 Hg2].
    unfold Same. split; [rewrite Hs1, Hs2; reflexivity|].
    intro g. rewrite Hg1, Hg2. tauto.
Qed.

Local Lemma MayAct_ok : forall sx g,
  (exists clock, now (server (den sx)) - Drift <= clock < until g) <-> MayActX sx g = true.
Proof.
  intros sx g. unfold MayActX, den. simpl. rewrite Z.ltb_lt. split.
  - intros [clock Hc]. lia.
  - intro H. exists (now (serverX sx) - Drift). lia.
Qed.

Theorem OneHolder_ok : forall sx, decides (OneHolder (den sx)) (OneHolderX sx).
Proof.
  intros sx. unfold decides, OneHolder, OneHolderX, MayAct.
  rewrite forallb_forall. setoid_rewrite forallb_forall.
  setoid_rewrite orb_true_iff. setoid_rewrite negb_true_iff.
  setoid_rewrite andb_false_iff. setoid_rewrite Z.eqb_eq.
  split.
  - intros H g Hg h Hh.
    destruct (MayActX sx g) eqn:Eg; [|left; left; reflexivity].
    destruct (MayActX sx h) eqn:Eh; [|left; right; reflexivity].
    right. apply (H g h); split; try assumption; apply MayAct_ok; assumption.
  - intros H g h [Hg Hcg] [Hh Hch].
    specialize (H g Hg h Hh).
    apply MayAct_ok in Hcg. apply MayAct_ok in Hch.
    destruct H as [[H|H]|H]; congruence.
Qed.

Local Lemma ClientX_ok : forall c, Client c <-> ClientX c = true.
Proof.
  intros c. unfold Client, ClientX. rewrite andb_true_iff, Z.leb_le, Z.ltb_lt. tauto.
Qed.

Local Lemma NodeOKX_ok : forall s, NodeOK s <-> NodeOKX s = true.
Proof.
  intros s. unfold NodeOK, NodeOKX.
  repeat rewrite andb_true_iff. rewrite orb_true_iff, <- ClientX_ok.
  repeat rewrite Z.leb_le. rewrite Z.eqb_eq. tauto.
Qed.

Local Lemma GrantOKX_ok : forall g, GrantOK g <-> GrantOKX g = true.
Proof.
  intros g. unfold GrantOK, GrantOKX.
  repeat rewrite andb_true_iff. rewrite <- ClientX_ok. repeat rewrite Z.leb_le. tauto.
Qed.

Theorem TypeOK_ok : forall sx, decides (TypeOK (den sx)) (TypeOKX sx).
Proof.
  intros sx. unfold decides, TypeOK, TypeOKX, den. simpl.
  rewrite andb_true_iff, <- NodeOKX_ok, forallb_forall.
  setoid_rewrite <- GrantOKX_ok. tauto.
Qed.

Theorem Next_same : forall a b a', Same a b -> Next a a' -> exists b', Next b b' /\ Same a' b'.
Proof.
  intros a b a' [Hs Hg] [e [He [Hsa Hga]]].
  set (r := Step (server b) e).
  set (g' := fun g =>
    match e with
    | Release c => grants b g /\ client g <> c
    | _ => grants b g \/ In g (out r)
    end).
  exists (mkState (node r) g').
  assert (Hr : Step (server a) e = r) by (unfold r; rewrite Hs; reflexivity).
  split.
  - exists e. split; [exact He|]. unfold Take. simpl. split; [reflexivity|].
    intro g. unfold g', r. destruct e; tauto.
  - unfold Same. simpl. split; [rewrite Hsa, Hr; reflexivity|].
    intro g. rewrite Hga, Hr. unfold g'. destruct e; rewrite Hg; tauto.
Qed.

Local Lemma reachable_exec : forall st, Reachable Init Next st ->
  exists sx, ReachableX sx /\ Same st (den sx).
Proof.
  intros st H. induction H as [st HI | st st' _ [sx [HR HS]] HN].
  - exists initX. split; [apply RInit; reflexivity | exact (proj2 init_ok st HI)].
  - destruct (Next_same st (den sx) st' HS HN) as [b' [HN' HS']].
    destruct (next_complete sx b' HN') as [y [Hy HSy]].
    exists y. split; [exact (RNext _ _ sx y HR Hy) | exact (Same_trans st' b' (den y) HS' HSy)].
Qed.

Theorem OneHolder_same : forall a b, Same a b -> OneHolder a -> OneHolder b.
Proof.
  intros a b [Hs Hg] H g h [Hgg Hcg] [Hgh Hch].
  apply (H g h); split; try (apply Hg; assumption); rewrite Hs; assumption.
Qed.

Theorem OneHolder_explored :
  (forall sx, ReachableX sx -> OneHolderX sx = true) ->
  forall st, Reachable Init Next st -> OneHolder st.
Proof.
  intros Hall st HR. destruct (reachable_exec st HR) as [sx [HX HS]].
  eapply OneHolder_same; [exact (Same_sym st (den sx) HS)|].
  apply OneHolder_ok, Hall, HX.
Qed.

Theorem TypeOK_same : forall a b, Same a b -> TypeOK a -> TypeOK b.
Proof.
  intros a b [Hs Hg] [Hn Hgr]. split; [rewrite <- Hs; exact Hn|].
  intros g H. apply Hgr, Hg, H.
Qed.

Theorem TypeOK_explored :
  (forall sx, ReachableX sx -> TypeOKX sx = true) ->
  forall st, Reachable Init Next st -> TypeOK st.
Proof.
  intros Hall st HR. destruct (reachable_exec st HR) as [sx [HX HS]].
  eapply TypeOK_same; [exact (Same_sym st (den sx) HS)|].
  apply TypeOK_ok, Hall, HX.
Qed.

End Exec.
