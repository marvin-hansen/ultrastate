(* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
 *
 * Licensed under the Apache License, Version 2.0 (the "License").
 * SPDX-License-Identifier: Apache-2.0
 *)
(* Every step keeps the invariant: there is none. *)
From Proof Require Import Spec Inv.

Lemma L_Invariant : forall C : Constants, Assumptions ->
  forall st st', Invariant st -> Next st st' -> Invariant st'.
Proof. intros C HA st st' HI [[t|c|c] [He _]]; contradiction. Qed.
