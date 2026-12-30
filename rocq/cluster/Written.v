(* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
 *
 * Licensed under the Apache License, Version 2.0 (the "License").
 * SPDX-License-Identifier: Apache-2.0
 *)
(* What decides the domain of a state on its text. A set of integers is a function to bool, and
   that it holds no integer outside a range is a statement about every integer, which no function
   of the set decides. The text of a set is a mask, and the mask decides it. Nothing here names a
   specification. *)
From Stdlib Require Import ZArith Lia List Bool.
From UltraState Require Import Ranges Majority Finite Sequences Tables.
Import ListNotations.
Open Scope Z_scope.

(* A set of integers as a file writes it: bit x of the mask says whether the set holds x. *)
Inductive Bits := st' (mask : Z).
(* The set that the text stands for. *)
Definition holds (s : Bits) (x : Z) : bool := match s with st' mask => Z.testbit mask x end.
(* Whether the mask is none below zero, has no bit below lo and no bit above hi. *)
Definition bits_within (lo hi : Z) (s : Bits) : bool :=
  match s with
  | st' mask =>
    (0 <=? mask) && ((mask <? 2 ^ Z.max 0 (hi + 1)) && forallb (fun x => negb (Z.testbit mask x)) (zr 0 (lo - 1)))
  end.

(* The mask decides that the set holds no integer outside lo..hi. *)
Lemma d_bits : forall lo hi s, decides (forall x, holds s x = true -> lo <= x <= hi) (bits_within lo hi s).
Proof.
  intros lo hi [mask]. unfold decides, holds, bits_within. rewrite !andb_true_iff, forallb_forall. split.
  - intros H. assert (Hn : 0 <= mask).
    { destruct (Z_lt_le_dec mask 0) as [Hneg|]; [|assumption]. exfalso.
      set (n := Z.max (hi + 1) (Z.log2 (Z.abs mask) + 1)).
      assert (Hb : Z.testbit mask n = true) by (apply Z.bits_iff_neg; [lia | exact Hneg]).
      apply H in Hb. lia. }
    split; [apply Z.leb_le; exact Hn|]. split.
    + apply Z.ltb_lt. destruct (Z_lt_le_dec mask (2 ^ Z.max 0 (hi + 1))) as [|Hbig]; [assumption|]. exfalso.
      assert (Hp : 0 < mask) by (pose proof (Z.pow_pos_nonneg 2 (Z.max 0 (hi + 1))); lia).
      pose proof (H _ (Z.bit_log2 mask Hp)) as Hl.
      pose proof (Z.log2_le_pow2 mask (Z.max 0 (hi + 1)) Hp) as Hle. lia.
    + intros x Hx. apply zr_in in Hx. destruct (Z.testbit mask x) eqn:E; [|reflexivity].
      apply H in E. lia.
  - intros [Hn [Hb Hl]] x Hx. apply Z.leb_le in Hn. apply Z.ltb_lt in Hb.
    assert (H0 : 0 <= x) by (destruct (Z_lt_le_dec x 0); [rewrite Z.testbit_neg_r in Hx; [discriminate | assumption] | assumption]).
    split.
    + destruct (Z_lt_le_dec x lo) as [Hlow|]; [|assumption]. exfalso.
      assert (Hin : In x (zr 0 (lo - 1))) by (apply zr_in; lia).
      apply Hl in Hin. rewrite Hx in Hin. discriminate.
    + destruct (Z_lt_le_dec hi x) as [Hhigh|]; [|lia]. exfalso.
      destruct (Z.eq_dec mask 0) as [->|Hne]; [rewrite Z.testbit_0_l in Hx; discriminate|].
      assert (Hlog : Z.log2 mask < x).
      { assert (Hlt : Z.log2 mask < Z.max 0 (hi + 1)) by (apply Z.log2_lt_pow2; lia). lia. }
      rewrite (Z.bits_above_log2 mask x) in Hx; [discriminate | assumption | assumption].
Qed.

(* A list of pairs or of triples whose parts each satisfy f. *)
Definition all2 {A B} (f : A -> B -> bool) (l : list (A * B)) : bool := forallb (fun y => f (fst y) (snd y)) l.
Definition all3 {A B C} (f : A -> B -> C -> bool) (l : list (A * B * C)) : bool :=
  forallb (fun y => f (fst (fst y)) (snd (fst y)) (snd y)) l.
Lemma d_all2 : forall {A B} (P : A -> B -> Prop) f (l : list (A * B)), (forall a b, decides (P a b) (f a b)) ->
  decides (forall a b, In (a, b) l -> P a b) (all2 f l).
Proof.
  unfold decides, all2. intros A B P f l H. rewrite forallb_forall. split.
  - intros G [a b] Hy. apply H, G, Hy.
  - intros G a b Hy. apply H, (G (a, b) Hy).
Qed.
Lemma d_all3 : forall {A B C} (P : A -> B -> C -> Prop) f (l : list (A * B * C)),
  (forall a b c, decides (P a b c) (f a b c)) -> decides (forall a b c, In (a, b, c) l -> P a b c) (all3 f l).
Proof.
  unfold decides, all3. intros A B C P f l H. rewrite forallb_forall. split.
  - intros G [[a b] c] Hy. apply H, G, Hy.
  - intros G a b c Hy. apply H, (G (a, b, c) Hy).
Qed.

(* A list holds one value for each index of a range, and no more than a number of them. *)
Lemma d_table : forall {A} a b (l : list A), decides (is_table a b l) (Nat.eqb (length l) (length (zr a b))).
Proof. unfold decides, is_table. intros. symmetry. apply Nat.eqb_eq. Qed.

(* A proposition without a quantifier, by what its Boolean says. *)
Ltac written_leaf :=
  unfold decides, Member, len in *;
  rewrite ?andb_true_iff, ?orb_true_iff, ?negb_true_iff, ?Z.leb_le, ?Z.ltb_lt, ?Z.eqb_eq, ?Nat.eqb_eq;
  first [ tauto | lia | intuition lia ].
(* Decides a domain by its structure, with a Boolean of the same structure; ok closes the domain of
   a type that has a decision of its own. *)
Ltac written_step ok := first
    [ progress intros | ok
    | apply d_bits | apply d_all_range | apply d_all2 | apply d_all3 | apply d_all_in | apply d_table
    | apply d_and | apply d_or | apply d_impl | apply d_true
    | apply d_eq | apply d_lt | apply d_le | apply d_bool | apply d_negb
    | match goal with |- decides (match ?e with _ => _ end) _ => destruct e end
    | written_leaf ].
Ltac written_by ok := unfold Member in *; repeat written_step ok.
