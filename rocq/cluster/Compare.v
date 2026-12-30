(* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
 *
 * Licensed under the Apache License, Version 2.0 (the "License").
 * SPDX-License-Identifier: Apache-2.0
 *)
(* What the states that an exploration kept are compared with: the successors that the cluster gave
   of each state against those that a function computes, as sets, the truth values of the
   properties, and the count of the states and of their successors. Nothing here names a
   specification. *)
From Stdlib Require Import ZArith Lia List Bool.
Import ListNotations.
Open Scope Z_scope.

(* forallb and existsb that stop at the first element that decides. *)
Fixpoint every {A : Type} (f : A -> bool) (l : list A) : bool :=
  match l with [] => true | a :: l => if f a then every f l else false end.
Fixpoint some {A : Type} (f : A -> bool) (l : list A) : bool :=
  match l with [] => false | a :: l => if f a then true else some f l end.

Lemma every_in : forall {A} (f : A -> bool) l, every f l = true <-> forall a, In a l -> f a = true.
Proof.
  intros A f l. induction l as [|x l IH]; simpl.
  - split; [intros _ a [] | reflexivity].
  - destruct (f x) eqn:E.
    + rewrite IH. split; [intros H a [<-|Ha]; auto | intros H a Ha; apply H; right; exact Ha].
    + split; [discriminate | intros H; rewrite <- E; apply H; left; reflexivity].
Qed.
Lemma some_in : forall {A} (f : A -> bool) l, some f l = true <-> exists a, In a l /\ f a = true.
Proof.
  intros A f l. induction l as [|x l IH]; simpl.
  - split; [discriminate | intros [a [[] _]]].
  - destruct (f x) eqn:E.
    + split; [intros _; exists x; auto | reflexivity].
    + rewrite IH. split; [intros [a [Ha Hf]]; exists a; auto|].
      intros [a [[<-|Ha] Hf]]; [congruence | exists a; auto].
Qed.

(* Two lists hold elements that eq accepts, place by place. *)
Fixpoint in_order {A : Type} (eq : A -> A -> bool) (k l : list A) : bool :=
  match k, l with
  | [], [] => true
  | a :: k, b :: l => if eq a b then in_order eq k l else false
  | _, _ => false
  end.
(* Each element of k has one in l that eq accepts. *)
Definition within {A : Type} (eq : A -> A -> bool) (k l : list A) : bool := every (fun a => some (eq a) l) k.
(* Two lists hold the same elements, as eq tells them apart: place by place, or each within the other. *)
Definition alike {A : Type} (eq : A -> A -> bool) (k l : list A) : bool :=
  if in_order eq k l then true else if within eq k l then within eq l k else false.

Lemma in_order_within : forall {A} (eq : A -> A -> bool) (R : A -> A -> Prop),
  (forall a b, eq a b = true -> R a b) ->
  forall k l, in_order eq k l = true ->
    (forall a, In a k -> exists b, In b l /\ R a b) /\ (forall b, In b l -> exists a, In a k /\ R a b).
Proof.
  intros A eq R He k. induction k as [|x k IH]; intros [|y l] H; simpl in H; try discriminate.
  - split; intros a [].
  - destruct (eq x y) eqn:E; [|discriminate]. destruct (IH l H) as [H1 H2]. split.
    + intros a [<-|Ha]; [exists y; simpl; auto|]. destruct (H1 a Ha) as [b [Hb Hr]]. exists b. simpl. auto.
    + intros b [<-|Hb]; [exists x; simpl; auto|]. destruct (H2 b Hb) as [a [Ha Hr]]. exists a. simpl. auto.
Qed.
Lemma within_in : forall {A} (eq : A -> A -> bool) k l,
  within eq k l = true <-> forall a, In a k -> exists b, In b l /\ eq a b = true.
Proof.
  intros A eq k l. unfold within. rewrite every_in.
  split; intros H a Ha; [apply some_in, H, Ha | apply some_in, H, Ha].
Qed.
(* What alike says, for a relation R that eq decides one way and that is symmetric. *)
Lemma alike_in : forall {A} (eq : A -> A -> bool) (R : A -> A -> Prop),
  (forall a b, eq a b = true -> R a b) -> (forall a b, R a b -> R b a) ->
  forall k l, alike eq k l = true ->
    (forall a, In a k -> exists b, In b l /\ R a b) /\ (forall b, In b l -> exists a, In a k /\ R a b).
Proof.
  intros A eq R He Hs k l H. unfold alike in H.
  destruct (in_order eq k l) eqn:E; [exact (in_order_within eq R He k l E)|].
  destruct (within eq k l) eqn:E1; [|discriminate]. split.
  - intros a Ha. destruct (proj1 (within_in eq k l) E1 a Ha) as [b [Hb Hr]]. exists b. auto.
  - intros b Hb. destruct (proj1 (within_in eq l k) H b Hb) as [a [Ha Hr]]. exists a. auto.
