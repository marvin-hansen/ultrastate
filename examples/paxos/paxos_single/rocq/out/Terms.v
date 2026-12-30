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
  (forall q x,
      votes st' q x <->
        (if negb (prevBal (node r) =? prevBal (nodes st p))
          then if q =? p then votes st q x \/ x = (prevBal (node r), prevDec (node r)) else votes st q x
          else votes st q x)).
Lemma take_moves : forall p e st st', Take p e st st' -> Moves p e st st'.
Proof. intros p e st st' [_ H]. exact H. Qed.

(* SynodInvariant *)
Definition Promise (st : State) (q : Z) (b : Z) (vb : Z) (vd : Z) : Prop :=
  b <= nextBal (nodes st q) /\
  vb < b /\
  (vb <> NoBallot -> votes st q (vb, vd)) /\
  (forall vt_1 vt_2, votes st q (vt_1, vt_2) -> vt_1 < b -> vt_1 <= vb).
(* SynodCluster *)
Definition maxBal (st : State) : Z -> Z := fun p => nextBal (nodes st p).
(* Voting *)
Definition DidNotVoteAt (st : State) (a : Z) (b : Z) : Prop := forall v, 0 <= v <= MaxDecree -> ~ VotedFor st a b v.
(* SynodInvariant *)
Definition Safe (st : State) (b : Z) (d : Z) : Prop :=
  exists Q,
    SubsetOf (members N) Q /\
    majb N Q = true /\
    (forall a, Priest a -> Q a = true -> b <= maxBal st a) /\
    (exists c,
        -1 <= c <= b - 1 /\
        (c <> -1 -> exists a0, Priest a0 /\ Q a0 = true /\ VotedFor st a0 c d) /\
        (forall d0, c + 1 <= d0 <= b - 1 -> forall a1, Priest a1 -> Q a1 = true -> DidNotVoteAt st a1 d0)).
End Terms.
Arguments DidNotVoteAt : simpl never.
Arguments Safe : simpl never.
