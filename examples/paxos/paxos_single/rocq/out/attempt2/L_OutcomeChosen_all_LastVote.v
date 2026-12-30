(* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
 *
 * Licensed under the Apache License, Version 2.0 (the "License").
 * SPDX-License-Identifier: Apache-2.0
 *)
From Stdlib Require Import ZArith Lia List Bool Setoid.
From UltraState Require Import Ranges Majority Update Finite Cluster Tactic.
From Proof Require Import Spec Terms Crush Inv TypeOK_nodes TypeOK_net TypeOK_votes LedgerInv_1
  LedgerInv_2 LedgerInv_3 LedgerInv_4 SlipInv_1 SlipInv_2 SlipInv_3 SlipInv_4 SlipInv_5 SlipInv_6
  PromiseInv_all BeginInv_1 BeginInv_2 BeginInv_3 BeginInv_4 BeginInv_5 VotedInv_1 VotedInv_2
  OutcomeChosen_all OutcomeInv_2.
Import ListNotations.
Open Scope Z_scope.

Lemma L_OutcomeChosen_all_LastVote : forall C : Constants, Assumptions -> forall st st' p a2 a3 a4 a5,
  Invariant st ->
  Priest p -> net st (LastVote p a2 a3 a4 a5) -> Moves p (EvLastVote p a2 a3 a4 a5) st st' -> OutcomeChosen_all st'.
Proof.
  intros. begin_step.
  unfold Invariant, TypeOK_nodes, TypeOK_net, TypeOK_votes, LedgerInv_1, LedgerInv_2, LedgerInv_3,
  LedgerInv_4, SlipInv_1, SlipInv_2, SlipInv_3, SlipInv_4, SlipInv_5, SlipInv_6, PromiseInv_all,
  BeginInv_1, BeginInv_2, BeginInv_3, BeginInv_4, BeginInv_5, VotedInv_1, VotedInv_2,
  OutcomeChosen_all, OutcomeInv_2 in *.
  crush.
Qed.
