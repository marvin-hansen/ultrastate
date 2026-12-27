(* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
 *
 * Licensed under the Apache License, Version 2.0 (the "License").
 * SPDX-License-Identifier: Apache-2.0
 *)
From Stdlib Require Import ZArith Lia List Bool Setoid.
From UltraState Require Import Ranges Majority Update Finite Cluster Tactic.
From Proof Require Import Spec Terms Inv TypeOK_nodes TypeOK_net TypeOK_begun TypeOK_held Inv_2
  EndsWithItsTerm_1 EndsWithItsTerm_2 StandsWhenReady_all Inv_5 I_TypeOK_nodes I_TypeOK_net
  I_TypeOK_begun I_TypeOK_held I_Inv_2 I_EndsWithItsTerm_1 I_EndsWithItsTerm_2 I_StandsWhenReady_all
  I_Inv_5 L_TypeOK_nodes_Raft L_TypeOK_nodes_Transfer L_TypeOK_nodes_Holds L_TypeOK_nodes_Abort
  L_TypeOK_nodes_Restart L_TypeOK_nodes_TimeoutNow L_TypeOK_net_Raft L_TypeOK_net_Transfer
  L_TypeOK_net_Holds L_TypeOK_net_Abort L_TypeOK_net_Restart L_TypeOK_net_TimeoutNow
  L_TypeOK_begun_Raft L_TypeOK_begun_Transfer L_TypeOK_begun_Holds L_TypeOK_begun_Abort
  L_TypeOK_begun_Restart L_TypeOK_begun_TimeoutNow L_TypeOK_held_Raft L_TypeOK_held_Transfer
  L_TypeOK_held_Holds L_TypeOK_held_Abort L_TypeOK_held_Restart L_TypeOK_held_TimeoutNow
  L_Inv_2_Raft L_Inv_2_Transfer L_Inv_2_Holds L_Inv_2_Abort L_Inv_2_Restart L_Inv_2_TimeoutNow
  L_EndsWithItsTerm_1_Raft L_EndsWithItsTerm_1_Transfer L_EndsWithItsTerm_1_Holds
  L_EndsWithItsTerm_1_Abort L_EndsWithItsTerm_1_Restart L_EndsWithItsTerm_1_TimeoutNow
  L_EndsWithItsTerm_2_Raft L_EndsWithItsTerm_2_Transfer L_EndsWithItsTerm_2_Holds
  L_EndsWithItsTerm_2_Abort L_EndsWithItsTerm_2_Restart L_EndsWithItsTerm_2_TimeoutNow
  L_StandsWhenReady_all_Raft L_StandsWhenReady_all_Transfer L_StandsWhenReady_all_Holds
  L_StandsWhenReady_all_Abort L_StandsWhenReady_all_Restart L_StandsWhenReady_all_TimeoutNow
  L_Inv_5_Raft L_Inv_5_Transfer L_Inv_5_Holds L_Inv_5_Abort L_Inv_5_Restart L_Inv_5_TimeoutNow
  P_EndsWithItsTerm P_StandsWhenReady.
Import ListNotations.
Open Scope Z_scope.

Section Safety.
Context {C : Constants}.
Hypothesis HA : Assumptions.
Lemma init_inv : forall st, Init st -> Invariant st.
Proof.
  intros st H. unfold Invariant. conjuncts.
  - apply (I_TypeOK_nodes C HA st H).
  - apply (I_TypeOK_net C HA st H).
  - apply (I_TypeOK_begun C HA st H).
  - apply (I_TypeOK_held C HA st H).
  - apply (I_Inv_2 C HA st H).
  - apply (I_EndsWithItsTerm_1 C HA st H).
  - apply (I_EndsWithItsTerm_2 C HA st H).
  - apply (I_StandsWhenReady_all C HA st H).
  - apply (I_Inv_5 C HA st H).
Qed.
Lemma step_Raft : forall st st' p a1 a2,
  Invariant st -> Server p -> 0 <= a1 <= MaxTerm -> Moves p (Raft a1 a2) st st' -> Invariant st'.