Qed.
(* Where eq decides the equality of two elements, alike lists hold the same elements. *)
Lemma alike_same : forall {A} (eq : A -> A -> bool), (forall a b, eq a b = true -> a = b) ->
  forall k l, alike eq k l = true -> forall a, In a k <-> In a l.
Proof.
  intros A eq He k l H. destruct (alike_in eq (@Logic.eq A) He (@eq_sym A) k l H) as [H1 H2].
  intros a. split; intros Ha.
  - destruct (H1 a Ha) as [b [Hb ->]]. exact Hb.
  - destruct (H2 a Ha) as [b [Hb <-]]. exact Hb.
Qed.

(* The truth values of the properties in a state, in the order of the properties. *)
Inductive Truths := Told | Truth (b : bool) (rest : Truths).
(* The place, from k on, of the first value that the one list holds and the other does not. *)
Fixpoint truth_differs (s t : Truths) (k : Z) : option Z :=
  match s, t with
  | Told, Told => None
  | Truth a s, Truth b t => if Bool.eqb a b then truth_differs s t (k + 1) else Some k
  | _, _ => Some k
  end.
Lemma truth_differs_none : forall s t k, truth_differs s t k = None -> s = t.
Proof.
  induction s as [|a s IH]; intros [|b t] k H; simpl in H; try discriminate; [reflexivity|].
  destruct (Bool.eqb a b) eqn:E; [|discriminate]. apply eqb_prop in E. rewrite E, (IH t _ H). reflexivity.
Qed.

(* What differs in a state: its text lies outside a domain; the decision that must hold of each kept
   state is false; a property returned another truth value; a written successor is none that Rocq
   computes; a successor that Rocq computes is not written. A number is a place from 0 on. *)
Inductive Part := Outside | NotStill | Property (place : Z) | Extra (successor : Z) | Missing (successor : Z).
(* The states agree, how many they are and how many successors Rocq computed of them, one for each
   step; or the place of the first state that differs. *)
Inductive Verdict := Agree (states steps : Z) | Differs (state : Z) (part : Part).

Section Compare.
(* The text of a state, a state, and what a file writes for the successors of one state. *)
Context {W X D : Type}.
(* The state that a text stands for, and the decision of the domains on the text. *)
Variables (read : W -> X) (inside : W -> bool).
(* The equality of two states, the successors that Rocq computes, the successors that d writes for
   a state, the decision that must hold of each kept state, and the truth values of the properties. *)
Variables (same : X -> X -> bool) (next : X -> list X) (after : X -> D -> list X).
Variables (still : X -> bool) (truths : X -> Truths).

(* The states of one definition of a file: the text of a state, its successors, its truth values. *)
Inductive Cases := Done | Case (w : W) (written : D) (told : Truths) (rest : Cases).

(* The place, from n on, of the first element of k that has none in l. *)
Fixpoint first_without (k l : list X) (n : Z) : option Z :=
  match k with
  | [] => None
  | a :: k => if some (same a) l then first_without k l (n + 1) else Some n
  end.
Lemma first_without_none : forall k l n, first_without k l n = None -> within same k l = true.
Proof.
  induction k as [|a k IH]; intros l n H; [reflexivity|]. simpl in H. unfold within. simpl.
  destruct (some (same a) l); [exact (IH l _ H) | discriminate].
Qed.

(* The number of the successors that Rocq computes of x. *)
Definition steps_of (x : X) : Z := Z.of_nat (length (next x)).

(* The state of the text w with the successors and the truth values written for it: the number of
   the successors that Rocq computes of it, or what differs. *)
Definition checked (w : W) (d : D) (t : Truths) : Z + Part :=
  if inside w then
    let x := read w in
    if still x then
      match truth_differs (truths x) t 0 with
      | Some k => inr (Property k)
      | None =>
        let computed := next x in
        let written := after x d in
        let steps := Z.of_nat (length computed) in
        if in_order same computed written then inl steps
        else match first_without written computed 0 with
             | Some k => inr (Extra k)
             | None =>
               match first_without computed written 0 with Some k => inr (Missing k) | None => inl steps end
             end
      end
    else inr NotStill
  else inr Outside.

(* The verdict of the cases of l after n states that agree and s successors of them. *)
Fixpoint compare_cases (l : Cases) (n s : Z) : Verdict :=
  match l with
  | Done => Agree n s
  | Case w d t rest =>
    match checked w d t with
    | inl steps => compare_cases rest (n + 1) (s + steps)
    | inr part => Differs n part
    end
  end.
Fixpoint compare_from (ls : list Cases) (n s : Z) : Verdict :=
  match ls with
  | [] => Agree n s
  | l :: ls => match compare_cases l n s with Agree m r => compare_from ls m r | verdict => verdict end
  end.
(* The verdict of a file: every state agrees, their number and the number of their successors; or
   the first state that differs. *)
Definition compare (ls : list Cases) : Verdict := compare_from ls 0 0.

(* The cases as a list, and the successors that Rocq computes of their states. *)
Fixpoint listed (l : Cases) : list (W * D * Truths) :=
  match l with Done => [] | Case w d t rest => (w, d, t) :: listed rest end.
