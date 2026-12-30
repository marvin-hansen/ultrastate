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

Definition LedgerInv_2 {C : Constants} (st : State) : Prop :=
  forall p, Priest p -> prevBal (nodes st p) <> NoBallot -> votes st p (prevBal (nodes st p), prevDec (nodes st p)).
