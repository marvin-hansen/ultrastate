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

Definition LedgerInv_3 {C : Constants} (st : State) : Prop :=
  forall p, Priest p -> forall vt_1 vt_2, votes st p (vt_1, vt_2) -> vt_1 <= prevBal (nodes st p).
