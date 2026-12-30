(* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
 *
 * Licensed under the Apache License, Version 2.0 (the "License").
 * SPDX-License-Identifier: Apache-2.0
 *)
From Stdlib Require Import ZArith Lia List Bool Setoid.
From UltraState Require Import Ranges Majority Update Finite Cluster Tactic.
From Proof Require Import Spec Terms Crush TypeOK_nodes TypeOK_net TypeOK_votes OutcomeInv_2.
Import ListNotations.
Open Scope Z_scope.

Lemma L_OutcomeInv_2_LastVote : forall C : Constants, Assumptions -> forall st st' p a2 a3 a4 a5,
  TypeOK_nodes st -> TypeOK_net st -> TypeOK_votes st -> OutcomeInv_2 st ->
  Priest p -> net st (LastVote p a2 a3 a4 a5) -> Moves p (EvLastVote p a2 a3 a4 a5) st st' -> OutcomeInv_2 st'.
Proof.
  intros. begin_step.
  unfold TypeOK_nodes, TypeOK_net, TypeOK_votes, OutcomeInv_2 in *.
  crush.
Qed.
