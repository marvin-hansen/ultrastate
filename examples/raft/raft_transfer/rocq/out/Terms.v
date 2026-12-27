(* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
 *
 * Licensed under the Apache License, Version 2.0 (the "License").
 * SPDX-License-Identifier: Apache-2.0
 *)
From Stdlib Require Import ZArith Lia List Bool Setoid.
From UltraState Require Import Ranges Majority Update Finite Cluster Tactic.
From Proof Require Import Spec.
Import ListNotations.
Open Scope Z_scope.

Section Terms.
Context {C : Constants}.
(* A step without its guard, which no lemma needs. *)
Definition Moves (p : Z) (e : Event) (st st' : State) : Prop :=
  let r := Step (nodes st p) e in
  (forall q, nodes st' q = upd (nodes st) p (node r) q) /\
  (forall m, net st' m <-> net st m \/ In m (out r)) /\
  (forall x,
      begun st' x <->
        match e with
        | Transfer _ =>
          if negb (target (node r) =? target (nodes st p))
          then begun st x \/ x = (term (node r), p, target (node r))
          else begun st x
        | _ => begun st x
        end) /\
  (forall x,
      held st' x <->
        match e with
        | Holds e_server =>
          if e_server =? target (nodes st p) then held st x \/ x = (term (nodes st p), e_server) else held st x
        | _ => held st x
        end).
Lemma take_moves : forall p e st st', Take p e st st' -> Moves p e st st'.
Proof. intros p e st st' [_ H]. exact H. Qed.
End Terms.
