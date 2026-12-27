(* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
 *
 * Licensed under the Apache License, Version 2.0 (the "License").
 * SPDX-License-Identifier: Apache-2.0
 *)
(* The cases of start at config/Three.cfg. *)
From Stdlib Require Import ZArith List Bool.
Import ListNotations.
Open Scope Z_scope.

(* A function on integers: its value at the keys of l, and d at any other. *)
Definition at' {A : Type} (l : list (Z * A)) (d : A) (x : Z) : A :=
  match find (fun c => Z.eqb (fst c) x) l with Some c => snd c | None => d end.
(* A set of integers. *)
Definition in' (l : list Z) (x : Z) : bool := existsb (Z.eqb x) l.
(* f with the value v at k. *)
Definition put' {A : Type} (f : Z -> A) (k : Z) (v : A) (x : Z) : A := if Z.eqb x k then v else f x.
Fixpoint every' {A : Type} (f : A -> bool) (l : list A) : bool :=
  match l with [] => true | a :: l => if f a then every' f l else false end.
Fixpoint some' {A : Type} (f : A -> bool) (l : list A) : bool :=
  match l with [] => false | a :: l => if f a then true else some' f l end.
(* Two lists hold the same elements, as eq tells them apart. *)
Definition within' {A : Type} (eq : A -> A -> bool) (k l : list A) : bool :=
  every' (fun a => some' (eq a) l) k.
Definition same_set' {A : Type} (eq : A -> A -> bool) (k l : list A) : bool :=
  if within' eq k l then within' eq l k else false.
Definition pair' {A B : Type} (f : A -> A -> bool) (g : B -> B -> bool) (x y : A * B) : bool :=
  if f (fst x) (fst y) then g (snd x) (snd y) else false.
Fixpoint seq' {A : Type} (f : A -> A -> bool) (x y : list A) : bool :=
  match x, y with
  | [], [] => true
  | a :: x, b :: y => if f a b then seq' f x y else false
  | _, _ => false
  end.
(* The cases that disagree, each as its list and its place in it, from 1. *)
Fixpoint wrong_in' (n : nat) (l : list bool) : list nat :=
  match l with [] => [] | b :: l => if b then wrong_in' (S n) l else n :: wrong_in' (S n) l end.
Fixpoint wrong' (k : nat) (lists : list (list bool)) : list (nat * nat) :=
  match lists with
  | [] => []
  | l :: rest => map (fun n => (k, n)) (wrong_in' 1 l) ++ wrong' (S k) rest
  end.

From UltraState Require Import Ranges Majority Update Finite Cluster.
From Proof Require Import Spec Exec.

#[local] Instance constants' : Constants := mkConstants 3 1.
Definition same_state' (a b : StateX) : bool :=
  Node_eqb (tableX a) (tableX b).
Definition init_node_ok' (c : Z * Node) : bool := Node_eqb (InitNode) (snd c).
Definition equal_ok' (c : Node * Node * bool) : bool :=
  let '(a, b, e) := c in if Bool.eqb (Node_eqb a b) e then Bool.eqb (Node_eqb b a) e else false.
Definition init_ok' (c : list StateX) : bool := same_set' same_state' [initX] c.
Definition assumed_ok' (c : bool) : bool := Bool.eqb AssumptionsX c.

Definition n0' : Node := (mkNode (fun _ : Z => 2) 2 true).
Definition n1' : Node := (mkNode (at' [(0, 0)] 2) 0 true).
Definition n2' : Node := (mkNode (at' [(0, 1)] 2) 1 true).
Definition n3' : Node := (mkNode (at' [(1, 0)] 2) 0 true).
Definition n4' : Node := (mkNode (at' [(1, 1)] 2) 1 true).
Definition n5' : Node := (mkNode (at' [(2, 0)] 2) 0 true).
Definition n6' : Node := (mkNode (at' [(2, 1)] 2) 1 true).
Definition n7' : Node := (mkNode (fun _ : Z => 2) 1 false).
Definition n12' : Node := (mkNode (at' [(0, 0)] 2) 0 false).
Definition n13' : Node := (mkNode (at' [(0, 1)] 2) 1 false).
Definition n14' : Node := (mkNode (at' [(1, 0)] 2) 0 false).
Definition n15' : Node := (mkNode (at' [(1, 1)] 2) 1 false).
Definition n16' : Node := (mkNode (at' [(2, 0)] 2) 0 false).
Definition n17' : Node := (mkNode (at' [(2, 1)] 2) 1 false).
Definition n18' : Node := (mkNode (at' [(0, 1); (1, 0)] 2) 0 true).
Definition n52' : Node := (mkNode (at' [(0, 2)] 0) 0 true).
Definition n58' : Node := (mkNode (at' [(0, 0); (2, 1)] 2) 0 true).
Definition n63' : Node := (mkNode (at' [(1, 0)] 2) 1 true).
Definition n64' : Node := (mkNode (at' [(0, 0)] 2) 1 true).
Definition n67' : Node := (mkNode (at' [(0, 0); (1, 1)] 2) 1 true).
Definition n70' : Node := (mkNode (at' [(2, 1)] 2) 0 true).
Definition n75' : Node := (mkNode (fun _ : Z => 2) 2 false).
Definition n76' : Node := (mkNode (at' [(2, 0)] 2) 1 true).
Definition n77' : Node := (mkNode (fun _ : Z => 2) 1 true).
Definition n81' : Node := (mkNode (at' [(1, 1)] 2) 2 true).
Definition n96' : Node := (mkNode (at' [(0, 1)] 2) 2 true).

(* List 1: InitNode of each node *)
Definition init_nodes1' : list (Z * Node) := [
  (0, n0')].

(* List 2: the equality of nodes *)
Definition equal_nodes1' : list (Node * Node * bool) := [
  (n0', n0', true);
  (n0', n81', false);
  (n0', n77', false);
  (n0', n75', false);
  (n1', n1', true);
  (n1', n58', false);
  (n1', n64', false);
  (n1', n12', false);
  (n2', n2', true);
  (n2', n77', false);
  (n2', n96', false);
  (n2', n13', false);
  (n3', n3', true);
  (n3', n18', false);
  (n3', n63', false);
  (n3', n14', false);
  (n4', n4', true);
  (n4', n67', false);
  (n4', n81', false);
  (n4', n15', false);
  (n5', n5', true);
  (n5', n52', false);
  (n5', n76', false);
  (n5', n16', false);
  (n6', n6', true);
  (n6', n76', false);
  (n6', n70', false);
  (n6', n17', false);
  (n7', n7', true);
  (n7', n13', false);
  (n7', n75', false);
  (n7', n77', false)].

(* List 3: the initial states *)
Definition initial1' : list (list StateX) := [
  [mkStateX n0']].

(* List 4: the truth of the assumptions *)
Definition assumed1' : list (bool) := [
  true].

Definition checked' : list (list bool) := [
  map init_node_ok' init_nodes1';
  map equal_ok' equal_nodes1';
  map init_ok' initial1';
  map assumed_ok' assumed1'].

Definition all_cases : bool := every' (every' (fun b : bool => b)) checked'.

Theorem agree : all_cases = true.
Proof.
  first
    [ vm_compute; reflexivity
    | let w := eval vm_compute in (wrong' 1 checked') in
      fail 1 "These cases disagree, each as (list, case):" w ].
Qed.
