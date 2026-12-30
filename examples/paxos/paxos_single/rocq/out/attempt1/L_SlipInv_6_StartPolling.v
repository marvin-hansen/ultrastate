(* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
 *
 * Licensed under the Apache License, Version 2.0 (the "License").
 * SPDX-License-Identifier: Apache-2.0
 *)
From Stdlib Require Import ZArith Lia List Bool Setoid.
From UltraState Require Import Ranges Majority Update Finite Cluster Tactic.
From Proof Require Import Spec Terms Crush TypeOK_nodes TypeOK_net TypeOK_votes SlipInv_6.
Import ListNotations.
Open Scope Z_scope.

Lemma L_SlipInv_6_StartPolling : forall C : Constants, Assumptions -> forall st st' p a1 a2,
  TypeOK_nodes st -> TypeOK_net st -> TypeOK_votes st -> SlipInv_6 st ->
  Priest p -> SubsetOf (members N) a1 /\ 0 <= a2 <= MaxDecree -> Moves p (StartPolling a1 a2) st st' -> SlipInv_6 st'.
Proof.
  intros. begin_step.
  unfold TypeOK_nodes, TypeOK_net, TypeOK_votes, SlipInv_6 in *.
  crush.
Qed.
