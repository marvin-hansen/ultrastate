(* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
 *
 * Licensed under the Apache License, Version 2.0 (the "License").
 * SPDX-License-Identifier: Apache-2.0
 *)
From Stdlib Require Import ZArith Lia List Bool Setoid.
From UltraState Require Import Ranges Majority Update Finite Cluster Tactic.
From Proof Require Import Spec Terms Crush TypeOK_nodes TypeOK_net TypeOK_begun TypeOK_held
  EndsWithItsTerm_1.
Import ListNotations.
Open Scope Z_scope.

Lemma L_EndsWithItsTerm_1_TimeoutNow : forall C : Constants, Assumptions -> forall st st' p a2,
  TypeOK_nodes st -> TypeOK_net st -> TypeOK_begun st -> TypeOK_held st -> EndsWithItsTerm_1 st ->
  Server p -> net st (TimeoutNow p a2) -> Moves p (EvTimeoutNow p a2) st st' -> EndsWithItsTerm_1 st'.
Proof.
  intros. begin_step.
  unfold TypeOK_nodes, TypeOK_net, TypeOK_begun, TypeOK_held, EndsWithItsTerm_1 in *.
  crush.
Qed.
