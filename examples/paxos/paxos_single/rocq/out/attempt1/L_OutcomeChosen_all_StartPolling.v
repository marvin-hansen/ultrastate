(* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
 *
 * Licensed under the Apache License, Version 2.0 (the "License").
 * SPDX-License-Identifier: Apache-2.0
 *)
From Stdlib Require Import ZArith Lia List Bool Setoid.
From UltraState Require Import Ranges Majority Update Finite Cluster Tactic.
From Proof Require Import Spec Terms Crush TypeOK_nodes TypeOK_net TypeOK_votes OutcomeChosen_all.
Import ListNotations.
Open Scope Z_scope.

Lemma L_OutcomeChosen_all_StartPolling : forall C : Constants, Assumptions -> forall st st' p a1 a2,
  TypeOK_nodes st -> TypeOK_net st -> TypeOK_votes st -> OutcomeChosen_all st ->
  Priest p -> SubsetOf (members N) a1 /\ 0 <= a2 <= MaxDecree -> Moves p (StartPolling a1 a2) st st' -> OutcomeChosen_all st'.
Proof.
  intros. begin_step.
  unfold TypeOK_nodes, TypeOK_net, TypeOK_votes, OutcomeChosen_all in *.
  crush.
Qed.
