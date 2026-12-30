(* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
 *
 * Licensed under the Apache License, Version 2.0 (the "License").
 * SPDX-License-Identifier: Apache-2.0
 *)
From Stdlib Require Import ZArith Lia List Bool Setoid.
From UltraState Require Import Ranges Majority Update Finite Cluster Tactic.
From Proof Require Import Spec Terms Inv TypeOK_nodes TypeOK_net TypeOK_votes LedgerInv_1
  LedgerInv_2 LedgerInv_3 LedgerInv_4 SlipInv_1 SlipInv_2 SlipInv_3 SlipInv_4 SlipInv_5 SlipInv_6
  PromiseInv_all BeginInv_1 BeginInv_2 BeginInv_3 BeginInv_4 BeginInv_5 VotedInv_1 VotedInv_2
  OutcomeChosen_all OutcomeInv_2 I_TypeOK_nodes I_TypeOK_net I_TypeOK_votes I_LedgerInv_1
  I_LedgerInv_2 I_LedgerInv_3 I_LedgerInv_4 I_SlipInv_1 I_SlipInv_2 I_SlipInv_3 I_SlipInv_4
  I_SlipInv_5 I_SlipInv_6 I_PromiseInv_all I_BeginInv_1 I_BeginInv_2 I_BeginInv_3 I_BeginInv_4
  I_BeginInv_5 I_VotedInv_1 I_VotedInv_2 I_OutcomeChosen_all I_OutcomeInv_2
  L_TypeOK_nodes_TryNewBallot L_TypeOK_nodes_SendNextBallot L_TypeOK_nodes_SendBeginBallot
  L_TypeOK_nodes_SendSuccess L_TypeOK_nodes_StartPolling L_TypeOK_nodes_SendLastVote
  L_TypeOK_nodes_SendVoted L_TypeOK_nodes_Succeed L_TypeOK_nodes_Forget L_TypeOK_nodes_NextBallot
  L_TypeOK_nodes_LastVote L_TypeOK_nodes_BeginBallot L_TypeOK_nodes_Voted L_TypeOK_nodes_Success
  L_TypeOK_net_TryNewBallot L_TypeOK_net_SendNextBallot L_TypeOK_net_SendBeginBallot
  L_TypeOK_net_SendSuccess L_TypeOK_net_StartPolling L_TypeOK_net_SendLastVote
  L_TypeOK_net_SendVoted L_TypeOK_net_Succeed L_TypeOK_net_Forget L_TypeOK_net_NextBallot
  L_TypeOK_net_LastVote L_TypeOK_net_BeginBallot L_TypeOK_net_Voted L_TypeOK_net_Success
  L_TypeOK_votes_TryNewBallot L_TypeOK_votes_SendNextBallot L_TypeOK_votes_SendBeginBallot
  L_TypeOK_votes_SendSuccess L_TypeOK_votes_StartPolling L_TypeOK_votes_SendLastVote
  L_TypeOK_votes_SendVoted L_TypeOK_votes_Succeed L_TypeOK_votes_Forget L_TypeOK_votes_NextBallot
  L_TypeOK_votes_LastVote L_TypeOK_votes_BeginBallot L_TypeOK_votes_Voted L_TypeOK_votes_Success
  L_LedgerInv_1_TryNewBallot L_LedgerInv_1_SendNextBallot L_LedgerInv_1_SendBeginBallot
  L_LedgerInv_1_SendSuccess L_LedgerInv_1_StartPolling L_LedgerInv_1_SendLastVote
  L_LedgerInv_1_SendVoted L_LedgerInv_1_Succeed L_LedgerInv_1_Forget L_LedgerInv_1_NextBallot
  L_LedgerInv_1_LastVote L_LedgerInv_1_BeginBallot L_LedgerInv_1_Voted L_LedgerInv_1_Success
  L_LedgerInv_2_TryNewBallot L_LedgerInv_2_SendNextBallot L_LedgerInv_2_SendBeginBallot
  L_LedgerInv_2_SendSuccess L_LedgerInv_2_StartPolling L_LedgerInv_2_SendLastVote
  L_LedgerInv_2_SendVoted L_LedgerInv_2_Succeed L_LedgerInv_2_Forget L_LedgerInv_2_NextBallot
  L_LedgerInv_2_LastVote L_LedgerInv_2_BeginBallot L_LedgerInv_2_Voted L_LedgerInv_2_Success
  L_LedgerInv_3_TryNewBallot L_LedgerInv_3_SendNextBallot L_LedgerInv_3_SendBeginBallot
  L_LedgerInv_3_SendSuccess L_LedgerInv_3_StartPolling L_LedgerInv_3_SendLastVote
  L_LedgerInv_3_SendVoted L_LedgerInv_3_Succeed L_LedgerInv_3_Forget L_LedgerInv_3_NextBallot
  L_LedgerInv_3_LastVote L_LedgerInv_3_BeginBallot L_LedgerInv_3_Voted L_LedgerInv_3_Success
  L_LedgerInv_4_TryNewBallot L_LedgerInv_4_SendNextBallot L_LedgerInv_4_SendBeginBallot
  L_LedgerInv_4_SendSuccess L_LedgerInv_4_StartPolling L_LedgerInv_4_SendLastVote
  L_LedgerInv_4_SendVoted L_LedgerInv_4_Succeed L_LedgerInv_4_Forget L_LedgerInv_4_NextBallot
  L_LedgerInv_4_LastVote L_LedgerInv_4_BeginBallot L_LedgerInv_4_Voted L_LedgerInv_4_Success
  L_SlipInv_1_TryNewBallot L_SlipInv_1_SendNextBallot L_SlipInv_1_SendBeginBallot
  L_SlipInv_1_SendSuccess L_SlipInv_1_StartPolling L_SlipInv_1_SendLastVote L_SlipInv_1_SendVoted
  L_SlipInv_1_Succeed L_SlipInv_1_Forget L_SlipInv_1_NextBallot L_SlipInv_1_LastVote
  L_SlipInv_1_BeginBallot L_SlipInv_1_Voted L_SlipInv_1_Success L_SlipInv_2_TryNewBallot
  L_SlipInv_2_SendNextBallot L_SlipInv_2_SendBeginBallot L_SlipInv_2_SendSuccess
  L_SlipInv_2_StartPolling L_SlipInv_2_SendLastVote L_SlipInv_2_SendVoted L_SlipInv_2_Succeed
  L_SlipInv_2_Forget L_SlipInv_2_NextBallot L_SlipInv_2_LastVote L_SlipInv_2_BeginBallot
  L_SlipInv_2_Voted L_SlipInv_2_Success L_SlipInv_3_TryNewBallot L_SlipInv_3_SendNextBallot
  L_SlipInv_3_SendBeginBallot L_SlipInv_3_SendSuccess L_SlipInv_3_StartPolling
  L_SlipInv_3_SendLastVote L_SlipInv_3_SendVoted L_SlipInv_3_Succeed L_SlipInv_3_Forget
  L_SlipInv_3_NextBallot L_SlipInv_3_LastVote L_SlipInv_3_BeginBallot L_SlipInv_3_Voted
  L_SlipInv_3_Success L_SlipInv_4_TryNewBallot L_SlipInv_4_SendNextBallot
  L_SlipInv_4_SendBeginBallot L_SlipInv_4_SendSuccess L_SlipInv_4_StartPolling
  L_SlipInv_4_SendLastVote L_SlipInv_4_SendVoted L_SlipInv_4_Succeed L_SlipInv_4_Forget
  L_SlipInv_4_NextBallot L_SlipInv_4_LastVote L_SlipInv_4_BeginBallot L_SlipInv_4_Voted
  L_SlipInv_4_Success L_SlipInv_5_TryNewBallot L_SlipInv_5_SendNextBallot
  L_SlipInv_5_SendBeginBallot L_SlipInv_5_SendSuccess L_SlipInv_5_StartPolling
  L_SlipInv_5_SendLastVote L_SlipInv_5_SendVoted L_SlipInv_5_Succeed L_SlipInv_5_Forget
  L_SlipInv_5_NextBallot L_SlipInv_5_LastVote L_SlipInv_5_BeginBallot L_SlipInv_5_Voted
  L_SlipInv_5_Success L_SlipInv_6_TryNewBallot L_SlipInv_6_SendNextBallot
  L_SlipInv_6_SendBeginBallot L_SlipInv_6_SendSuccess L_SlipInv_6_StartPolling
  L_SlipInv_6_SendLastVote L_SlipInv_6_SendVoted L_SlipInv_6_Succeed L_SlipInv_6_Forget
  L_SlipInv_6_NextBallot L_SlipInv_6_LastVote L_SlipInv_6_BeginBallot L_SlipInv_6_Voted
  L_SlipInv_6_Success L_PromiseInv_all_TryNewBallot L_PromiseInv_all_SendNextBallot
  L_PromiseInv_all_SendBeginBallot L_PromiseInv_all_SendSuccess L_PromiseInv_all_StartPolling
  L_PromiseInv_all_SendLastVote L_PromiseInv_all_SendVoted L_PromiseInv_all_Succeed
  L_PromiseInv_all_Forget L_PromiseInv_all_NextBallot L_PromiseInv_all_LastVote
  L_PromiseInv_all_BeginBallot L_PromiseInv_all_Voted L_PromiseInv_all_Success
  L_BeginInv_1_TryNewBallot L_BeginInv_1_SendNextBallot L_BeginInv_1_SendBeginBallot
  L_BeginInv_1_SendSuccess L_BeginInv_1_StartPolling L_BeginInv_1_SendLastVote
  L_BeginInv_1_SendVoted L_BeginInv_1_Succeed L_BeginInv_1_Forget L_BeginInv_1_NextBallot
  L_BeginInv_1_LastVote L_BeginInv_1_BeginBallot L_BeginInv_1_Voted L_BeginInv_1_Success
  L_BeginInv_2_TryNewBallot L_BeginInv_2_SendNextBallot L_BeginInv_2_SendBeginBallot
  L_BeginInv_2_SendSuccess L_BeginInv_2_StartPolling L_BeginInv_2_SendLastVote
  L_BeginInv_2_SendVoted L_BeginInv_2_Succeed L_BeginInv_2_Forget L_BeginInv_2_NextBallot
  L_BeginInv_2_LastVote L_BeginInv_2_BeginBallot L_BeginInv_2_Voted L_BeginInv_2_Success
  L_BeginInv_3_TryNewBallot L_BeginInv_3_SendNextBallot L_BeginInv_3_SendBeginBallot
  L_BeginInv_3_SendSuccess L_BeginInv_3_StartPolling L_BeginInv_3_SendLastVote
  L_BeginInv_3_SendVoted L_BeginInv_3_Succeed L_BeginInv_3_Forget L_BeginInv_3_NextBallot
  L_BeginInv_3_LastVote L_BeginInv_3_BeginBallot L_BeginInv_3_Voted L_BeginInv_3_Success
  L_BeginInv_4_TryNewBallot L_BeginInv_4_SendNextBallot L_BeginInv_4_SendBeginBallot
  L_BeginInv_4_SendSuccess L_BeginInv_4_StartPolling L_BeginInv_4_SendLastVote
  L_BeginInv_4_SendVoted L_BeginInv_4_Succeed L_BeginInv_4_Forget L_BeginInv_4_NextBallot
  L_BeginInv_4_LastVote L_BeginInv_4_BeginBallot L_BeginInv_4_Voted L_BeginInv_4_Success
  L_BeginInv_5_TryNewBallot L_BeginInv_5_SendNextBallot L_BeginInv_5_SendBeginBallot
  L_BeginInv_5_SendSuccess L_BeginInv_5_StartPolling L_BeginInv_5_SendLastVote
  L_BeginInv_5_SendVoted L_BeginInv_5_Succeed L_BeginInv_5_Forget L_BeginInv_5_NextBallot
  L_BeginInv_5_LastVote L_BeginInv_5_BeginBallot L_BeginInv_5_Voted L_BeginInv_5_Success
  L_VotedInv_1_TryNewBallot L_VotedInv_1_SendNextBallot L_VotedInv_1_SendBeginBallot
  L_VotedInv_1_SendSuccess L_VotedInv_1_StartPolling L_VotedInv_1_SendLastVote
  L_VotedInv_1_SendVoted L_VotedInv_1_Succeed L_VotedInv_1_Forget L_VotedInv_1_NextBallot
  L_VotedInv_1_LastVote L_VotedInv_1_BeginBallot L_VotedInv_1_Voted L_VotedInv_1_Success
  L_VotedInv_2_TryNewBallot L_VotedInv_2_SendNextBallot L_VotedInv_2_SendBeginBallot
  L_VotedInv_2_SendSuccess L_VotedInv_2_StartPolling L_VotedInv_2_SendLastVote
  L_VotedInv_2_SendVoted L_VotedInv_2_Succeed L_VotedInv_2_Forget L_VotedInv_2_NextBallot
  L_VotedInv_2_LastVote L_VotedInv_2_BeginBallot L_VotedInv_2_Voted L_VotedInv_2_Success
  L_OutcomeChosen_all_TryNewBallot L_OutcomeChosen_all_SendNextBallot
  L_OutcomeChosen_all_SendBeginBallot L_OutcomeChosen_all_SendSuccess
  L_OutcomeChosen_all_StartPolling L_OutcomeChosen_all_SendLastVote L_OutcomeChosen_all_SendVoted
  L_OutcomeChosen_all_Succeed L_OutcomeChosen_all_Forget L_OutcomeChosen_all_NextBallot
  L_OutcomeChosen_all_LastVote L_OutcomeChosen_all_BeginBallot L_OutcomeChosen_all_Voted
  L_OutcomeChosen_all_Success L_OutcomeInv_2_TryNewBallot L_OutcomeInv_2_SendNextBallot
  L_OutcomeInv_2_SendBeginBallot L_OutcomeInv_2_SendSuccess L_OutcomeInv_2_StartPolling
  L_OutcomeInv_2_SendLastVote L_OutcomeInv_2_SendVoted L_OutcomeInv_2_Succeed L_OutcomeInv_2_Forget
  L_OutcomeInv_2_NextBallot L_OutcomeInv_2_LastVote L_OutcomeInv_2_BeginBallot L_OutcomeInv_2_Voted
  L_OutcomeInv_2_Success P_Consistent P_OutcomeChosen.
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
  - apply (I_TypeOK_votes C HA st H).
  - apply (I_LedgerInv_1 C HA st H).
  - apply (I_LedgerInv_2 C HA st H).
  - apply (I_LedgerInv_3 C HA st H).
  - apply (I_LedgerInv_4 C HA st H).
  - apply (I_SlipInv_1 C HA st H).
  - apply (I_SlipInv_2 C HA st H).
  - apply (I_SlipInv_3 C HA st H).
  - apply (I_SlipInv_4 C HA st H).
  - apply (I_SlipInv_5 C HA st H).
  - apply (I_SlipInv_6 C HA st H).
  - apply (I_PromiseInv_all C HA st H).
  - apply (I_BeginInv_1 C HA st H).
  - apply (I_BeginInv_2 C HA st H).
  - apply (I_BeginInv_3 C HA st H).
  - apply (I_BeginInv_4 C HA st H).
  - apply (I_BeginInv_5 C HA st H).
  - apply (I_VotedInv_1 C HA st H).
  - apply (I_VotedInv_2 C HA st H).
  - apply (I_OutcomeChosen_all C HA st H).
  - apply (I_OutcomeInv_2 C HA st H).
