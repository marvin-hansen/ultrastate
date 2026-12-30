(* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
 *
 * Licensed under the Apache License, Version 2.0 (the "License").
 * SPDX-License-Identifier: Apache-2.0
 *)
From Stdlib Require Import ZArith Lia List Bool Setoid.
From UltraState Require Import Ranges Majority Update Finite Cluster Tactic.
From Proof Require Import Spec Terms Crush SlipInv_4.
Import ListNotations.
Open Scope Z_scope.

Lemma I_SlipInv_4 : forall C : Constants, Assumptions -> forall st, Init st -> SlipInv_4 st.
Proof. intros. unfold Assumptions, Init, SlipInv_4 in *. crush. Qed.
