(* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
 *
 * Licensed under the Apache License, Version 2.0 (the "License").
 * SPDX-License-Identifier: Apache-2.0
 *)
From Stdlib Require Import ZArith Lia List Bool Setoid.
From UltraState Require Import Ranges Majority Update Finite Cluster Tactic.
From Proof Require Import Spec Terms.
Import ListNotations.
Open Scope Z_scope.

Definition SlipInv_2 {C : Constants} (st : State) : Prop :=
  forall p,
    Priest p ->
    status (nodes st p) <> Idle ->
    forall q,
      Priest q ->
      got (prevVotes (nodes st p) q) = true ->
      Promise st q (lastTried (nodes st p)) (bal (prevVotes (nodes st p) q)) (dec (prevVotes (nodes st p) q)).