Qed.
Lemma step_TryNewBallot : forall st st' p a1,
  Invariant st -> Priest p -> 0 <= a1 <= MaxBallot -> Moves p (TryNewBallot a1) st st' -> Invariant st'.
Proof.
  intros st st' p a1 H Hp He HM. pose proof H as HI. unfold Invariant in H.
  apart H. unfold Invariant. conjuncts.
  - eapply (L_TypeOK_nodes_TryNewBallot C HA st st' p a1); eassumption.
  - eapply (L_TypeOK_net_TryNewBallot C HA st st' p a1); eassumption.
  - eapply (L_TypeOK_votes_TryNewBallot C HA st st' p a1); eassumption.
  - eapply (L_LedgerInv_1_TryNewBallot C HA st st' p a1); eassumption.
  - eapply (L_LedgerInv_2_TryNewBallot C HA st st' p a1); eassumption.
  - eapply (L_LedgerInv_3_TryNewBallot C HA st st' p a1); eassumption.
  - eapply (L_LedgerInv_4_TryNewBallot C HA st st' p a1); eassumption.
  - eapply (L_SlipInv_1_TryNewBallot C HA st st' p a1); eassumption.
  - eapply (L_SlipInv_2_TryNewBallot C HA st st' p a1); eassumption.
  - eapply (L_SlipInv_3_TryNewBallot C HA st st' p a1); eassumption.
  - eapply (L_SlipInv_4_TryNewBallot C HA st st' p a1); eassumption.
  - eapply (L_SlipInv_5_TryNewBallot C HA st st' p a1); eassumption.
  - eapply (L_SlipInv_6_TryNewBallot C HA st st' p a1); eassumption.
  - eapply (L_PromiseInv_all_TryNewBallot C HA st st' p a1); eassumption.
  - eapply (L_BeginInv_1_TryNewBallot C HA st st' p a1); eassumption.
  - eapply (L_BeginInv_2_TryNewBallot C HA st st' p a1); eassumption.
  - eapply (L_BeginInv_3_TryNewBallot C HA st st' p a1); eassumption.
  - eapply (L_BeginInv_4_TryNewBallot C HA st st' p a1); eassumption.
  - eapply (L_BeginInv_5_TryNewBallot C HA st st' p a1); eassumption.
  - eapply (L_VotedInv_1_TryNewBallot C HA st st' p a1); eassumption.
  - eapply (L_VotedInv_2_TryNewBallot C HA st st' p a1); eassumption.
  - eapply (L_OutcomeChosen_all_TryNewBallot C HA st st' p a1); eassumption.
  - eapply (L_OutcomeInv_2_TryNewBallot C HA st st' p a1); eassumption.
Qed.
Lemma step_SendNextBallot : forall st st' p a1,
  Invariant st -> Priest p -> Priest a1 -> Moves p (SendNextBallot a1) st st' -> Invariant st'.
Proof.
  intros st st' p a1 H Hp He HM. pose proof H as HI. unfold Invariant in H.
  apart H. unfold Invariant. conjuncts.
  - eapply (L_TypeOK_nodes_SendNextBallot C HA st st' p a1); eassumption.
  - eapply (L_TypeOK_net_SendNextBallot C HA st st' p a1); eassumption.
  - eapply (L_TypeOK_votes_SendNextBallot C HA st st' p a1); eassumption.
  - eapply (L_LedgerInv_1_SendNextBallot C HA st st' p a1); eassumption.
  - eapply (L_LedgerInv_2_SendNextBallot C HA st st' p a1); eassumption.
  - eapply (L_LedgerInv_3_SendNextBallot C HA st st' p a1); eassumption.
  - eapply (L_LedgerInv_4_SendNextBallot C HA st st' p a1); eassumption.
  - eapply (L_SlipInv_1_SendNextBallot C HA st st' p a1); eassumption.
  - eapply (L_SlipInv_2_SendNextBallot C HA st st' p a1); eassumption.
  - eapply (L_SlipInv_3_SendNextBallot C HA st st' p a1); eassumption.
  - eapply (L_SlipInv_4_SendNextBallot C HA st st' p a1); eassumption.
  - eapply (L_SlipInv_5_SendNextBallot C HA st st' p a1); eassumption.
  - eapply (L_SlipInv_6_SendNextBallot C HA st st' p a1); eassumption.
  - eapply (L_PromiseInv_all_SendNextBallot C HA st st' p a1); eassumption.
  - eapply (L_BeginInv_1_SendNextBallot C HA st st' p a1); eassumption.
  - eapply (L_BeginInv_2_SendNextBallot C HA st st' p a1); eassumption.
  - eapply (L_BeginInv_3_SendNextBallot C HA st st' p a1); eassumption.
  - eapply (L_BeginInv_4_SendNextBallot C HA st st' p a1); eassumption.
  - eapply (L_BeginInv_5_SendNextBallot C HA st st' p a1); eassumption.
  - eapply (L_VotedInv_1_SendNextBallot C HA st st' p a1); eassumption.
  - eapply (L_VotedInv_2_SendNextBallot C HA st st' p a1); eassumption.
  - eapply (L_OutcomeChosen_all_SendNextBallot C HA st st' p a1); eassumption.
  - eapply (L_OutcomeInv_2_SendNextBallot C HA st st' p a1); eassumption.
Qed.
Lemma step_SendBeginBallot : forall st st' p a1,
  Invariant st -> Priest p -> Priest a1 -> Moves p (SendBeginBallot a1) st st' -> Invariant st'.
Proof.
  intros st st' p a1 H Hp He HM. pose proof H as HI. unfold Invariant in H.
  apart H. unfold Invariant. conjuncts.
  - eapply (L_TypeOK_nodes_SendBeginBallot C HA st st' p a1); eassumption.
  - eapply (L_TypeOK_net_SendBeginBallot C HA st st' p a1); eassumption.
  - eapply (L_TypeOK_votes_SendBeginBallot C HA st st' p a1); eassumption.
  - eapply (L_LedgerInv_1_SendBeginBallot C HA st st' p a1); eassumption.
  - eapply (L_LedgerInv_2_SendBeginBallot C HA st st' p a1); eassumption.
  - eapply (L_LedgerInv_3_SendBeginBallot C HA st st' p a1); eassumption.
  - eapply (L_LedgerInv_4_SendBeginBallot C HA st st' p a1); eassumption.
  - eapply (L_SlipInv_1_SendBeginBallot C HA st st' p a1); eassumption.
  - eapply (L_SlipInv_2_SendBeginBallot C HA st st' p a1); eassumption.
  - eapply (L_SlipInv_3_SendBeginBallot C HA st st' p a1); eassumption.
  - eapply (L_SlipInv_4_SendBeginBallot C HA st st' p a1); eassumption.
  - eapply (L_SlipInv_5_SendBeginBallot C HA st st' p a1); eassumption.
  - eapply (L_SlipInv_6_SendBeginBallot C HA st st' p a1); eassumption.
  - eapply (L_PromiseInv_all_SendBeginBallot C HA st st' p a1); eassumption.
  - eapply (L_BeginInv_1_SendBeginBallot C HA st st' p a1); eassumption.
  - eapply (L_BeginInv_2_SendBeginBallot C HA st st' p a1); eassumption.
  - eapply (L_BeginInv_3_SendBeginBallot C HA st st' p a1); eassumption.
  - eapply (L_BeginInv_4_SendBeginBallot C HA st st' p a1); eassumption.
  - eapply (L_BeginInv_5_SendBeginBallot C HA st st' p a1); eassumption.
  - eapply (L_VotedInv_1_SendBeginBallot C HA st st' p a1); eassumption.
  - eapply (L_VotedInv_2_SendBeginBallot C HA st st' p a1); eassumption.
  - eapply (L_OutcomeChosen_all_SendBeginBallot C HA st st' p a1); eassumption.
  - eapply (L_OutcomeInv_2_SendBeginBallot C HA st st' p a1); eassumption.
Qed.
Lemma step_SendSuccess : forall st st' p a1,
  Invariant st -> Priest p -> Priest a1 -> Moves p (SendSuccess a1) st st' -> Invariant st'.
Proof.
  intros st st' p a1 H Hp He HM. pose proof H as HI. unfold Invariant in H.
  apart H. unfold Invariant. conjuncts.
  - eapply (L_TypeOK_nodes_SendSuccess C HA st st' p a1); eassumption.
  - eapply (L_TypeOK_net_SendSuccess C HA st st' p a1); eassumption.
  - eapply (L_TypeOK_votes_SendSuccess C HA st st' p a1); eassumption.
  - eapply (L_LedgerInv_1_SendSuccess C HA st st' p a1); eassumption.
  - eapply (L_LedgerInv_2_SendSuccess C HA st st' p a1); eassumption.
  - eapply (L_LedgerInv_3_SendSuccess C HA st st' p a1); eassumption.
  - eapply (L_LedgerInv_4_SendSuccess C HA st st' p a1); eassumption.
  - eapply (L_SlipInv_1_SendSuccess C HA st st' p a1); eassumption.
  - eapply (L_SlipInv_2_SendSuccess C HA st st' p a1); eassumption.
  - eapply (L_SlipInv_3_SendSuccess C HA st st' p a1); eassumption.
  - eapply (L_SlipInv_4_SendSuccess C HA st st' p a1); eassumption.
  - eapply (L_SlipInv_5_SendSuccess C HA st st' p a1); eassumption.
  - eapply (L_SlipInv_6_SendSuccess C HA st st' p a1); eassumption.
  - eapply (L_PromiseInv_all_SendSuccess C HA st st' p a1); eassumption.
  - eapply (L_BeginInv_1_SendSuccess C HA st st' p a1); eassumption.
  - eapply (L_BeginInv_2_SendSuccess C HA st st' p a1); eassumption.
  - eapply (L_BeginInv_3_SendSuccess C HA st st' p a1); eassumption.
  - eapply (L_BeginInv_4_SendSuccess C HA st st' p a1); eassumption.
  - eapply (L_BeginInv_5_SendSuccess C HA st st' p a1); eassumption.
  - eapply (L_VotedInv_1_SendSuccess C HA st st' p a1); eassumption.
  - eapply (L_VotedInv_2_SendSuccess C HA st st' p a1); eassumption.
  - eapply (L_OutcomeChosen_all_SendSuccess C HA st st' p a1); eassumption.
  - eapply (L_OutcomeInv_2_SendSuccess C HA st st' p a1); eassumption.
Qed.
Lemma step_StartPolling : forall st st' p a1 a2,
  Invariant st -> Priest p -> SubsetOf (members N) a1 /\ 0 <= a2 <= MaxDecree -> Moves p (StartPolling a1 a2) st st' -> Invariant st'.
Proof.
  intros st st' p a1 a2 H Hp He HM. pose proof H as HI. unfold Invariant in H.
  apart H. unfold Invariant. conjuncts.
  - eapply (L_TypeOK_nodes_StartPolling C HA st st' p a1 a2); eassumption.
  - eapply (L_TypeOK_net_StartPolling C HA st st' p a1 a2); eassumption.
  - eapply (L_TypeOK_votes_StartPolling C HA st st' p a1 a2); eassumption.
  - eapply (L_LedgerInv_1_StartPolling C HA st st' p a1 a2); eassumption.
  - eapply (L_LedgerInv_2_StartPolling C HA st st' p a1 a2); eassumption.
  - eapply (L_LedgerInv_3_StartPolling C HA st st' p a1 a2); eassumption.
  - eapply (L_LedgerInv_4_StartPolling C HA st st' p a1 a2); eassumption.
  - eapply (L_SlipInv_1_StartPolling C HA st st' p a1 a2); eassumption.
  - eapply (L_SlipInv_2_StartPolling C HA st st' p a1 a2); eassumption.
  - eapply (L_SlipInv_3_StartPolling C HA st st' p a1 a2); eassumption.
  - eapply (L_SlipInv_4_StartPolling C HA st st' p a1 a2); eassumption.
  - eapply (L_SlipInv_5_StartPolling C HA st st' p a1 a2); eassumption.
  - eapply (L_SlipInv_6_StartPolling C HA st st' p a1 a2); eassumption.
  - eapply (L_PromiseInv_all_StartPolling C HA st st' p a1 a2); eassumption.
  - eapply (L_BeginInv_1_StartPolling C HA st st' p a1 a2); eassumption.
  - eapply (L_BeginInv_2_StartPolling C HA st st' p a1 a2); eassumption.
  - eapply (L_BeginInv_3_StartPolling C HA st st' p a1 a2); eassumption.
  - eapply (L_BeginInv_4_StartPolling C HA st st' p a1 a2); eassumption.
  - eapply (L_BeginInv_5_StartPolling C HA st st' p a1 a2); eassumption.
  - eapply (L_VotedInv_1_StartPolling C HA st st' p a1 a2); eassumption.
  - eapply (L_VotedInv_2_StartPolling C HA st st' p a1 a2); eassumption.
  - eapply (L_OutcomeChosen_all_StartPolling C HA st st' p a1 a2); eassumption.
  - eapply (L_OutcomeInv_2_StartPolling C HA st st' p a1 a2); eassumption.
Qed.
Lemma step_SendLastVote : forall st st' p,
  Invariant st -> Priest p -> True -> Moves p (SendLastVote) st st' -> Invariant st'.
Proof.
  intros st st' p H Hp He HM. pose proof H as HI. unfold Invariant in H.
  apart H. unfold Invariant. conjuncts.
  - eapply (L_TypeOK_nodes_SendLastVote C HA st st' p); eassumption.
  - eapply (L_TypeOK_net_SendLastVote C HA st st' p); eassumption.
  - eapply (L_TypeOK_votes_SendLastVote C HA st st' p); eassumption.
  - eapply (L_LedgerInv_1_SendLastVote C HA st st' p); eassumption.
  - eapply (L_LedgerInv_2_SendLastVote C HA st st' p); eassumption.
  - eapply (L_LedgerInv_3_SendLastVote C HA st st' p); eassumption.
  - eapply (L_LedgerInv_4_SendLastVote C HA st st' p); eassumption.
  - eapply (L_SlipInv_1_SendLastVote C HA st st' p); eassumption.
  - eapply (L_SlipInv_2_SendLastVote C HA st st' p); eassumption.
  - eapply (L_SlipInv_3_SendLastVote C HA st st' p); eassumption.
  - eapply (L_SlipInv_4_SendLastVote C HA st st' p); eassumption.
  - eapply (L_SlipInv_5_SendLastVote C HA st st' p); eassumption.
  - eapply (L_SlipInv_6_SendLastVote C HA st st' p); eassumption.
  - eapply (L_PromiseInv_all_SendLastVote C HA st st' p); eassumption.
  - eapply (L_BeginInv_1_SendLastVote C HA st st' p); eassumption.
  - eapply (L_BeginInv_2_SendLastVote C HA st st' p); eassumption.
  - eapply (L_BeginInv_3_SendLastVote C HA st st' p); eassumption.
  - eapply (L_BeginInv_4_SendLastVote C HA st st' p); eassumption.
  - eapply (L_BeginInv_5_SendLastVote C HA st st' p); eassumption.
  - eapply (L_VotedInv_1_SendLastVote C HA st st' p); eassumption.
  - eapply (L_VotedInv_2_SendLastVote C HA st st' p); eassumption.
  - eapply (L_OutcomeChosen_all_SendLastVote C HA st st' p); eassumption.
  - eapply (L_OutcomeInv_2_SendLastVote C HA st st' p); eassumption.
Qed.
Lemma step_SendVoted : forall st st' p,
  Invariant st -> Priest p -> True -> Moves p (SendVoted) st st' -> Invariant st'.
Proof.
  intros st st' p H Hp He HM. pose proof H as HI. unfold Invariant in H.
  apart H. unfold Invariant. conjuncts.
  - eapply (L_TypeOK_nodes_SendVoted C HA st st' p); eassumption.
  - eapply (L_TypeOK_net_SendVoted C HA st st' p); eassumption.
  - eapply (L_TypeOK_votes_SendVoted C HA st st' p); eassumption.
  - eapply (L_LedgerInv_1_SendVoted C HA st st' p); eassumption.
  - eapply (L_LedgerInv_2_SendVoted C HA st st' p); eassumption.
  - eapply (L_LedgerInv_3_SendVoted C HA st st' p); eassumption.
  - eapply (L_LedgerInv_4_SendVoted C HA st st' p); eassumption.
  - eapply (L_SlipInv_1_SendVoted C HA st st' p); eassumption.
  - eapply (L_SlipInv_2_SendVoted C HA st st' p); eassumption.
  - eapply (L_SlipInv_3_SendVoted C HA st st' p); eassumption.
  - eapply (L_SlipInv_4_SendVoted C HA st st' p); eassumption.
  - eapply (L_SlipInv_5_SendVoted C HA st st' p); eassumption.
  - eapply (L_SlipInv_6_SendVoted C HA st st' p); eassumption.
  - eapply (L_PromiseInv_all_SendVoted C HA st st' p); eassumption.
  - eapply (L_BeginInv_1_SendVoted C HA st st' p); eassumption.
  - eapply (L_BeginInv_2_SendVoted C HA st st' p); eassumption.
  - eapply (L_BeginInv_3_SendVoted C HA st st' p); eassumption.
  - eapply (L_BeginInv_4_SendVoted C HA st st' p); eassumption.
  - eapply (L_BeginInv_5_SendVoted C HA st st' p); eassumption.
  - eapply (L_VotedInv_1_SendVoted C HA st st' p); eassumption.
  - eapply (L_VotedInv_2_SendVoted C HA st st' p); eassumption.
  - eapply (L_OutcomeChosen_all_SendVoted C HA st st' p); eassumption.
  - eapply (L_OutcomeInv_2_SendVoted C HA st st' p); eassumption.
Qed.
Lemma step_Succeed : forall st st' p,
  Invariant st -> Priest p -> True -> Moves p (Succeed) st st' -> Invariant st'.
Proof.
  intros st st' p H Hp He HM. pose proof H as HI. unfold Invariant in H.
  apart H. unfold Invariant. conjuncts.
  - eapply (L_TypeOK_nodes_Succeed C HA st st' p); eassumption.
  - eapply (L_TypeOK_net_Succeed C HA st st' p); eassumption.
  - eapply (L_TypeOK_votes_Succeed C HA st st' p); eassumption.
  - eapply (L_LedgerInv_1_Succeed C HA st st' p); eassumption.
  - eapply (L_LedgerInv_2_Succeed C HA st st' p); eassumption.
  - eapply (L_LedgerInv_3_Succeed C HA st st' p); eassumption.
  - eapply (L_LedgerInv_4_Succeed C HA st st' p); eassumption.
  - eapply (L_SlipInv_1_Succeed C HA st st' p); eassumption.
  - eapply (L_SlipInv_2_Succeed C HA st st' p); eassumption.
  - eapply (L_SlipInv_3_Succeed C HA st st' p); eassumption.
  - eapply (L_SlipInv_4_Succeed C HA st st' p); eassumption.
  - eapply (L_SlipInv_5_Succeed C HA st st' p); eassumption.
  - eapply (L_SlipInv_6_Succeed C HA st st' p); eassumption.
  - eapply (L_PromiseInv_all_Succeed C HA st st' p); eassumption.
  - eapply (L_BeginInv_1_Succeed C HA st st' p); eassumption.
  - eapply (L_BeginInv_2_Succeed C HA st st' p); eassumption.
  - eapply (L_BeginInv_3_Succeed C HA st st' p); eassumption.
  - eapply (L_BeginInv_4_Succeed C HA st st' p); eassumption.
  - eapply (L_BeginInv_5_Succeed C HA st st' p); eassumption.
  - eapply (L_VotedInv_1_Succeed C HA st st' p); eassumption.
  - eapply (L_VotedInv_2_Succeed C HA st st' p); eassumption.
  - eapply (L_OutcomeChosen_all_Succeed C HA st st' p); eassumption.
  - eapply (L_OutcomeInv_2_Succeed C HA st st' p); eassumption.
Qed.
Lemma step_Forget : forall st st' p,
  Invariant st -> Priest p -> True -> Moves p (Forget) st st' -> Invariant st'.
Proof.
  intros st st' p H Hp He HM. pose proof H as HI. unfold Invariant in H.
  apart H. unfold Invariant. conjuncts.
  - eapply (L_TypeOK_nodes_Forget C HA st st' p); eassumption.
  - eapply (L_TypeOK_net_Forget C HA st st' p); eassumption.
  - eapply (L_TypeOK_votes_Forget C HA st st' p); eassumption.
  - eapply (L_LedgerInv_1_Forget C HA st st' p); eassumption.
  - eapply (L_LedgerInv_2_Forget C HA st st' p); eassumption.
  - eapply (L_LedgerInv_3_Forget C HA st st' p); eassumption.
  - eapply (L_LedgerInv_4_Forget C HA st st' p); eassumption.
  - eapply (L_SlipInv_1_Forget C HA st st' p); eassumption.
  - eapply (L_SlipInv_2_Forget C HA st st' p); eassumption.
  - eapply (L_SlipInv_3_Forget C HA st st' p); eassumption.
  - eapply (L_SlipInv_4_Forget C HA st st' p); eassumption.
  - eapply (L_SlipInv_5_Forget C HA st st' p); eassumption.
  - eapply (L_SlipInv_6_Forget C HA st st' p); eassumption.
  - eapply (L_PromiseInv_all_Forget C HA st st' p); eassumption.
  - eapply (L_BeginInv_1_Forget C HA st st' p); eassumption.
  - eapply (L_BeginInv_2_Forget C HA st st' p); eassumption.
  - eapply (L_BeginInv_3_Forget C HA st st' p); eassumption.
  - eapply (L_BeginInv_4_Forget C HA st st' p); eassumption.
  - eapply (L_BeginInv_5_Forget C HA st st' p); eassumption.
  - eapply (L_VotedInv_1_Forget C HA st st' p); eassumption.
  - eapply (L_VotedInv_2_Forget C HA st st' p); eassumption.
  - eapply (L_OutcomeChosen_all_Forget C HA st st' p); eassumption.
  - eapply (L_OutcomeInv_2_Forget C HA st st' p); eassumption.
Qed.
Lemma step_NextBallot : forall st st' p a2,
  Invariant st -> Priest p -> net st (NextBallot p a2) -> Moves p (EvNextBallot p a2) st st' -> Invariant st'.
Proof.
  intros st st' p a2 H Hp He HM. pose proof H as HI. unfold Invariant in H.
  apart H. unfold Invariant. conjuncts.
  - eapply (L_TypeOK_nodes_NextBallot C HA st st' p a2); eassumption.
  - eapply (L_TypeOK_net_NextBallot C HA st st' p a2); eassumption.
  - eapply (L_TypeOK_votes_NextBallot C HA st st' p a2); eassumption.
  - eapply (L_LedgerInv_1_NextBallot C HA st st' p a2); eassumption.
  - eapply (L_LedgerInv_2_NextBallot C HA st st' p a2); eassumption.
  - eapply (L_LedgerInv_3_NextBallot C HA st st' p a2); eassumption.
  - eapply (L_LedgerInv_4_NextBallot C HA st st' p a2); eassumption.
  - eapply (L_SlipInv_1_NextBallot C HA st st' p a2); eassumption.
  - eapply (L_SlipInv_2_NextBallot C HA st st' p a2); eassumption.
  - eapply (L_SlipInv_3_NextBallot C HA st st' p a2); eassumption.
  - eapply (L_SlipInv_4_NextBallot C HA st st' p a2); eassumption.
  - eapply (L_SlipInv_5_NextBallot C HA st st' p a2); eassumption.
  - eapply (L_SlipInv_6_NextBallot C HA st st' p a2); eassumption.
  - eapply (L_PromiseInv_all_NextBallot C HA st st' p a2); eassumption.
  - eapply (L_BeginInv_1_NextBallot C HA st st' p a2); eassumption.
  - eapply (L_BeginInv_2_NextBallot C HA st st' p a2); eassumption.
  - eapply (L_BeginInv_3_NextBallot C HA st st' p a2); eassumption.
  - eapply (L_BeginInv_4_NextBallot C HA st st' p a2); eassumption.
  - eapply (L_BeginInv_5_NextBallot C HA st st' p a2); eassumption.
  - eapply (L_VotedInv_1_NextBallot C HA st st' p a2); eassumption.
  - eapply (L_VotedInv_2_NextBallot C HA st st' p a2); eassumption.
  - eapply (L_OutcomeChosen_all_NextBallot C HA st st' p a2); eassumption.
  - eapply (L_OutcomeInv_2_NextBallot C HA st st' p a2); eassumption.
Qed.
Lemma step_LastVote : forall st st' p a2 a3 a4 a5,
  Invariant st -> Priest p -> net st (LastVote p a2 a3 a4 a5) -> Moves p (EvLastVote p a2 a3 a4 a5) st st' -> Invariant st'.
Proof.
  intros st st' p a2 a3 a4 a5 H Hp He HM. pose proof H as HI. unfold Invariant in H.
  apart H. unfold Invariant. conjuncts.
  - eapply (L_TypeOK_nodes_LastVote C HA st st' p a2 a3 a4 a5); eassumption.
  - eapply (L_TypeOK_net_LastVote C HA st st' p a2 a3 a4 a5); eassumption.
  - eapply (L_TypeOK_votes_LastVote C HA st st' p a2 a3 a4 a5); eassumption.
  - eapply (L_LedgerInv_1_LastVote C HA st st' p a2 a3 a4 a5); eassumption.
  - eapply (L_LedgerInv_2_LastVote C HA st st' p a2 a3 a4 a5); eassumption.
  - eapply (L_LedgerInv_3_LastVote C HA st st' p a2 a3 a4 a5); eassumption.
  - eapply (L_LedgerInv_4_LastVote C HA st st' p a2 a3 a4 a5); eassumption.
  - eapply (L_SlipInv_1_LastVote C HA st st' p a2 a3 a4 a5); eassumption.
  - eapply (L_SlipInv_2_LastVote C HA st st' p a2 a3 a4 a5); eassumption.
  - eapply (L_SlipInv_3_LastVote C HA st st' p a2 a3 a4 a5); eassumption.
  - eapply (L_SlipInv_4_LastVote C HA st st' p a2 a3 a4 a5); eassumption.
  - eapply (L_SlipInv_5_LastVote C HA st st' p a2 a3 a4 a5); eassumption.
  - eapply (L_SlipInv_6_LastVote C HA st st' p a2 a3 a4 a5); eassumption.
  - eapply (L_PromiseInv_all_LastVote C HA st st' p a2 a3 a4 a5); eassumption.
  - eapply (L_BeginInv_1_LastVote C HA st st' p a2 a3 a4 a5); eassumption.
  - eapply (L_BeginInv_2_LastVote C HA st st' p a2 a3 a4 a5); eassumption.
  - eapply (L_BeginInv_3_LastVote C HA st st' p a2 a3 a4 a5); eassumption.
  - eapply (L_BeginInv_4_LastVote C HA st st' p a2 a3 a4 a5); eassumption.
  - eapply (L_BeginInv_5_LastVote C HA st st' p a2 a3 a4 a5); eassumption.
  - eapply (L_VotedInv_1_LastVote C HA st st' p a2 a3 a4 a5); eassumption.
  - eapply (L_VotedInv_2_LastVote C HA st st' p a2 a3 a4 a5); eassumption.
  - eapply (L_OutcomeChosen_all_LastVote C HA st st' p a2 a3 a4 a5); eassumption.
  - eapply (L_OutcomeInv_2_LastVote C HA st st' p a2 a3 a4 a5); eassumption.
Qed.
Lemma step_BeginBallot : forall st st' p a2 a3,
  Invariant st -> Priest p -> net st (BeginBallot p a2 a3) -> Moves p (EvBeginBallot p a2 a3) st st' -> Invariant st'.
Proof.
  intros st st' p a2 a3 H Hp He HM. pose proof H as HI. unfold Invariant in H.
  apart H. unfold Invariant. conjuncts.
  - eapply (L_TypeOK_nodes_BeginBallot C HA st st' p a2 a3); eassumption.
  - eapply (L_TypeOK_net_BeginBallot C HA st st' p a2 a3); eassumption.
  - eapply (L_TypeOK_votes_BeginBallot C HA st st' p a2 a3); eassumption.
  - eapply (L_LedgerInv_1_BeginBallot C HA st st' p a2 a3); eassumption.
  - eapply (L_LedgerInv_2_BeginBallot C HA st st' p a2 a3); eassumption.
  - eapply (L_LedgerInv_3_BeginBallot C HA st st' p a2 a3); eassumption.
  - eapply (L_LedgerInv_4_BeginBallot C HA st st' p a2 a3); eassumption.
  - eapply (L_SlipInv_1_BeginBallot C HA st st' p a2 a3); eassumption.
  - eapply (L_SlipInv_2_BeginBallot C HA st st' p a2 a3); eassumption.
  - eapply (L_SlipInv_3_BeginBallot C HA st st' p a2 a3); eassumption.
  - eapply (L_SlipInv_4_BeginBallot C HA st st' p a2 a3); eassumption.
  - eapply (L_SlipInv_5_BeginBallot C HA st st' p a2 a3); eassumption.
  - eapply (L_SlipInv_6_BeginBallot C HA st st' p a2 a3); eassumption.
  - eapply (L_PromiseInv_all_BeginBallot C HA st st' p a2 a3); eassumption.
  - eapply (L_BeginInv_1_BeginBallot C HA st st' p a2 a3); eassumption.
  - eapply (L_BeginInv_2_BeginBallot C HA st st' p a2 a3); eassumption.
  - eapply (L_BeginInv_3_BeginBallot C HA st st' p a2 a3); eassumption.
  - eapply (L_BeginInv_4_BeginBallot C HA st st' p a2 a3); eassumption.
  - eapply (L_BeginInv_5_BeginBallot C HA st st' p a2 a3); eassumption.
  - eapply (L_VotedInv_1_BeginBallot C HA st st' p a2 a3); eassumption.
  - eapply (L_VotedInv_2_BeginBallot C HA st st' p a2 a3); eassumption.
  - eapply (L_OutcomeChosen_all_BeginBallot C HA st st' p a2 a3); eassumption.
  - eapply (L_OutcomeInv_2_BeginBallot C HA st st' p a2 a3); eassumption.
Qed.
Lemma step_Voted : forall st st' p a2 a3,
  Invariant st -> Priest p -> net st (Voted p a2 a3) -> Moves p (EvVoted p a2 a3) st st' -> Invariant st'.
Proof.
  intros st st' p a2 a3 H Hp He HM. pose proof H as HI. unfold Invariant in H.
  apart H. unfold Invariant. conjuncts.
  - eapply (L_TypeOK_nodes_Voted C HA st st' p a2 a3); eassumption.
  - eapply (L_TypeOK_net_Voted C HA st st' p a2 a3); eassumption.
  - eapply (L_TypeOK_votes_Voted C HA st st' p a2 a3); eassumption.
  - eapply (L_LedgerInv_1_Voted C HA st st' p a2 a3); eassumption.
  - eapply (L_LedgerInv_2_Voted C HA st st' p a2 a3); eassumption.
  - eapply (L_LedgerInv_3_Voted C HA st st' p a2 a3); eassumption.
  - eapply (L_LedgerInv_4_Voted C HA st st' p a2 a3); eassumption.
  - eapply (L_SlipInv_1_Voted C HA st st' p a2 a3); eassumption.
  - eapply (L_SlipInv_2_Voted C HA st st' p a2 a3); eassumption.
  - eapply (L_SlipInv_3_Voted C HA st st' p a2 a3); eassumption.
  - eapply (L_SlipInv_4_Voted C HA st st' p a2 a3); eassumption.
  - eapply (L_SlipInv_5_Voted C HA st st' p a2 a3); eassumption.
  - eapply (L_SlipInv_6_Voted C HA st st' p a2 a3); eassumption.
  - eapply (L_PromiseInv_all_Voted C HA st st' p a2 a3); eassumption.
  - eapply (L_BeginInv_1_Voted C HA st st' p a2 a3); eassumption.
  - eapply (L_BeginInv_2_Voted C HA st st' p a2 a3); eassumption.
  - eapply (L_BeginInv_3_Voted C HA st st' p a2 a3); eassumption.
  - eapply (L_BeginInv_4_Voted C HA st st' p a2 a3); eassumption.
  - eapply (L_BeginInv_5_Voted C HA st st' p a2 a3); eassumption.
  - eapply (L_VotedInv_1_Voted C HA st st' p a2 a3); eassumption.
  - eapply (L_VotedInv_2_Voted C HA st st' p a2 a3); eassumption.
  - eapply (L_OutcomeChosen_all_Voted C HA st st' p a2 a3); eassumption.
  - eapply (L_OutcomeInv_2_Voted C HA st st' p a2 a3); eassumption.
Qed.
Lemma step_Success : forall st st' p a2,
  Invariant st -> Priest p -> net st (Success p a2) -> Moves p (EvSuccess p a2) st st' -> Invariant st'.
Proof.
  intros st st' p a2 H Hp He HM. pose proof H as HI. unfold Invariant in H.
  apart H. unfold Invariant. conjuncts.
  - eapply (L_TypeOK_nodes_Success C HA st st' p a2); eassumption.
  - eapply (L_TypeOK_net_Success C HA st st' p a2); eassumption.
  - eapply (L_TypeOK_votes_Success C HA st st' p a2); eassumption.
  - eapply (L_LedgerInv_1_Success C HA st st' p a2); eassumption.
  - eapply (L_LedgerInv_2_Success C HA st st' p a2); eassumption.
  - eapply (L_LedgerInv_3_Success C HA st st' p a2); eassumption.
  - eapply (L_LedgerInv_4_Success C HA st st' p a2); eassumption.
  - eapply (L_SlipInv_1_Success C HA st st' p a2); eassumption.
  - eapply (L_SlipInv_2_Success C HA st st' p a2); eassumption.
  - eapply (L_SlipInv_3_Success C HA st st' p a2); eassumption.
  - eapply (L_SlipInv_4_Success C HA st st' p a2); eassumption.
  - eapply (L_SlipInv_5_Success C HA st st' p a2); eassumption.
  - eapply (L_SlipInv_6_Success C HA st st' p a2); eassumption.
  - eapply (L_PromiseInv_all_Success C HA st st' p a2); eassumption.
  - eapply (L_BeginInv_1_Success C HA st st' p a2); eassumption.
  - eapply (L_BeginInv_2_Success C HA st st' p a2); eassumption.
  - eapply (L_BeginInv_3_Success C HA st st' p a2); eassumption.
  - eapply (L_BeginInv_4_Success C HA st st' p a2); eassumption.
  - eapply (L_BeginInv_5_Success C HA st st' p a2); eassumption.
  - eapply (L_VotedInv_1_Success C HA st st' p a2); eassumption.
  - eapply (L_VotedInv_2_Success C HA st st' p a2); eassumption.
  - eapply (L_OutcomeChosen_all_Success C HA st st' p a2); eassumption.
  - eapply (L_OutcomeInv_2_Success C HA st st' p a2); eassumption.
Qed.
Lemma next_inv : forall st st', Invariant st -> Next st st' -> Invariant st'.
Proof.
  intros st st' HI [p [Hp [[e [He HT]] | [m [Hm [Ht HT]]]]]]; apply take_moves in HT.
  - destruct e; simpl in He; try contradiction.
    + eapply (step_TryNewBallot st st' p); eassumption.
    + eapply (step_SendNextBallot st st' p); eassumption.
    + eapply (step_SendBeginBallot st st' p); eassumption.
    + eapply (step_SendSuccess st st' p); eassumption.
    + eapply (step_StartPolling st st' p); eassumption.
    + eapply (step_SendLastVote st st' p); eassumption.
    + eapply (step_SendVoted st st' p); eassumption.
    + eapply (step_Succeed st st' p); eassumption.
    + eapply (step_Forget st st' p); eassumption.
  - destruct m; simpl in Ht; subst; simpl in HT.
    + eapply (step_NextBallot st st' p); eassumption.
    + eapply (step_LastVote st st' p); eassumption.
    + eapply (step_BeginBallot st st' p); eassumption.
    + eapply (step_Voted st st' p); eassumption.
    + eapply (step_Success st st' p); eassumption.
Qed.
End Safety.

Theorem Consistent_safe : forall C : Constants, Assumptions ->
  forall st, Reachable Init Next st -> Consistent st.
Proof.
  intros C HA st HR.
  apply (reach_inv Init Next Invariant (init_inv HA) (next_inv HA)) in HR.
  exact (P_Consistent C HA st HR).
Qed.

Theorem OutcomeChosen_safe : forall C : Constants, Assumptions ->
  forall st, Reachable Init Next st -> OutcomeChosen st.
Proof.
  intros C HA st HR.
  apply (reach_inv Init Next Invariant (init_inv HA) (next_inv HA)) in HR.
  exact (P_OutcomeChosen C HA st HR).
Qed.
