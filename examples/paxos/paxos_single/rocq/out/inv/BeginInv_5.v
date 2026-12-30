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

Definition BeginInv_5 {C : Constants} (st : State) : Prop :=
  forall m_to m_b m_d,
    net st (BeginBallot m_to m_b m_d) ->
    forall n_to n_b n_d, net st (BeginBallot n_to n_b n_d) -> n_b = m_b -> n_d = m_d.