Fixpoint steps (cs : list (W * D * Truths)) : Z :=
  match cs with [] => 0 | (w, _, _) :: cs => steps_of (read w) + steps cs end.
Lemma steps_app : forall cs ds, steps (cs ++ ds) = steps cs + steps ds.
Proof. induction cs as [|[[w d] t] cs IH]; intros ds; simpl; [reflexivity | rewrite IH; lia]. Qed.

(* What a state that agrees says under a relation R of states: its text lies inside the domains,
   the decision holds, the truth values are the written ones, and the computed and the written
   successors are the same up to R. *)
Definition Agrees (R : X -> X -> Prop) (c : W * D * Truths) : Prop :=
  let '(w, d, t) := c in
  let x := read w in
  inside w = true /\ still x = true /\ truths x = t /\
  (forall y, In y (next x) -> exists z, In z (after x d) /\ R y z) /\
  (forall z, In z (after x d) -> exists y, In y (next x) /\ R y z).

Section Meaning.
Variable R : X -> X -> Prop.
Hypothesis same_R : forall a b, same a b = true -> R a b.
Hypothesis R_sym : forall a b, R a b -> R b a.

Lemma checked_agrees : forall w d t k, checked w d t = inl k -> k = steps_of (read w) /\ Agrees R (w, d, t).
Proof.
  intros w d t k H. unfold checked in H. cbv zeta in H. unfold Agrees, steps_of. cbv zeta.
  destruct (inside w); [|discriminate]. generalize dependent (read w). intros x H.
  destruct (still x); [|discriminate].
  destruct (truth_differs (truths x) t 0) eqn:T; [discriminate|]. apply truth_differs_none in T.
  destruct (in_order same (next x) (after x d)) eqn:O.
  - injection H as <-. split; [reflexivity|]. split; [reflexivity|]. split; [reflexivity|]. split; [exact T|].
    exact (in_order_within same R same_R _ _ O).
  - destruct (first_without (after x d) (next x) 0) eqn:W1; [discriminate|].
    destruct (first_without (next x) (after x d) 0) eqn:W2; [discriminate|].
    injection H as <-. apply first_without_none in W1, W2.
    split; [reflexivity|]. split; [reflexivity|]. split; [reflexivity|]. split; [exact T|]. split.
    + intros y Hy. destruct (proj1 (within_in same _ _) W2 y Hy) as [z [Hz Hr]]. exists z. auto.
    + intros z Hz. destruct (proj1 (within_in same _ _) W1 z Hz) as [y [Hy Hr]]. exists y. auto.
Qed.

Lemma compare_cases_agree : forall l n s m r, compare_cases l n s = Agree m r ->
  m = n + Z.of_nat (length (listed l)) /\ r = s + steps (listed l) /\ Forall (Agrees R) (listed l).
Proof.
  induction l as [|x d t rest IH]; intros n s m r H; simpl in H.
  - injection H as <- <-. simpl. split; [lia|]. split; [lia | constructor].
  - destruct (checked x d t) as [k|] eqn:E; [|discriminate].
    destruct (checked_agrees x d t k E) as [-> HA]. destruct (IH _ _ _ _ H) as [-> [-> HF]].
    split; [cbn [listed length]; lia|]. split; [cbn [listed steps]; lia | constructor; assumption].
Qed.

(* Where a file's verdict is Agree n s, the file holds n states, Rocq computes s successors of them,
   and each state agrees. *)
Theorem compare_agree : forall ls n s, compare ls = Agree n s ->
  n = Z.of_nat (length (flat_map listed ls)) /\ s = steps (flat_map listed ls) /\
  Forall (Agrees R) (flat_map listed ls).
Proof.
  intros ls n s. unfold compare.
  rewrite <- (Z.add_0_l (Z.of_nat _)), <- (Z.add_0_l (steps _)).
  generalize 0 at 1 3. generalize 0. induction ls as [|l ls IH]; intros j k H; simpl in H.
  - injection H as <- <-. simpl. split; [lia|]. split; [lia | constructor].
  - destruct (compare_cases l k j) as [m r|] eqn:E; [|discriminate].
    destruct (compare_cases_agree l k j m r E) as [-> [-> HF]]. destruct (IH _ _ H) as [-> [-> HG]].
    simpl. rewrite length_app, steps_app, Forall_app. split; [lia|]. split; [lia | split; assumption].
Qed.
End Meaning.

End Compare.

Arguments Done {W D}.
Arguments Case {W D} w written told rest.

(* Closes a goal `t = v` by one computation of t: the kernel computes t when it checks the proof,
   which the tactic hands it as a lemma of its own, and the lemma's Qed computes nothing. Where t
   does not compute to v, a second computation names what it computes to. *)
Ltac computed_once :=
  lazymatch goal with
  | |- ?t = ?v =>
      tryif abstract (vm_cast_no_check (@eq_refl _ v)) then idtac
      else (let w := eval vm_compute in t in fail "Rocq computes" w)
  end.