Proof.
  intros st st' p a1 a2 H Hp He HM. pose proof H as HI. unfold Invariant in H.
  apart H. unfold Invariant. conjuncts.
  - eapply (L_TypeOK_nodes_Raft C HA st st' p a1 a2); eassumption.
  - eapply (L_TypeOK_net_Raft C HA st st' p a1 a2); eassumption.
  - eapply (L_TypeOK_begun_Raft C HA st st' p a1 a2); eassumption.
  - eapply (L_TypeOK_held_Raft C HA st st' p a1 a2); eassumption.
  - eapply (L_Inv_2_Raft C HA st st' p a1 a2); eassumption.
  - eapply (L_EndsWithItsTerm_1_Raft C HA st st' p a1 a2); eassumption.
  - eapply (L_EndsWithItsTerm_2_Raft C HA st st' p a1 a2); eassumption.
  - eapply (L_StandsWhenReady_all_Raft C HA st st' p a1 a2); eassumption.
  - eapply (L_Inv_5_Raft C HA st st' p a1 a2); eassumption.
Qed.
Lemma step_Transfer : forall st st' p a1,
  Invariant st -> Server p -> Server a1 -> Moves p (Transfer a1) st st' -> Invariant st'.
Proof.
  intros st st' p a1 H Hp He HM. pose proof H as HI. unfold Invariant in H.
  apart H. unfold Invariant. conjuncts.
  - eapply (L_TypeOK_nodes_Transfer C HA st st' p a1); eassumption.
  - eapply (L_TypeOK_net_Transfer C HA st st' p a1); eassumption.
  - eapply (L_TypeOK_begun_Transfer C HA st st' p a1); eassumption.
  - eapply (L_TypeOK_held_Transfer C HA st st' p a1); eassumption.
  - eapply (L_Inv_2_Transfer C HA st st' p a1); eassumption.
  - eapply (L_EndsWithItsTerm_1_Transfer C HA st st' p a1); eassumption.
  - eapply (L_EndsWithItsTerm_2_Transfer C HA st st' p a1); eassumption.
  - eapply (L_StandsWhenReady_all_Transfer C HA st st' p a1); eassumption.
  - eapply (L_Inv_5_Transfer C HA st st' p a1); eassumption.
Qed.
Lemma step_Holds : forall st st' p a1,
  Invariant st -> Server p -> Server a1 -> Moves p (Holds a1) st st' -> Invariant st'.
Proof.
  intros st st' p a1 H Hp He HM. pose proof H as HI. unfold Invariant in H.
  apart H. unfold Invariant. conjuncts.
  - eapply (L_TypeOK_nodes_Holds C HA st st' p a1); eassumption.
  - eapply (L_TypeOK_net_Holds C HA st st' p a1); eassumption.
  - eapply (L_TypeOK_begun_Holds C HA st st' p a1); eassumption.
  - eapply (L_TypeOK_held_Holds C HA st st' p a1); eassumption.
  - eapply (L_Inv_2_Holds C HA st st' p a1); eassumption.
  - eapply (L_EndsWithItsTerm_1_Holds C HA st st' p a1); eassumption.
  - eapply (L_EndsWithItsTerm_2_Holds C HA st st' p a1); eassumption.
  - eapply (L_StandsWhenReady_all_Holds C HA st st' p a1); eassumption.
  - eapply (L_Inv_5_Holds C HA st st' p a1); eassumption.
Qed.
Lemma step_Abort : forall st st' p,
  Invariant st -> Server p -> True -> Moves p (Abort) st st' -> Invariant st'.
Proof.
  intros st st' p H Hp He HM. pose proof H as HI. unfold Invariant in H.
  apart H. unfold Invariant. conjuncts.
  - eapply (L_TypeOK_nodes_Abort C HA st st' p); eassumption.
  - eapply (L_TypeOK_net_Abort C HA st st' p); eassumption.
  - eapply (L_TypeOK_begun_Abort C HA st st' p); eassumption.
  - eapply (L_TypeOK_held_Abort C HA st st' p); eassumption.
  - eapply (L_Inv_2_Abort C HA st st' p); eassumption.
  - eapply (L_EndsWithItsTerm_1_Abort C HA st st' p); eassumption.
  - eapply (L_EndsWithItsTerm_2_Abort C HA st st' p); eassumption.
  - eapply (L_StandsWhenReady_all_Abort C HA st st' p); eassumption.
  - eapply (L_Inv_5_Abort C HA st st' p); eassumption.
Qed.
Lemma step_Restart : forall st st' p,
  Invariant st -> Server p -> True -> Moves p (Restart) st st' -> Invariant st'.
Proof.
  intros st st' p H Hp He HM. pose proof H as HI. unfold Invariant in H.
  apart H. unfold Invariant. conjuncts.
  - eapply (L_TypeOK_nodes_Restart C HA st st' p); eassumption.
  - eapply (L_TypeOK_net_Restart C HA st st' p); eassumption.
  - eapply (L_TypeOK_begun_Restart C HA st st' p); eassumption.
  - eapply (L_TypeOK_held_Restart C HA st st' p); eassumption.
  - eapply (L_Inv_2_Restart C HA st st' p); eassumption.
  - eapply (L_EndsWithItsTerm_1_Restart C HA st st' p); eassumption.
  - eapply (L_EndsWithItsTerm_2_Restart C HA st st' p); eassumption.
  - eapply (L_StandsWhenReady_all_Restart C HA st st' p); eassumption.
  - eapply (L_Inv_5_Restart C HA st st' p); eassumption.
Qed.
Lemma step_TimeoutNow : forall st st' p a2,
  Invariant st -> Server p -> net st (TimeoutNow p a2) -> Moves p (EvTimeoutNow p a2) st st' -> Invariant st'.
Proof.
  intros st st' p a2 H Hp He HM. pose proof H as HI. unfold Invariant in H.
  apart H. unfold Invariant. conjuncts.
  - eapply (L_TypeOK_nodes_TimeoutNow C HA st st' p a2); eassumption.
  - eapply (L_TypeOK_net_TimeoutNow C HA st st' p a2); eassumption.
  - eapply (L_TypeOK_begun_TimeoutNow C HA st st' p a2); eassumption.
  - eapply (L_TypeOK_held_TimeoutNow C HA st st' p a2); eassumption.
  - eapply (L_Inv_2_TimeoutNow C HA st st' p a2); eassumption.
  - eapply (L_EndsWithItsTerm_1_TimeoutNow C HA st st' p a2); eassumption.
  - eapply (L_EndsWithItsTerm_2_TimeoutNow C HA st st' p a2); eassumption.
  - eapply (L_StandsWhenReady_all_TimeoutNow C HA st st' p a2); eassumption.
  - eapply (L_Inv_5_TimeoutNow C HA st st' p a2); eassumption.
Qed.
Lemma next_inv : forall st st', Invariant st -> Next st st' -> Invariant st'.
Proof.
  intros st st' HI [p [Hp [[e [He HT]] | [m [Hm [Ht HT]]]]]]; apply take_moves in HT.
  - destruct e; simpl in He; try contradiction.
    + eapply (step_Raft st st' p); eassumption.
    + eapply (step_Transfer st st' p); eassumption.
    + eapply (step_Holds st st' p); eassumption.
    + eapply (step_Abort st st' p); eassumption.
    + eapply (step_Restart st st' p); eassumption.
  - destruct m; simpl in Ht; subst; simpl in HT.
    + eapply (step_TimeoutNow st st' p); eassumption.
Qed.
End Safety.

Theorem EndsWithItsTerm_safe : forall C : Constants, Assumptions ->
  forall st, Reachable Init Next st -> EndsWithItsTerm st.
Proof.
  intros C HA st HR.
  apply (reach_inv Init Next Invariant (init_inv HA) (next_inv HA)) in HR.
  exact (P_EndsWithItsTerm C HA st HR).
Qed.

Theorem StandsWhenReady_safe : forall C : Constants, Assumptions ->
  forall st, Reachable Init Next st -> StandsWhenReady st.
Proof.
  intros C HA st HR.
  apply (reach_inv Init Next Invariant (init_inv HA) (next_inv HA)) in HR.
  exact (P_StandsWhenReady C HA st HR).
Qed.
