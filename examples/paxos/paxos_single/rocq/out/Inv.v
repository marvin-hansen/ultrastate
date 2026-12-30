(* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
 *
 * Licensed under the Apache License, Version 2.0 (the "License").
 * SPDX-License-Identifier: Apache-2.0
 *)
From Stdlib Require Import ZArith Lia List Bool Setoid.
From UltraState Require Import Ranges Majority Update Finite Cluster Tactic.
From Proof Require Import Spec TypeOK_nodes TypeOK_net TypeOK_votes LedgerInv_1 LedgerInv_2
  LedgerInv_3 LedgerInv_4 SlipInv_1 SlipInv_2 SlipInv_3 SlipInv_4 SlipInv_5 SlipInv_6 PromiseInv_all
  BeginInv_1 BeginInv_2 BeginInv_3 BeginInv_4 BeginInv_5 VotedInv_1 VotedInv_2 OutcomeChosen_all
  OutcomeInv_2.
Import ListNotations.
Open Scope Z_scope.

(* The whole invariant. *)
Definition Invariant {C : Constants} (st : State) : Prop := TypeOK_nodes st /\ TypeOK_net st /\
  TypeOK_votes st /\ LedgerInv_1 st /\ LedgerInv_2 st /\ LedgerInv_3 st /\ LedgerInv_4 st /\
  SlipInv_1 st /\ SlipInv_2 st /\ SlipInv_3 st /\ SlipInv_4 st /\ SlipInv_5 st /\ SlipInv_6 st /\
  PromiseInv_all st /\ BeginInv_1 st /\ BeginInv_2 st /\ BeginInv_3 st /\ BeginInv_4 st /\
  BeginInv_5 st /\ VotedInv_1 st /\ VotedInv_2 st /\ OutcomeChosen_all st /\ OutcomeInv_2 st.
