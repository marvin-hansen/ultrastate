(* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
 *
 * Licensed under the Apache License, Version 2.0 (the "License").
 * SPDX-License-Identifier: Apache-2.0
 *)
From Stdlib Require Import ZArith Lia List Bool Setoid.
From UltraState Require Import Ranges Majority Update Finite Cluster Tactic.
From Proof Require Import Spec Terms Crush LedgerInv_4.
Import ListNotations.
Open Scope Z_scope.

Lemma I_LedgerInv_4 : forall C : Constants, Assumptions -> forall st, Init st -> LedgerInv_4 st.
Proof. intros. unfold Assumptions, Init, LedgerInv_4 in *. crush. Qed.
