(* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
 *
 * Licensed under the Apache License, Version 2.0 (the "License").
 * SPDX-License-Identifier: Apache-2.0
 *)
From Stdlib Require Import ZArith Lia List Bool Setoid.
From UltraState Require Import Ranges Majority Update Finite Cluster Tactic.
From Proof Require Import Spec Terms Crush OutcomeInv_2.
Import ListNotations.
Open Scope Z_scope.

Lemma I_OutcomeInv_2 : forall C : Constants, Assumptions -> forall st, Init st -> OutcomeInv_2 st.
Proof. intros. unfold Assumptions, Init, OutcomeInv_2 in *. crush. Qed.
