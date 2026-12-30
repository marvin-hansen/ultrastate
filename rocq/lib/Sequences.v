(* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
   Licensed under the Apache License, Version 2.0 (the "License").
   SPDX-License-Identifier: Apache-2.0 *)

(* A sequence of TLA+ is a list: Len is len, s[i] is the element i - 1, and
   <<>> is the empty list. An index outside the sequence gives the default
   value d, of which TLA+ says nothing. *)
From Stdlib Require Import ZArith Lia List Bool.
From UltraState Require Import Ranges Finite.
Import ListNotations.
Open Scope Z_scope.

Definition len {A} (s : list A) : Z := Z.of_nat (length s).

Definition elt {A} (d : A) (s : list A) (i : Z) : A :=
  if 1 <=? i then nth (Z.to_nat (i - 1)) s d else d.

Definition nilb {A} (s : list A) : bool :=
  match s with [] => true | _ => false end.

Lemma d_nil : forall {A} (s : list A), decides (s = []) (nilb s).
Proof. unfold decides. intros A s. destruct s; simpl; split; congruence. Qed.

Lemma d_nil_left : forall {A} (s : list A), decides ([] = s) (nilb s).
Proof. unfold decides. intros A s. destruct s; simpl; split; congruence. Qed.

Lemma len_nonneg : forall {A} (s : list A), 0 <= len s.
Proof. intros. unfold len. lia. Qed.

Lemma len_app : forall {A} (s t : list A), len (s ++ t) = len s + len t.
Proof. intros. unfold len. rewrite length_app. lia. Qed.

Lemma len_one : forall {A} (a : A), len [a] = 1.
Proof. reflexivity. Qed.

Lemma len_nil : forall {A}, len (@nil A) = 0.
Proof. reflexivity. Qed.

(* From 1 on, the element i is the element i - 1 of the list. *)
Lemma elt_nth : forall {A} (d : A) (s : list A) (i : Z),
  1 <= i -> elt d s i = nth (Z.to_nat (i - 1)) s d.
Proof. intros A d s i P. unfold elt. destruct (Z.leb_spec 1 i); [reflexivity|lia]. Qed.

(* The element i of s ++ [a]: that of s up to its length, a after it. *)
Lemma elt_app_last : forall {A} (d a : A) (s : list A) (i : Z), 1 <= i ->
  elt d (s ++ [a]) i = if i =? len s + 1 then a else if i <=? len s then elt d s i else d.
Proof.
  intros A d a s i P. rewrite (elt_nth d (s ++ [a]) i P), (elt_nth d s i P). unfold len.
  destruct (Z.eqb_spec i (Z.of_nat (length s) + 1)) as [E|E].
  - subst. replace (Z.to_nat (Z.of_nat (length s) + 1 - 1)) with (length s) by lia.
    rewrite app_nth2 by lia. rewrite Nat.sub_diag. reflexivity.
  - destruct (Z.leb_spec i (Z.of_nat (length s))) as [L|L].
    + rewrite app_nth1 by lia. reflexivity.
    + rewrite nth_overflow; [reflexivity|rewrite length_app; simpl; lia].
Qed.

(* The element i of s ++ t: that of s up to its length, then that of t. *)
Lemma elt_app : forall {A} (d : A) (s t : list A) (i : Z), 1 <= i ->
  elt d (s ++ t) i = if i <=? len s then elt d s i else elt d t (i - len s).
Proof.
  intros A d s t i P. rewrite (elt_nth d (s ++ t) i P). unfold len.
  destruct (Z.leb_spec i (Z.of_nat (length s))) as [L|L].
  - rewrite (elt_nth d s i P), app_nth1 by lia. reflexivity.
  - rewrite elt_nth, app_nth2 by lia. f_equal. lia.
Qed.

(* An element within the sequence is one of its elements, and each of them is one. *)
Lemma elt_in : forall {A} (d : A) (s : list A) (i : Z),
  1 <= i <= len s -> In (elt d s i) s.
Proof. intros A d s i P. rewrite elt_nth by lia. unfold len in P. apply nth_In. lia. Qed.

Lemma in_elt : forall {A} (d x : A) (s : list A),
  In x s -> exists i, 1 <= i <= len s /\ elt d s i = x.
Proof.
  intros A d x s H. apply In_nth with (d := d) in H. destruct H as [n [L E]].
  exists (Z.of_nat n + 1). unfold len. split; [lia|]. rewrite elt_nth by lia.
  replace (Z.to_nat (Z.of_nat n + 1 - 1)) with n by lia. exact E.
Qed.

(* Outside the sequence, after it and before it, the element is d. *)
Lemma elt_out : forall {A} (d : A) (s : list A) (i : Z),
  len s < i -> elt d s i = d.
Proof.
  intros A d s i P. unfold len in P. rewrite elt_nth by lia. apply nth_overflow. lia.
Qed.

Lemma elt_below : forall {A} (d : A) (s : list A) (i : Z),
  i < 1 -> elt d s i = d.
Proof. intros A d s i P. unfold elt. destruct (Z.leb_spec 1 i); [lia|reflexivity]. Qed.

(* Two sequences are equal if they have the same length and the same elements. *)
Lemma elt_ext : forall {A} (d : A) (s t : list A),
  len s = len t -> (forall i, 1 <= i <= len s -> elt d s i = elt d t i) -> s = t.
Proof.
  intros A d s t L E. unfold len in L. apply nth_ext with (d := d) (d' := d); [lia|].
  intros n P. specialize (E (Z.of_nat n + 1)). rewrite !elt_nth in E by lia. unfold len in E.
  replace (Z.to_nat (Z.of_nat n + 1 - 1)) with n in E by lia. apply E. lia.
Qed.

(* [i \in 1..k |-> f(i)]: its length and its elements. *)
Lemma len_map_zr : forall {A} (f : Z -> A) (k : Z), 0 <= k -> len (map f (zr 1 k)) = k.
Proof. intros A f k P. unfold len. rewrite length_map, zr_length; lia. Qed.

Lemma elt_map_zr : forall {A} (d : A) (f : Z -> A) (k i : Z),
  1 <= i <= k -> elt d (map f (zr 1 k)) i = f i.
Proof.
  intros A d f k i P. rewrite elt_nth by lia. unfold zr.
  rewrite nth_indep with (d' := f (1 + Z.of_nat 0))
    by (rewrite !length_map, length_seq; lia).
  rewrite map_nth, (map_nth (fun k => 1 + Z.of_nat k)), seq_nth by lia. f_equal. lia.
Qed.
