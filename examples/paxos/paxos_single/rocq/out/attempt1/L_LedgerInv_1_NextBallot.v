(* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
 *
 * Licensed under the Apache License, Version 2.0 (the "License").
 * SPDX-License-Identifier: Apache-2.0
 *)
From Stdlib Require Import ZArith Lia List Bool Setoid.
From UltraState Require Import Ranges Majority Update Finite Cluster Tactic.
From Proof Require Import Spec Terms Crush TypeOK_nodes TypeOK_net TypeOK_votes LedgerInv_1.
Import ListNotations.
Open Scope Z_scope.

Lemma L_LedgerInv_1_NextBallot : forall C : Constants, Assumptions -> forall st st' p a2,
  TypeOK_nodes st -> TypeOK_net st -> TypeOK_votes st -> LedgerInv_1 st ->
  Priest p -> net st (NextBallot p a2) -> Moves p (EvNextBallot p a2) st st' -> LedgerInv_1 st'.
Proof.
  intros. begin_step.
  unfold TypeOK_nodes, TypeOK_net, TypeOK_votes, LedgerInv_1 in *.
  crush.
Qed.
