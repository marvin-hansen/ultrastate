(* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
 *
 * Licensed under the Apache License, Version 2.0 (the "License").
 * SPDX-License-Identifier: Apache-2.0
 *)
(* What the lemmas about Step need beside the shared library: when two nodes give one result, and a
   script for each kind of lemma. Nothing here names a specification. A lemma file unfolds the names
   of its specification first, then calls the script of its kind. *)
From Stdlib Require Import ZArith Lia List Bool.
From UltraState Require Import Ranges Majority Update Finite Sequences Tables Tactic.
Import ListNotations.
Open Scope Z_scope.

(* One value of a field in two nodes before a step (a, b) and after it (a', b'): the step kept
   each node's own value, or gave both the same. *)
Definition kept_or_same {A : Type} (a a' b b' : A) : Prop := (a' = a /\ b' = b) \/ a' = b'.

(* A library function gives the same value for two functions that agree on the list it reads. *)
Lemma find_ext_in : forall {A} (f g : A -> bool) l, (forall a, In a l -> f a = g a) -> find f l = find g l.
Proof.
  induction l as [|x l IH]; intros H; [reflexivity|]. simpl.
  rewrite (H x (or_introl eq_refl)). destruct (g x); [reflexivity|]. apply IH. intros a Ha. apply H. right. exact Ha.
Qed.
Lemma choose_ext_in : forall l P Q, (forall x, In x l -> P x = Q x) -> choose l P = choose l Q.
Proof. intros l P Q H. unfold choose. rewrite (find_ext_in P Q l H). reflexivity. Qed.
Lemma existsb_ext_in : forall {A} (f g : A -> bool) l, (forall a, In a l -> f a = g a) -> existsb f l = existsb g l.
Proof.
  induction l as [|x l IH]; intros H; [reflexivity|]. simpl.
  rewrite (H x (or_introl eq_refl)). f_equal. apply IH. intros a Ha. apply H. right. exact Ha.
Qed.
Lemma forallb_ext_in : forall {A} (f g : A -> bool) l, (forall a, In a l -> f a = g a) -> forallb f l = forallb g l.
Proof.
  induction l as [|x l IH]; intros H; [reflexivity|]. simpl.
  rewrite (H x (or_introl eq_refl)). f_equal. apply IH. intros a Ha. apply H. right. exact Ha.
Qed.
Lemma card_ext_in : forall n f g, (forall x, In x (members n) -> f x = g x) -> card n f = card n g.
Proof. intros n f g H. unfold card. rewrite (filter_ext_in f g (members n) H). reflexivity. Qed.
Lemma majb_ext_in : forall n f g, (forall x, In x (members n) -> f x = g x) -> majb n f = majb n g.
Proof. intros n f g H. unfold majb. rewrite (card_ext_in n f g H). reflexivity. Qed.
Lemma subsetb_ext_in : forall n a a' b b', (forall x, In x (members n) -> a x = a' x) ->
  (forall x, In x (members n) -> b x = b' x) -> subsetb n a b = subsetb n a' b'.
Proof.
  intros n a a' b b' Ha Hb. unfold subsetb. apply forallb_ext_in. intros x Hx. rewrite (Ha x Hx), (Hb x Hx). reflexivity.
Qed.

Lemma tabulate_ext_in : forall {A} a b (f g : Z -> A), (forall x, In x (zr a b) -> f x = g x) ->
  tabulate a b f = tabulate a b g.
Proof. intros A a b f g H. unfold tabulate. apply map_ext_in. exact H. Qed.
Lemma flat_map_ext_in : forall {A B} (f g : A -> list B) l, (forall a, In a l -> f a = g a) ->
  flat_map f l = flat_map g l.
Proof.
  induction l as [|x l IH]; intros H; [reflexivity|]. simpl.
  rewrite (H x (or_introl eq_refl)). f_equal. apply IH. intros a Ha. apply H. right. exact Ha.
Qed.

(* Where a CHOOSE lies: in its range, or 0 when nothing satisfies it. *)
Lemma choose_range : forall a b P, a <= choose (zr a b) P <= b \/ choose (zr a b) P = 0.
Proof. intros a b P. destruct (choose_in (zr a b) P) as [H|H]; [left; apply zr_in, H | right; exact H]. Qed.
Lemma choose_member : forall n P, Member n (choose (members n) P) \/ choose (members n) P = 0.
Proof. intros n P. destruct (choose_in (members n) P) as [H|H]; [left; apply members_in, H | right; exact H]. Qed.

(* Adds, for each modulus in the goal, its range where the divisor is positive, and for each length
   that it is not negative. *)
Ltac sat_mod :=
  repeat match goal with
  | |- context [?a mod ?n] => add_once (Z.mod_pos_bound a n)
  | |- context [len ?l] => add_once (len_nonneg l)
  end.

(* Adds, for each CHOOSE in the goal, where it lies. *)
Ltac sat_choose :=
  repeat match goal with
  | |- context [choose (members ?n) ?P] => add_once (choose_member n P)
  | |- context [choose (zr ?a ?b) ?P] => add_once (choose_range a b P)
  end.

(* Names each CHOOSE of the goal and forgets what it chooses by: what sat_choose added stays. *)
Ltac hide_choose :=
  repeat match goal with
  | |- context [choose ?l ?P] => let c := fresh "c" in set (c := choose l P) in *; clearbody c
  end.

(* An index is in its domain: from the list it was taken from, the event's domain, or a CHOOSE. *)
Ltac in_lists :=
  repeat match goal with
  | H : In _ (members _) |- _ => apply members_in in H
  | H : In _ (zr _ _) |- _ => apply zr_in in H
  end.
Ltac dom_tac := in_lists; sat_choose; unfold Member in *; first [ assumption | lia ].

(* Step_index, after the intros and the unfolding: the path as propositions, then the index. *)
Ltac index_script := cbn in *; repeat norm_flat; dom_tac.

(* lhs = rhs, where rhs is lhs with one node in the place of another and the two agree on what lhs
   reads: down the term, through each library function by its lemma above. dom proves that an index
   is in a function's domain. *)
Ltac ext_step dom :=
  first
  [ reflexivity
  | assumption
  | match goal with H : forall x, _ -> ?g ?s x = ?g ?t x |- ?g ?s ?y = ?g ?t ?y => apply H; dom end
  | match goal with H : forall x, _ -> ?g ?s x = ?g ?t x |- ?g ?s ?y = ?g ?t ?z =>
      let E := fresh "E" in assert (E : y = z); [ | rewrite E; apply H; dom ] end
  | match goal with H : forall x, _ -> forall y, _ -> ?g ?s x y = ?g ?t x y |- ?g ?s ?a ?b = ?g ?t ?a ?b =>
      apply H; dom end
  | apply choose_ext_in; intros
  | apply existsb_ext_in; intros
  | apply forallb_ext_in; intros
  | apply majb_ext_in; intros
  | apply subsetb_ext_in; intros
  | apply card_ext_in; intros
  | apply map_ext_in; intros
  | apply filter_ext_in; intros
  | apply tabulate_ext_in; intros
  | apply flat_map_ext_in; intros
  | match goal with |- (if ?c then _ else _) = (if ?d then _ else _) =>
      first [ constr_eq c d; destruct c
            | let E := fresh "E" in assert (E : c = d); [ | rewrite E; destruct d ] ] end
  | match goal with |- (if ?c then _ else _) _ = (if ?d then _ else _) _ =>
      first [ constr_eq c d; destruct c
            | let E := fresh "E" in assert (E : c = d); [ | rewrite E; destruct d ] ] end
  | progress unfold upd
  | progress f_equal ].
Ltac ext_eq dom := solve [ repeat ext_step dom ].

(* Each guard of the goal that names the node s is rewritten to the same guard of t, then split. *)
Ltac equalize s t dom :=
  repeat match goal with
  | |- context [if ?c then _ else _] =>
      match eval pattern s in c with
      | ?F _ => let c' := eval cbv beta in (F t) in
          first [ constr_eq c c'; destruct c eqn:?
                | let E := fresh "E" in assert (E : c = c') by (ext_eq dom); rewrite E; clear E; destruct c' eqn:? ]
      end
  end.

(* One part of Step_reads after the guards: the outputs, a field, or a point of a function field. *)
Ltac reads_part s t dom :=
  intros; unfold kept_or_same, upd; equalize s t dom; cbn;
  first [ reflexivity | left; split; reflexivity | right; ext_eq dom | ext_eq dom ].

(* Step_reads, after the intros and the unfolding of Step and of what it names. *)
Ltac reads_script s t dom :=
  cbn; equalize s t dom; cbn; repeat match goal with |- _ /\ _ => split end; reads_part s t dom.

(* A value looked up in a table within its ends is one of the table's values. *)
Lemma look_in : forall {A} (d : A) a b l x, is_table a b l -> a <= x <= b -> In (look d a l x) l.
Proof.
  intros A d a b l x H Hx. unfold look, is_table in *. destruct (a <=? x) eqn:E; [|apply Z.leb_gt in E; lia].
  apply nth_In. rewrite H. pose proof (zr_length a b). lia.
Qed.

(* For a function applied in the goal, the domain's fact at that index, where the index is in the
   domain; for a table looked up in the goal, that the value is one of the table's. *)
Ltac sat_apply :=
  repeat match goal with
  | H : forall x, ?lo <= x <= ?hi -> _ |- context [?g ?s ?y] =>
      lazymatch type of H with
      | forall x, _ -> @?P x => let Py := eval cbv beta in (P y) in
          lazymatch Py with context [g s y] => idtac end;
          lazymatch goal with _ : Py |- _ => fail | _ => idtac end;
          let D := fresh in assert (D : lo <= y <= hi) by (first [ assumption | lia ]); pose proof (H y D); clear D
      end
  | H : is_table ?a ?b ?l |- context [look ?d ?a ?l ?x] =>
      lazymatch goal with _ : In (look d a l x) l |- _ => fail | _ => idtac end;
      let D := fresh in assert (D : a <= x <= b) by (first [ assumption | lia ]); pose proof (look_in d a b l x H D); clear D
  end;
  repeat match goal with
  | H : forall y, In y ?l -> _, K : In ?v ?l |- _ => add_once (H v K)
  | H : forall x, ?lo <= x <= ?hi -> forall y, ?g ?s x y = true -> _, K : ?g ?s ?a ?b = true |- _ =>
      let D := fresh in assert (D : lo <= a <= hi) by (first [ assumption | lia ]); add_once (H a D b K); clear D
  | H : forall x, ?lo <= x <= ?hi -> forall y, ?l <= y <= ?h -> _ |- context [?g ?s ?a ?b] =>
      lazymatch type of H with context [g s] => idtac end;
      let D := fresh in assert (D : lo <= a <= hi) by (first [ assumption | lia ]);
      let E := fresh in assert (E : l <= b <= h) by (first [ assumption | lia ]); add_once (H a D b E); clear D E
  end.
(* A domain in two cases of a Boolean, as that of a record of which one value stands for none (R19). *)
Ltac bool_cases :=
  repeat match goal with
  | H : (?b = true -> _) /\ (?b = false -> _) |- _ => destruct H as [? ?]; destruct b eqn:?
  | H : true = true -> _ |- _ => specialize (H eq_refl)
  | H : false = false -> _ |- _ => specialize (H eq_refl)
  | H : true = false -> _ |- _ => clear H
  | H : false = true -> _ |- _ => clear H
  end.
(* Where an element of a list that the library's functions build comes from. *)
Ltac in_parts :=
  repeat match goal with
  | H : In _ (tabulate _ _ _) |- _ => unfold tabulate in H
  | H : In _ (map _ _) |- _ => apply in_map_iff in H; destruct H as [? [? H]]
  | H : In _ (_ ++ _) |- _ => apply in_app_iff in H; destruct H as [H|H]
  | H : In _ (filter _ _) |- _ => apply filter_In in H; destruct H as [H ?]
  | H : In _ (flat_map _ _) |- _ => apply in_flat_map in H; destruct H as [? [? H]]
  | H : In _ (_ :: _) |- _ => destruct H as [H|H]
  | H : In _ [] |- _ => destruct H
  | H : In _ (members _) |- _ => apply members_in in H
  | H : In _ (zr _ _) |- _ => apply zr_in in H
  end.

(* Step_closed, after the intros and the unfolding of Step, of what it names and of the domains.
   closed_stuck is what the script does with a goal that it cannot close. *)
Ltac closed_stuck := fail.
(* Adds that an element of a listed subset is in the list. *)
Ltac sat_listed :=
  repeat match goal with
  | H : SubsetOf ?l ?q, Hx : ?q ?x = true |- _ => add_once (subset_of_in l q H x Hx)
  end;
  in_lists.
(* The length of a sequence with more appended, by the lengths of its parts. *)
Ltac len_parts :=
  repeat match goal with
  | |- context [len (?a ++ ?b)] => rewrite (len_app a b)
  | H : context [len (?a ++ ?b)] |- _ => rewrite (len_app a b) in H
  | |- context [len [?a]] => rewrite (len_one a)
  | H : context [len [?a]] |- _ => rewrite (len_one a) in H
  end.
Ltac closed_lia := len_parts; unfold Member in *; first [ assumption | lia ].
(* A goal without connectives: by the context, by arithmetic, by the listed subsets, by an equation
   of the context, or by the domain's facts at the indices of the goal. *)
Ltac closed_leaf :=
  first [ assumption | solve [ auto ] | lia | congruence
        | solve [ sat_listed; closed_lia ]
        | solve [ repeat match goal with H : ?l = _ |- context [?l] => rewrite H end; cbn; lia ]
        | solve [ sat_apply; sat_mod; bool_cases; repeat norm_core; repeat sat_core; closed_lia ] ].
(* A case for each condition and each disjunction, in the goal and in the context. *)
Ltac closed_cases :=
  unfold upd in *;
  repeat match goal with
  | |- context [if ?c then _ else _] => destruct c eqn:?
  | H : context [if ?c then _ else _] |- _ => destruct c eqn:?
  end;
  repeat norm_core; subst; cbn in *.
(* The goal by its connectives down to the leaves; a list by where each of its elements comes from. *)
Ltac closed_goal :=
  first [ solve [ closed_leaf ]
        | apply Forall_nil
        | apply Forall_cons; closed_goal
        | apply Forall_app; split; closed_goal
        | apply is_table_tabulate
        | match goal with |- Forall _ _ => apply Forall_forall; intros; in_parts; subst; cbn; closed_goal end
        | match goal with |- forall _, _ => intros; in_parts; subst; closed_goal end
        | split; closed_goal
        | progress closed_cases; closed_goal
        | closed_stuck ].
Ltac closed_script :=
  cbn in *; repeat norm_flat; sat_choose; hide_choose; sat_mod; unfold Member in *;
  repeat match goal with |- context [if ?c then _ else _] => destruct c eqn:? end; cbn in *;
  repeat norm_flat; sat_apply; bool_cases; repeat norm_flat; closed_goal.

(* Domain_read, after the intros and the unfolding: the two sides are one proposition, or differ in
   how a bound is written. A conjunct over the points of a function is proved from the conjunct of
   the other side at the same point. *)
Ltac domain_leaf := first [ assumption | lia | tauto ].
Ltac domain_goal :=
  repeat match goal with H : _ /\ _ |- _ => destruct H end;
  repeat match goal with |- _ /\ _ => split end;
  first [ domain_leaf
        | intros; match goal with H : forall y, _ |- _ => solve [ apply H; domain_leaf ] end
        | intros; match goal with x : Z, H : forall y, _ -> _ |- _ =>
            let K := fresh in assert (K := H x ltac:(domain_leaf)); solve [ domain_leaf ] end ].
Ltac domain_script := unfold Member in *; first [ reflexivity | split; intro; domain_goal ].
