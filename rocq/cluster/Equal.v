(* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
 *
 * Licensed under the Apache License, Version 2.0 (the "License").
 * SPDX-License-Identifier: Apache-2.0
 *)
(* What the lemmas about the equality of nodes are proved with: NodeEq is an equivalence, and Step
   gives equal nodes and the same messages on equal nodes. Nothing here names a specification. *)
From Stdlib Require Import ZArith Lia List Bool.
From UltraState Require Import Ranges Majority Update Finite Sequences Tables Cluster Tactic.
From UltraStep Require Import Step.
Import ListNotations.
Open Scope Z_scope.

(* A proposition that a Boolean decides holds or does not. *)
Lemma decides_dec : forall P b, decides P b -> P \/ ~ P.
Proof. intros P b H. destruct b; [left; apply H; reflexivity | right; intros K; apply H in K; discriminate]. Qed.

(* Whether every element of a list satisfies a predicate that is decided at each point. *)
Lemma all_in_dec : forall {A} (P : A -> Prop), (forall a, P a \/ ~ P a) ->
  forall l, (forall a, In a l -> P a) \/ ~ (forall a, In a l -> P a).
Proof.
  intros A P D l. induction l as [|x l IH].
  - left. intros a [].
  - destruct (D x) as [Hx|Hx].
    + destruct IH as [IH|IH].
      * left. intros a [<-|Ha]; auto.
      * right. intros H. apply IH. intros a Ha. apply H. right. exact Ha.
    + right. intros H. apply Hx, H. left. reflexivity.
Qed.

(* The elements of a list are decided where the equality of two is. *)
Lemma in_list_dec : forall {A} (eqb : A -> A -> bool), (forall a b, decides (a = b) (eqb a b)) ->
  forall (l : list A) a, In a l \/ ~ In a l.
Proof. intros A eqb H l a. exact (decides_dec _ _ (d_in eqb H a l)). Qed.

(* A function agrees with itself at each point of a list. *)
Lemma all_eqb_refl : forall (f : Z -> Z) (l : list Z), forallb (fun x => f x =? f x) l = true.
Proof. intros f l. apply forallb_forall. intros x _. apply Z.eqb_refl. Qed.

(* NodeEq_refl, NodeEq_sym and NodeEq_trans, after the intros of the nodes and the unfolding of
   NodeEq. *)
Ltac eq_refl_script := intros; conjuncts; intros; reflexivity.
Ltac eq_sym_script :=
  intros; repeat match goal with H : _ /\ _ |- _ => destruct H end; conjuncts; intros; symmetry; auto.
Ltac eq_trans_script :=
  intros; repeat match goal with H : _ /\ _ |- _ => destruct H end; conjuncts; intros;
  first [ congruence
        | match goal with H : forall x, _ -> ?f ?a x = _ |- ?f ?a ?y = _ => rewrite H by assumption; auto end
        | match goal with
          | H : forall x, _ -> forall y, _ -> ?f ?a x y = _ |- ?f ?a ?u ?v = _ => rewrite H by assumption; auto
          end ].

(* As equalize of Step.v, for a goal that holds the guard of both nodes: a guard of t that was split
   before the same guard of s is rewritten by the case it is in. *)
Ltac equalize_both s t dom :=
  repeat match goal with
  | |- context [if ?c then _ else _] =>
      match eval pattern s in c with
      | ?F _ => let c' := eval cbv beta in (F t) in
          first [ constr_eq c c'; destruct c eqn:?
                | let E := fresh "E" in assert (E : c = c') by (ext_eq dom); rewrite E; clear E;
                  first [ match goal with K : c' = _ |- _ => rewrite K end | destruct c' eqn:? ] ]
      end
  end.

(* Step_NodeEq of an arm, after the intros and the unfolding of the specification's names and of
   NodeEq: the guards of the two nodes are made equal and split, then each field and the messages
   are equal. s and t are the nodes; dom proves that an index is in a function's domain. *)
Ltac node_eq_script s t dom :=
  repeat match goal with H : _ /\ _ |- _ => destruct H end;
  cbn; equalize_both s t dom; cbn; conjuncts; intros;
  first [ reflexivity | assumption | solve [ auto ] | ext_eq dom ].
