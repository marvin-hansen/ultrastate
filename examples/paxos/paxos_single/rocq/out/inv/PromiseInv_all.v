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

Definition PromiseInv_all {C : Constants} (st : State) : Prop :=
  forall m_to m_b m_pst m_vbal m_vdec,
    net st (LastVote m_to m_b m_pst m_vbal m_vdec) ->
    Promise st m_pst m_b m_vbal m_vdec.
