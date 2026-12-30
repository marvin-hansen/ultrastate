(* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
 *
 * Licensed under the Apache License, Version 2.0 (the "License").
 * SPDX-License-Identifier: Apache-2.0
 *)
From Stdlib Require Import ZArith Lia List Bool Setoid.
From UltraState Require Import Ranges Majority Update Finite Cluster Tactic.
From Proof Require Import Spec Terms Facts.
Import ListNotations.
Open Scope Z_scope.

Lemma Status_eqb_is : forall a b, decides (a = b) (Status_eqb a b).
Proof. decide_constructors. Qed.
Lemma Status_eqb_not : forall a b, Status_eqb a b = false -> a <> b.
Proof. intros a b H E. apply Status_eqb_is in E. congruence. Qed.
Lemma VoteSlot_eqb_is : forall a b, decides (a = b) (VoteSlot_eqb a b).
Proof. unfold VoteSlot_eqb. decide_fields ltac:(first [ apply Status_eqb_is | apply d_list ]). Qed.
Lemma VoteSlot_eqb_not : forall a b, VoteSlot_eqb a b = false -> a <> b.
Proof. intros a b H E. apply VoteSlot_eqb_is in E. congruence. Qed.
Ltac norm_spec :=
  match goal with
  | H : Bool.eqb _ _ = true |- _ => apply eqb_prop in H
  | H : Bool.eqb _ _ = false |- _ => apply eqb_false_iff in H
  | H : Status_eqb _ _ = true |- _ => apply Status_eqb_is in H
  | H : Status_eqb _ _ = false |- _ => apply Status_eqb_not in H
  | H : VoteSlot_eqb _ _ = true |- _ => apply VoteSlot_eqb_is in H
  | H : VoteSlot_eqb _ _ = false |- _ => apply VoteSlot_eqb_not in H
  | H : mkVoteSlot _ _ _ = mkVoteSlot _ _ _ |- _ => injection H as
  | H : mkNode _ _ _ _ _ _ _ _ _ _ _ = mkNode _ _ _ _ _ _ _ _ _ _ _ |- _ => injection H as
  | H : NextBallot _ _ = NextBallot _ _ |- _ => injection H as
  | H : LastVote _ _ _ _ _ = LastVote _ _ _ _ _ |- _ => injection H as
  | H : BeginBallot _ _ _ = BeginBallot _ _ _ |- _ => injection H as
  | H : Voted _ _ _ = Voted _ _ _ |- _ => injection H as
  | H : Success _ _ = Success _ _ |- _ => injection H as
  | m : Message |- _ => destruct m
  | x : Status |- _ => destruct x
  end.
Ltac norm := repeat first [ norm_core | norm_spec ]; subst.
(* The same without cases: a domain with a sentinel is a disjunction, and each would
   double the goals; lia reads them as they are. *)
Ltac norm_whole := repeat first [ norm_flat | norm_spec ]; subst.
Ltac is_set R := match R with net _ => idtac | votes _ _ => idtac end.
Ltac is_fact T := match T with net _ _ => idtac | votes _ _ _ => idtac end.
Ltac is_unary R := first [ is_set R | match R with Member _ => idtac end ].
Ltac sat_facts := first [ sat_core | sat_subset | facts_known | sat_arity is_fact | sat_mp ].
Ltac saturate := repeat first [ sat_unary is_unary | sat_facts ].
(* Once the domains are unfolded: see sat_member. *)
Ltac saturate_again := repeat first [ sat_unary is_set | sat_member | sat_facts ].
Ltac next_state :=
  repeat match goal with
  | H : forall q1, nodes ?s q1 = _ |- context [nodes ?s ?x1] => rewrite (H x1)
  | H : forall q1, nodes ?s q1 = _, G : context [nodes ?s ?x1] |- _ => rewrite (H x1) in G
  | H : nodes ?s ?x1 = _ |- context [nodes ?s ?x1] => rewrite H
  | H : nodes ?s ?x1 = _, G : context [nodes ?s ?x1] |- _ => rewrite H in G
  | H : forall y, net ?s y <-> _, G : net ?s _ |- _ => apply H in G
  | H : forall y, net ?s y <-> _ |- net ?s _ => apply H
  | H : forall y, net ?s y <-> _ |- context [net ?s _] =>
      first [ rewrite !H | setoid_rewrite H ]
  | H : forall y, ~ net ?s y, G : net ?s ?y |- _ => destruct (H y G)
  | H : forall q1 y, votes ?s q1 y <-> _, G : votes ?s _ _ |- _ => apply H in G
  | H : forall q1 y, votes ?s q1 y <-> _ |- votes ?s _ _ => apply H
  | H : forall q1 y, votes ?s q1 y <-> _ |- context [votes ?s _ _] =>
      first [ rewrite !H | setoid_rewrite H ]
  | H : forall q1 y, _ -> ~ votes ?s q1 y, G : votes ?s ?x1 ?y |- _ => exfalso; refine (H x1 y _ G); close
  end.
Ltac cases :=
  try match goal with H : Buggy = false |- _ => rewrite H in * end;
  repeat progress (goal_apart; norm; frame; next_state;
     unfold maxBal, Promise, VotedFor, InitNode, Step, HasBal, Senders, Send, Quiet, Blank, NoVote,
  NoBallot, NoDecree, upd, of_message, to_of in *;
     simpl in *; split_ifs; norm).
Ltac discharge :=
  repeat match goal with
  | H : ?A -> ?B |- _ =>
      let HA := fresh in assert (HA : A) by (first [ assumption | unfold Member in *; close ]);
      specialize (H HA)
  end.
Ltac finish :=
  unfold MessageOK, NodeOK, VoteSlotOK, NoDecree, NoBallot in *;
  repeat progress (goal_apart; norm_whole; simpl in *; split_ifs);
  try solve [ assumption | contradiction | congruence | lia ];
  saturate_again; norm_whole; simpl in *; norm_whole; discharge; norm_whole;
  first [ facts_close
        | witness crush
        | match goal with |- _ \/ _ => first [ left; solve [ assumption | close ] | right; finish ] end
        | unfold Member in *; simpl in *; close ]
with crush :=
  cases; try solve [ contradiction | congruence | discriminate ];
  saturate; norm; next_state; saturate; norm;
  try solve [ assumption | contradiction | congruence ]; finish.
(* What the protocol's facts say of the step, before it is unfolded. *)
Ltac begin_step := facts_first; unfold Assumptions, Moves in *.
