(* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
 *
 * Licensed under the Apache License, Version 2.0 (the "License").
 * SPDX-License-Identifier: Apache-2.0
 *)
(* The cases of steps at config/Three.cfg, part 1. *)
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
Definition step_ok' (c : Node * Event * Node * list Message) : bool :=
  let '(s, e, t, o) := c in let r := Step s e in
  if Node_eqb (node r) t then seq' Message_eqb (out r) o else false.

Definition n0' : Node := (mkNode (fun _ : Z => 2) 2 true).
Definition n1' : Node := (mkNode (at' [(0, 0)] 2) 0 true).
Definition n2' : Node := (mkNode (at' [(0, 1)] 2) 1 true).
Definition n3' : Node := (mkNode (at' [(1, 0)] 2) 0 true).
Definition n4' : Node := (mkNode (at' [(1, 1)] 2) 1 true).
Definition n5' : Node := (mkNode (at' [(2, 0)] 2) 0 true).
Definition n6' : Node := (mkNode (at' [(2, 1)] 2) 1 true).
Definition n7' : Node := (mkNode (fun _ : Z => 2) 1 false).
Definition n8' : Node := (mkNode (at' [(0, 0); (1, 1)] 2) 0 true).
Definition n9' : Node := (mkNode (at' [(2, 2)] 1) 1 true).
Definition n10' : Node := (mkNode (at' [(1, 1); (2, 0)] 2) 0 true).
Definition n11' : Node := (mkNode (at' [(0, 2)] 1) 1 true).
Definition n12' : Node := (mkNode (at' [(0, 0)] 2) 0 false).
Definition n13' : Node := (mkNode (at' [(0, 1)] 2) 1 false).
Definition n14' : Node := (mkNode (at' [(1, 0)] 2) 0 false).
Definition n15' : Node := (mkNode (at' [(1, 1)] 2) 1 false).
Definition n16' : Node := (mkNode (at' [(2, 0)] 2) 0 false).
Definition n17' : Node := (mkNode (at' [(2, 1)] 2) 1 false).
Definition n18' : Node := (mkNode (at' [(0, 1); (1, 0)] 2) 0 true).
Definition n19' : Node := (mkNode (at' [(0, 1); (2, 0)] 2) 0 true).
Definition n20' : Node := (mkNode (at' [(1, 2)] 1) 1 true).
Definition n21' : Node := (mkNode (at' [(0, 1)] 2) 0 false).
Definition n22' : Node := (mkNode (at' [(2, 2)] 0) 0 true).
Definition n23' : Node := (mkNode (at' [(2, 2)] 1) 0 false).
Definition n24' : Node := (mkNode (at' [(0, 1)] 0) 0 true).
Definition n25' : Node := (mkNode (at' [(1, 0)] 1) 0 true).
Definition n26' : Node := (mkNode (fun _ : Z => 2) 0 false).
Definition n27' : Node := (mkNode (at' [(0, 1); (1, 0)] 2) 0 false).
Definition n28' : Node := (mkNode (at' [(0, 1); (2, 0)] 2) 0 false).
Definition n29' : Node := (mkNode (at' [(1, 2)] 1) 0 false).
Definition n30' : Node := (mkNode (at' [(1, 1)] 2) 0 false).
Definition n31' : Node := (mkNode (at' [(2, 1)] 2) 0 false).
Definition n32' : Node := (mkNode (at' [(0, 0); (2, 1)] 2) 0 false).
Definition n33' : Node := (mkNode (at' [(1, 0); (2, 1)] 2) 0 false).
Definition n34' : Node := (mkNode (at' [(0, 2)] 1) 0 false).
Definition n35' : Node := (mkNode (at' [(2, 1)] 0) 0 false).
Definition n36' : Node := (mkNode (at' [(0, 0)] 1) 0 false).
Definition n37' : Node := (mkNode (at' [(1, 2)] 0) 0 false).
Definition n38' : Node := (mkNode (at' [(0, 0); (1, 1)] 2) 0 false).
Definition n39' : Node := (mkNode (fun _ : Z => 0) 0 true).
Definition n40' : Node := (mkNode (at' [(2, 1)] 0) 0 true).
Definition n41' : Node := (mkNode (at' [(2, 2)] 0) 0 false).
Definition n42' : Node := (mkNode (at' [(1, 1)] 0) 0 false).
Definition n43' : Node := (mkNode (at' [(1, 1); (2, 0)] 2) 0 false).
Definition n44' : Node := (mkNode (at' [(2, 0)] 1) 0 false).
Definition n45' : Node := (mkNode (fun _ : Z => 0) 0 false).
Definition n46' : Node := (mkNode (at' [(0, 2)] 0) 0 false).
Definition n47' : Node := (mkNode (at' [(1, 1)] 0) 0 true).
Definition n48' : Node := (mkNode (at' [(0, 0)] 1) 0 true).
Definition n49' : Node := (mkNode (at' [(1, 2)] 0) 0 true).
Definition n50' : Node := (mkNode (at' [(2, 0)] 1) 0 true).
Definition n51' : Node := (mkNode (fun _ : Z => 1) 0 false).
Definition n52' : Node := (mkNode (at' [(0, 2)] 0) 0 true).
Definition n53' : Node := (mkNode (at' [(1, 0)] 1) 0 false).
Definition n54' : Node := (mkNode (at' [(0, 1)] 0) 0 false).
Definition n55' : Node := (mkNode (at' [(1, 2)] 1) 1 false).
Definition n56' : Node := (mkNode (at' [(0, 2)] 1) 1 false).
Definition n57' : Node := (mkNode (fun _ : Z => 1) 1 false).
Definition n58' : Node := (mkNode (at' [(0, 0); (2, 1)] 2) 0 true).
Definition n59' : Node := (mkNode (fun _ : Z => 1) 1 true).
Definition n60' : Node := (mkNode (at' [(2, 2)] 1) 1 false).
Definition n61' : Node := (mkNode (at' [(1, 0); (2, 1)] 2) 0 true).
Definition n62' : Node := (mkNode (at' [(2, 2)] 0) 1 true).
Definition n63' : Node := (mkNode (at' [(1, 0)] 2) 1 true).
Definition n64' : Node := (mkNode (at' [(0, 0)] 2) 1 true).
Definition n65' : Node := (mkNode (at' [(1, 0)] 2) 1 false).
Definition n66' : Node := (mkNode (at' [(0, 1); (1, 0)] 2) 1 true).
Definition n67' : Node := (mkNode (at' [(0, 0); (1, 1)] 2) 1 true).
Definition n68' : Node := (mkNode (at' [(2, 1)] 0) 1 true).
Definition n69' : Node := (mkNode (at' [(2, 1)] 2) 2 true).
Definition n70' : Node := (mkNode (at' [(2, 1)] 2) 0 true).
Definition n71' : Node := (mkNode (fun _ : Z => 2) 0 true).
Definition n72' : Node := (mkNode (at' [(1, 2)] 1) 0 true).
Definition n73' : Node := (mkNode (at' [(0, 2)] 1) 0 true).
Definition n74' : Node := (mkNode (at' [(0, 1)] 2) 2 false).
Definition n75' : Node := (mkNode (fun _ : Z => 2) 2 false).
Definition n76' : Node := (mkNode (at' [(2, 0)] 2) 1 true).
Definition n77' : Node := (mkNode (fun _ : Z => 2) 1 true).
Definition n78' : Node := (mkNode (at' [(0, 1); (2, 0)] 2) 1 true).
Definition n79' : Node := (mkNode (at' [(1, 1); (2, 0)] 2) 1 true).
Definition n80' : Node := (mkNode (at' [(0, 2)] 1) 2 true).
Definition n81' : Node := (mkNode (at' [(1, 1)] 2) 2 true).
Definition n82' : Node := (mkNode (at' [(2, 2)] 1) 0 true).
Definition n83' : Node := (mkNode (at' [(1, 1)] 2) 0 true).
Definition n84' : Node := (mkNode (at' [(0, 1)] 2) 0 true).
Definition n85' : Node := (mkNode (fun _ : Z => 1) 0 true).
Definition n86' : Node := (mkNode (at' [(1, 0); (2, 1)] 2) 1 false).
Definition n87' : Node := (mkNode (at' [(1, 0)] 1) 1 false).
Definition n88' : Node := (mkNode (at' [(2, 1)] 0) 2 true).
Definition n89' : Node := (mkNode (at' [(1, 0); (2, 1)] 2) 2 true).
Definition n90' : Node := (mkNode (at' [(0, 0); (2, 1)] 2) 2 true).
Definition n91' : Node := (mkNode (at' [(2, 2)] 0) 2 true).
Definition n92' : Node := (mkNode (at' [(1, 0)] 1) 1 true).
Definition n93' : Node := (mkNode (at' [(0, 0)] 1) 1 true).
Definition n94' : Node := (mkNode (at' [(0, 1); (1, 0)] 2) 2 true).
Definition n95' : Node := (mkNode (at' [(1, 0)] 2) 2 true).
Definition n96' : Node := (mkNode (at' [(0, 1)] 2) 2 true).
Definition n97' : Node := (mkNode (at' [(1, 0)] 1) 2 false).
Definition n98' : Node := (mkNode (at' [(1, 0); (2, 1)] 2) 2 false).
Definition n99' : Node := (mkNode (at' [(1, 2)] 1) 2 false).
Definition n100' : Node := (mkNode (at' [(0, 1); (1, 0)] 2) 2 false).
Definition n101' : Node := (mkNode (at' [(1, 0); (2, 1)] 2) 1 true).
Definition n102' : Node := (mkNode (at' [(2, 0)] 2) 2 false).
Definition n103' : Node := (mkNode (at' [(0, 1); (2, 0)] 2) 1 false).
Definition n104' : Node := (mkNode (at' [(1, 1); (2, 0)] 2) 1 false).
Definition n105' : Node := (mkNode (at' [(0, 2)] 0) 1 true).
Definition n106' : Node := (mkNode (at' [(2, 0)] 2) 1 false).
Definition n107' : Node := (mkNode (at' [(0, 1)] 0) 1 true).
Definition n108' : Node := (mkNode (at' [(2, 0)] 1) 1 true).
Definition n109' : Node := (mkNode (at' [(2, 2)] 0) 1 false).
Definition n110' : Node := (mkNode (at' [(0, 0)] 2) 1 false).
Definition n111' : Node := (mkNode (at' [(0, 1); (1, 0)] 2) 1 false).
Definition n112' : Node := (mkNode (at' [(0, 0); (1, 1)] 2) 1 false).
Definition n113' : Node := (mkNode (at' [(2, 1)] 0) 1 false).
Definition n114' : Node := (mkNode (at' [(0, 0)] 1) 2 true).
Definition n115' : Node := (mkNode (at' [(0, 0); (1, 1)] 2) 2 true).
Definition n116' : Node := (mkNode (at' [(1, 1); (2, 0)] 2) 2 false).
Definition n117' : Node := (mkNode (at' [(1, 1)] 2) 2 false).
Definition n118' : Node := (mkNode (at' [(2, 0)] 1) 1 false).
Definition n119' : Node := (mkNode (at' [(1, 1)] 0) 2 true).
Definition n120' : Node := (mkNode (at' [(1, 1); (2, 0)] 2) 2 true).
Definition n121' : Node := (mkNode (at' [(1, 2)] 0) 2 true).
Definition n122' : Node := (mkNode (at' [(1, 1)] 0) 1 true).
Definition n123' : Node := (mkNode (at' [(0, 1); (2, 0)] 2) 2 true).
Definition n124' : Node := (mkNode (at' [(2, 0)] 2) 2 true).
Definition n125' : Node := (mkNode (at' [(0, 0); (2, 1)] 2) 2 false).
Definition n126' : Node := (mkNode (at' [(2, 1)] 2) 2 false).
Definition n127' : Node := (mkNode (at' [(0, 0)] 2) 2 false).
Definition n128' : Node := (mkNode (at' [(0, 0)] 1) 1 false).
Definition n129' : Node := (mkNode (at' [(0, 0); (2, 1)] 2) 1 false).
Definition n130' : Node := (mkNode (fun _ : Z => 0) 1 true).
Definition n131' : Node := (mkNode (at' [(1, 2)] 0) 1 true).
Definition n132' : Node := (mkNode (at' [(0, 2)] 0) 1 false).
Definition n133' : Node := (mkNode (at' [(0, 0)] 2) 2 true).
Definition n134' : Node := (mkNode (at' [(0, 0); (2, 1)] 2) 1 true).
Definition n135' : Node := (mkNode (at' [(2, 0)] 1) 2 true).
Definition n136' : Node := (mkNode (at' [(2, 2)] 1) 2 true).
Definition n137' : Node := (mkNode (at' [(1, 0)] 2) 2 false).
Definition n138' : Node := (mkNode (at' [(0, 2)] 0) 2 true).
Definition n139' : Node := (mkNode (at' [(1, 0)] 1) 2 true).
Definition n140' : Node := (mkNode (at' [(1, 2)] 1) 2 true).
Definition n141' : Node := (mkNode (fun _ : Z => 0) 2 false).
Definition n142' : Node := (mkNode (at' [(0, 2)] 0) 2 false).
Definition n143' : Node := (mkNode (at' [(1, 2)] 0) 2 false).
Definition n144' : Node := (mkNode (at' [(2, 2)] 0) 2 false).
Definition n145' : Node := (mkNode (at' [(0, 1)] 0) 1 false).
Definition n146' : Node := (mkNode (at' [(1, 1)] 0) 1 false).
Definition n147' : Node := (mkNode (fun _ : Z => 0) 2 true).
Definition n148' : Node := (mkNode (at' [(0, 1)] 0) 2 false).
Definition n149' : Node := (mkNode (at' [(0, 1); (2, 0)] 2) 2 false).
Definition n150' : Node := (mkNode (fun _ : Z => 1) 2 true).
Definition n151' : Node := (mkNode (at' [(0, 1)] 0) 2 true).
Definition n152' : Node := (mkNode (at' [(0, 2)] 1) 2 false).
Definition n153' : Node := (mkNode (at' [(2, 0)] 1) 2 false).
Definition n154' : Node := (mkNode (at' [(2, 2)] 1) 2 false).
Definition n155' : Node := (mkNode (at' [(0, 0)] 1) 2 false).
Definition n156' : Node := (mkNode (at' [(0, 0); (1, 1)] 2) 2 false).
Definition n157' : Node := (mkNode (at' [(2, 1)] 0) 2 false).
Definition n158' : Node := (mkNode (at' [(1, 1)] 0) 2 false).
Definition n159' : Node := (mkNode (at' [(1, 2)] 0) 1 false).
Definition n160' : Node := (mkNode (fun _ : Z => 1) 2 false).
Definition n161' : Node := (mkNode (fun _ : Z => 0) 1 false).

(* List 1: Step on a node and an event *)
Definition steps1' : list (Node * Event * Node * list Message) := [
  (n0', (Disarm 0), n0', []);
  (n0', (Disarm 1), n0', []);
  (n0', (Disarm 2), n0', []);
  (n0', (Expire 0), n0', []);
  (n0', (Expire 1), n0', []);
  (n0', (Arm 0 0), n1', []);
  (n0', (Arm 0 1), n2', []);
  (n0', (Arm 1 0), n3', []);
  (n0', (Arm 1 1), n4', []);
  (n0', (Arm 2 0), n5', []);
  (n0', (Arm 2 1), n6', []);
  (n1', (Disarm 0), n26', []);
  (n1', (Disarm 1), n1', []);
  (n1', (Disarm 2), n1', []);
  (n1', (Expire 0), n26', [(Expired 0)]);
  (n1', (Expire 1), n26', [(Expired 0)]);
  (n1', (Arm 0 0), n1', []);
  (n1', (Arm 0 1), n21', []);
  (n1', (Arm 1 0), n22', []);
  (n1', (Arm 1 1), n8', []);
  (n1', (Arm 2 0), n49', []);
  (n1', (Arm 2 1), n58', []);
  (n2', (Disarm 0), n7', []);
  (n2', (Disarm 1), n2', []);
  (n2', (Disarm 2), n2', []);
  (n2', (Expire 0), n2', []);
  (n2', (Expire 1), n7', [(Expired 0)]);
  (n2', (Arm 0 0), n1', []);
  (n2', (Arm 0 1), n2', []);
  (n2', (Arm 1 0), n18', []);
  (n2', (Arm 1 1), n9', []);
  (n2', (Arm 2 0), n19', []);
  (n2', (Arm 2 1), n20', []);
  (n3', (Disarm 0), n3', []);
  (n3', (Disarm 1), n26', []);
  (n3', (Disarm 2), n3', []);
  (n3', (Expire 0), n26', [(Expired 1)]);
  (n3', (Expire 1), n26', [(Expired 1)]);
  (n3', (Arm 0 0), n22', []);
  (n3', (Arm 0 1), n18', []);
  (n3', (Arm 1 0), n3', []);
  (n3', (Arm 1 1), n30', []);
  (n3', (Arm 2 0), n52', []);
  (n3', (Arm 2 1), n61', []);
  (n4', (Disarm 0), n4', []);
  (n4', (Disarm 1), n7', []);
  (n4', (Disarm 2), n4', []);
  (n4', (Expire 0), n4', []);
  (n4', (Expire 1), n7', [(Expired 1)]);
  (n4', (Arm 0 0), n8', []);
  (n4', (Arm 0 1), n9', []);
  (n4', (Arm 1 0), n3', []);
  (n4', (Arm 1 1), n4', []);
  (n4', (Arm 2 0), n10', []);
  (n4', (Arm 2 1), n11', []);
  (n5', (Disarm 0), n5', []);
  (n5', (Disarm 1), n5', []);
  (n5', (Disarm 2), n26', []);
  (n5', (Expire 0), n26', [(Expired 2)]);
  (n5', (Expire 1), n26', [(Expired 2)]);
  (n5', (Arm 0 0), n49', []);
  (n5', (Arm 0 1), n19', []);
  (n5', (Arm 1 0), n52', []);
  (n5', (Arm 1 1), n10', []);
  (n5', (Arm 2 0), n5', []);
  (n5', (Arm 2 1), n31', []);
  (n6', (Disarm 0), n6', []);
  (n6', (Disarm 1), n6', []);
  (n6', (Disarm 2), n7', []);
  (n6', (Expire 0), n6', []);
  (n6', (Expire 1), n7', [(Expired 2)]);
  (n6', (Arm 0 0), n58', []);
  (n6', (Arm 0 1), n20', []);
  (n6', (Arm 1 0), n61', []);
  (n6', (Arm 1 1), n11', []);
  (n6', (Arm 2 0), n5', []);
  (n6', (Arm 2 1), n6', []);
  (n7', (Disarm 0), n7', []);
  (n7', (Disarm 1), n7', []);
  (n7', (Disarm 2), n7', []);
  (n7', (Expire 0), n0', []);
  (n7', (Expire 1), n0', []);
  (n7', (Arm 0 0), n12', []);
  (n7', (Arm 0 1), n13', []);
  (n7', (Arm 1 0), n14', []);
  (n7', (Arm 1 1), n15', []);
  (n7', (Arm 2 0), n16', []);
  (n7', (Arm 2 1), n17', []);
  (n8', (Disarm 0), n30', []);
  (n8', (Disarm 1), n1', []);
  (n8', (Disarm 2), n8', []);
  (n8', (Expire 0), n30', [(Expired 0)]);
  (n8', (Expire 1), n30', [(Expired 0)]);
  (n8', (Arm 0 0), n8', []);
  (n8', (Arm 0 1), n23', []);
  (n8', (Arm 1 0), n22', []);
  (n8', (Arm 1 1), n8', []);
  (n8', (Arm 2 0), n47', []);
  (n8', (Arm 2 1), n48', []);
  (n9', (Disarm 0), n15', [])].

(* List 2: Step on a node and an event *)
Definition steps2' : list (Node * Event * Node * list Message) := [
  (n9', (Disarm 1), n13', []);
  (n9', (Disarm 2), n9', []);
  (n9', (Expire 0), n9', []);
  (n9', (Expire 1), n15', [(Expired 0)]);
  (n9', (Arm 0 0), n8', []);
  (n9', (Arm 0 1), n9', []);
  (n9', (Arm 1 0), n18', []);
  (n9', (Arm 1 1), n9', []);
  (n9', (Arm 2 0), n50', []);
  (n9', (Arm 2 1), n59', []);
  (n10', (Disarm 0), n10', []);
  (n10', (Disarm 1), n5', []);
  (n10', (Disarm 2), n30', []);
  (n10', (Expire 0), n30', [(Expired 2)]);
  (n10', (Expire 1), n16', [(Expired 1)]);
  (n10', (Arm 0 0), n47', []);
  (n10', (Arm 0 1), n50', []);
  (n10', (Arm 1 0), n52', []);
  (n10', (Arm 1 1), n10', []);
  (n10', (Arm 2 0), n10', []);
  (n10', (Arm 2 1), n34', []);
  (n11', (Disarm 0), n11', []);
  (n11', (Disarm 1), n17', []);
  (n11', (Disarm 2), n15', []);
  (n11', (Expire 0), n11', []);
  (n11', (Expire 1), n17', [(Expired 1)]);
  (n11', (Arm 0 0), n48', []);
  (n11', (Arm 0 1), n59', []);
  (n11', (Arm 1 0), n61', []);
  (n11', (Arm 1 1), n11', []);
  (n11', (Arm 2 0), n10', []);
  (n11', (Arm 2 1), n11', []);
  (n12', (Disarm 0), n26', []);
  (n12', (Disarm 1), n12', []);
  (n12', (Disarm 2), n12', []);
  (n12', (Expire 0), n26', [(Expired 0)]);
  (n12', (Expire 1), n26', [(Expired 0)]);
  (n12', (Arm 0 0), n12', []);
  (n12', (Arm 0 1), n21', []);
  (n12', (Arm 1 0), n41', []);
  (n12', (Arm 1 1), n38', []);
  (n12', (Arm 2 0), n37', []);
  (n12', (Arm 2 1), n32', []);
  (n13', (Disarm 0), n7', []);
  (n13', (Disarm 1), n13', []);
  (n13', (Disarm 2), n13', []);
  (n13', (Expire 0), n2', []);
  (n13', (Expire 1), n7', [(Expired 0)]);
  (n13', (Arm 0 0), n12', []);
  (n13', (Arm 0 1), n13', []);
  (n13', (Arm 1 0), n27', []);
  (n13', (Arm 1 1), n60', []);
  (n13', (Arm 2 0), n28', []);
  (n13', (Arm 2 1), n55', []);
  (n14', (Disarm 0), n14', []);
  (n14', (Disarm 1), n26', []);
  (n14', (Disarm 2), n14', []);
  (n14', (Expire 0), n26', [(Expired 1)]);
  (n14', (Expire 1), n26', [(Expired 1)]);
  (n14', (Arm 0 0), n41', []);
  (n14', (Arm 0 1), n27', []);
  (n14', (Arm 1 0), n14', []);
  (n14', (Arm 1 1), n30', []);
  (n14', (Arm 2 0), n46', []);
  (n14', (Arm 2 1), n33', []);
  (n15', (Disarm 0), n15', []);
  (n15', (Disarm 1), n7', []);
  (n15', (Disarm 2), n15', []);
  (n15', (Expire 0), n4', []);
  (n15', (Expire 1), n7', [(Expired 1)]);
  (n15', (Arm 0 0), n38', []);
  (n15', (Arm 0 1), n60', []);
  (n15', (Arm 1 0), n14', []);
  (n15', (Arm 1 1), n15', []);
  (n15', (Arm 2 0), n43', []);
  (n15', (Arm 2 1), n56', []);
  (n16', (Disarm 0), n16', []);
  (n16', (Disarm 1), n16', []);
  (n16', (Disarm 2), n26', []);
  (n16', (Expire 0), n26', [(Expired 2)]);
  (n16', (Expire 1), n26', [(Expired 2)]);
  (n16', (Arm 0 0), n37', []);
  (n16', (Arm 0 1), n28', []);
  (n16', (Arm 1 0), n46', []);
  (n16', (Arm 1 1), n43', []);
  (n16', (Arm 2 0), n16', []);
  (n16', (Arm 2 1), n31', []);
  (n17', (Disarm 0), n17', []);
  (n17', (Disarm 1), n17', []);
  (n17', (Disarm 2), n7', []);
  (n17', (Expire 0), n6', []);
  (n17', (Expire 1), n7', [(Expired 2)]);
  (n17', (Arm 0 0), n32', []);
  (n17', (Arm 0 1), n55', []);
  (n17', (Arm 1 0), n33', []);
  (n17', (Arm 1 1), n56', []);
  (n17', (Arm 2 0), n16', []);
  (n17', (Arm 2 1), n17', []);
  (n18', (Disarm 0), n3', []);
  (n18', (Disarm 1), n21', [])].

(* List 3: Step on a node and an event *)
Definition steps3' : list (Node * Event * Node * list Message) := [
  (n18', (Disarm 2), n18', []);
  (n18', (Expire 0), n21', [(Expired 1)]);
  (n18', (Expire 1), n14', [(Expired 0)]);
  (n18', (Arm 0 0), n22', []);
  (n18', (Arm 0 1), n18', []);
  (n18', (Arm 1 0), n18', []);
  (n18', (Arm 1 1), n23', []);
  (n18', (Arm 2 0), n24', []);
  (n18', (Arm 2 1), n25', []);
  (n19', (Disarm 0), n5', []);
  (n19', (Disarm 1), n19', []);
  (n19', (Disarm 2), n21', []);
  (n19', (Expire 0), n21', [(Expired 2)]);
  (n19', (Expire 1), n16', [(Expired 0)]);
  (n19', (Arm 0 0), n49', []);
  (n19', (Arm 0 1), n19', []);
  (n19', (Arm 1 0), n24', []);
  (n19', (Arm 1 1), n50', []);
  (n19', (Arm 2 0), n19', []);
  (n19', (Arm 2 1), n29', []);
  (n20', (Disarm 0), n17', []);
  (n20', (Disarm 1), n20', []);
  (n20', (Disarm 2), n13', []);
  (n20', (Expire 0), n20', []);
  (n20', (Expire 1), n17', [(Expired 0)]);
  (n20', (Arm 0 0), n58', []);
  (n20', (Arm 0 1), n20', []);
  (n20', (Arm 1 0), n25', []);
  (n20', (Arm 1 1), n59', []);
  (n20', (Arm 2 0), n19', []);
  (n20', (Arm 2 1), n20', []);
  (n21', (Disarm 0), n26', []);
  (n21', (Disarm 1), n21', []);
  (n21', (Disarm 2), n21', []);
  (n21', (Expire 0), n2', []);
  (n21', (Expire 1), n7', [(Expired 0)]);
  (n21', (Arm 0 0), n12', []);
  (n21', (Arm 0 1), n21', []);
  (n21', (Arm 1 0), n27', []);
  (n21', (Arm 1 1), n23', []);
  (n21', (Arm 2 0), n28', []);
  (n21', (Arm 2 1), n29', []);
  (n22', (Disarm 0), n14', []);
  (n22', (Disarm 1), n12', []);
  (n22', (Disarm 2), n22', []);
  (n22', (Expire 0), n14', [(Expired 0)]);
  (n22', (Expire 1), n14', [(Expired 0)]);
  (n22', (Arm 0 0), n22', []);
  (n22', (Arm 0 1), n27', []);
  (n22', (Arm 1 0), n22', []);
  (n22', (Arm 1 1), n38', []);
  (n22', (Arm 2 0), n39', []);
  (n22', (Arm 2 1), n40', []);
  (n23', (Disarm 0), n30', []);
  (n23', (Disarm 1), n21', []);
  (n23', (Disarm 2), n23', []);
  (n23', (Expire 0), n9', []);
  (n23', (Expire 1), n15', [(Expired 0)]);
  (n23', (Arm 0 0), n38', []);
  (n23', (Arm 0 1), n23', []);
  (n23', (Arm 1 0), n27', []);
  (n23', (Arm 1 1), n23', []);
  (n23', (Arm 2 0), n44', []);
  (n23', (Arm 2 1), n51', []);
  (n24', (Disarm 0), n52', []);
  (n24', (Disarm 1), n28', []);
  (n24', (Disarm 2), n27', []);
  (n24', (Expire 0), n28', [(Expired 1)]);
  (n24', (Expire 1), n46', [(Expired 0)]);
  (n24', (Arm 0 0), n39', []);
  (n24', (Arm 0 1), n24', []);
  (n24', (Arm 1 0), n24', []);
  (n24', (Arm 1 1), n44', []);
  (n24', (Arm 2 0), n24', []);
  (n24', (Arm 2 1), n53', []);
  (n25', (Disarm 0), n61', []);
  (n25', (Disarm 1), n29', []);
  (n25', (Disarm 2), n18', []);
  (n25', (Expire 0), n29', [(Expired 1)]);
  (n25', (Expire 1), n33', [(Expired 0)]);
  (n25', (Arm 0 0), n40', []);
  (n25', (Arm 0 1), n25', []);
  (n25', (Arm 1 0), n25', []);
  (n25', (Arm 1 1), n51', []);
  (n25', (Arm 2 0), n24', []);
  (n25', (Arm 2 1), n25', []);
  (n26', (Disarm 0), n26', []);
  (n26', (Disarm 1), n26', []);
  (n26', (Disarm 2), n26', []);
  (n26', (Expire 0), n0', []);
  (n26', (Expire 1), n0', []);
  (n26', (Arm 0 0), n12', []);
  (n26', (Arm 0 1), n21', []);
  (n26', (Arm 1 0), n14', []);
  (n26', (Arm 1 1), n30', []);
  (n26', (Arm 2 0), n16', []);
  (n26', (Arm 2 1), n31', []);
  (n27', (Disarm 0), n14', []);
  (n27', (Disarm 1), n21', []);
  (n27', (Disarm 2), n27', [])].

(* List 4: Step on a node and an event *)
Definition steps4' : list (Node * Event * Node * list Message) := [
  (n27', (Expire 0), n21', [(Expired 1)]);
  (n27', (Expire 1), n14', [(Expired 0)]);
  (n27', (Arm 0 0), n41', []);
  (n27', (Arm 0 1), n27', []);
  (n27', (Arm 1 0), n27', []);
  (n27', (Arm 1 1), n23', []);
  (n27', (Arm 2 0), n54', []);
  (n27', (Arm 2 1), n53', []);
  (n28', (Disarm 0), n16', []);
  (n28', (Disarm 1), n28', []);
  (n28', (Disarm 2), n21', []);
  (n28', (Expire 0), n21', [(Expired 2)]);
  (n28', (Expire 1), n16', [(Expired 0)]);
  (n28', (Arm 0 0), n37', []);
  (n28', (Arm 0 1), n28', []);
  (n28', (Arm 1 0), n54', []);
  (n28', (Arm 1 1), n44', []);
  (n28', (Arm 2 0), n28', []);
  (n28', (Arm 2 1), n29', []);
  (n29', (Disarm 0), n31', []);
  (n29', (Disarm 1), n29', []);
  (n29', (Disarm 2), n21', []);
  (n29', (Expire 0), n20', []);
  (n29', (Expire 1), n17', [(Expired 0)]);
  (n29', (Arm 0 0), n32', []);
  (n29', (Arm 0 1), n29', []);
  (n29', (Arm 1 0), n53', []);
  (n29', (Arm 1 1), n51', []);
  (n29', (Arm 2 0), n28', []);
  (n29', (Arm 2 1), n29', []);
  (n30', (Disarm 0), n30', []);
  (n30', (Disarm 1), n26', []);
  (n30', (Disarm 2), n30', []);
  (n30', (Expire 0), n4', []);
  (n30', (Expire 1), n7', [(Expired 1)]);
  (n30', (Arm 0 0), n38', []);
  (n30', (Arm 0 1), n23', []);
  (n30', (Arm 1 0), n14', []);
  (n30', (Arm 1 1), n30', []);
  (n30', (Arm 2 0), n43', []);
  (n30', (Arm 2 1), n34', []);
  (n31', (Disarm 0), n31', []);
  (n31', (Disarm 1), n31', []);
  (n31', (Disarm 2), n26', []);
  (n31', (Expire 0), n6', []);
  (n31', (Expire 1), n7', [(Expired 2)]);
  (n31', (Arm 0 0), n32', []);
  (n31', (Arm 0 1), n29', []);
  (n31', (Arm 1 0), n33', []);
  (n31', (Arm 1 1), n34', []);
  (n31', (Arm 2 0), n16', []);
  (n31', (Arm 2 1), n31', []);
  (n32', (Disarm 0), n31', []);
  (n32', (Disarm 1), n32', []);
  (n32', (Disarm 2), n12', []);
  (n32', (Expire 0), n31', [(Expired 0)]);
  (n32', (Expire 1), n31', [(Expired 0)]);
  (n32', (Arm 0 0), n32', []);
  (n32', (Arm 0 1), n29', []);
  (n32', (Arm 1 0), n35', []);
  (n32', (Arm 1 1), n36', []);
  (n32', (Arm 2 0), n37', []);
  (n32', (Arm 2 1), n32', []);
  (n33', (Disarm 0), n33', []);
  (n33', (Disarm 1), n31', []);
  (n33', (Disarm 2), n14', []);
  (n33', (Expire 0), n31', [(Expired 1)]);
  (n33', (Expire 1), n31', [(Expired 1)]);
  (n33', (Arm 0 0), n35', []);
  (n33', (Arm 0 1), n53', []);
  (n33', (Arm 1 0), n33', []);
  (n33', (Arm 1 1), n34', []);
  (n33', (Arm 2 0), n46', []);
  (n33', (Arm 2 1), n33', []);
  (n34', (Disarm 0), n34', []);
  (n34', (Disarm 1), n31', []);
  (n34', (Disarm 2), n30', []);
  (n34', (Expire 0), n11', []);
  (n34', (Expire 1), n17', [(Expired 1)]);
  (n34', (Arm 0 0), n36', []);
  (n34', (Arm 0 1), n51', []);
  (n34', (Arm 1 0), n33', []);
  (n34', (Arm 1 1), n34', []);
  (n34', (Arm 2 0), n43', []);
  (n34', (Arm 2 1), n34', []);
  (n35', (Disarm 0), n33', []);
  (n35', (Disarm 1), n32', []);
  (n35', (Disarm 2), n41', []);
  (n35', (Expire 0), n33', [(Expired 0)]);
  (n35', (Expire 1), n33', [(Expired 0)]);
  (n35', (Arm 0 0), n35', []);
  (n35', (Arm 0 1), n53', []);
  (n35', (Arm 1 0), n35', []);
  (n35', (Arm 1 1), n36', []);
  (n35', (Arm 2 0), n45', []);
  (n35', (Arm 2 1), n35', []);
  (n36', (Disarm 0), n34', []);
  (n36', (Disarm 1), n32', []);
  (n36', (Disarm 2), n38', []);
  (n36', (Expire 0), n34', [(Expired 0)])].

(* List 5: Step on a node and an event *)
Definition steps5' : list (Node * Event * Node * list Message) := [
  (n36', (Expire 1), n34', [(Expired 0)]);
  (n36', (Arm 0 0), n36', []);
  (n36', (Arm 0 1), n51', []);
  (n36', (Arm 1 0), n35', []);
  (n36', (Arm 1 1), n36', []);
  (n36', (Arm 2 0), n42', []);
  (n36', (Arm 2 1), n36', []);
  (n37', (Disarm 0), n16', []);
  (n37', (Disarm 1), n37', []);
  (n37', (Disarm 2), n12', []);
  (n37', (Expire 0), n16', [(Expired 0)]);
  (n37', (Expire 1), n16', [(Expired 0)]);
  (n37', (Arm 0 0), n37', []);
  (n37', (Arm 0 1), n28', []);
  (n37', (Arm 1 0), n45', []);
  (n37', (Arm 1 1), n42', []);
  (n37', (Arm 2 0), n37', []);
  (n37', (Arm 2 1), n32', []);
  (n38', (Disarm 0), n30', []);
  (n38', (Disarm 1), n12', []);
  (n38', (Disarm 2), n38', []);
  (n38', (Expire 0), n30', [(Expired 0)]);
  (n38', (Expire 1), n30', [(Expired 0)]);
  (n38', (Arm 0 0), n38', []);
  (n38', (Arm 0 1), n23', []);
  (n38', (Arm 1 0), n41', []);
  (n38', (Arm 1 1), n38', []);
  (n38', (Arm 2 0), n42', []);
  (n38', (Arm 2 1), n36', []);
  (n39', (Disarm 0), n46', []);
  (n39', (Disarm 1), n37', []);
  (n39', (Disarm 2), n41', []);
  (n39', (Expire 0), n46', [(Expired 0)]);
  (n39', (Expire 1), n46', [(Expired 0)]);
  (n39', (Arm 0 0), n39', []);
  (n39', (Arm 0 1), n54', []);
  (n39', (Arm 1 0), n39', []);
  (n39', (Arm 1 1), n42', []);
  (n39', (Arm 2 0), n39', []);
  (n39', (Arm 2 1), n35', []);
  (n40', (Disarm 0), n33', []);
  (n40', (Disarm 1), n32', []);
  (n40', (Disarm 2), n22', []);
  (n40', (Expire 0), n33', [(Expired 0)]);
  (n40', (Expire 1), n33', [(Expired 0)]);
  (n40', (Arm 0 0), n40', []);
  (n40', (Arm 0 1), n53', []);
  (n40', (Arm 1 0), n40', []);
  (n40', (Arm 1 1), n36', []);
  (n40', (Arm 2 0), n39', []);
  (n40', (Arm 2 1), n40', []);
  (n41', (Disarm 0), n14', []);
  (n41', (Disarm 1), n12', []);
  (n41', (Disarm 2), n41', []);
  (n41', (Expire 0), n14', [(Expired 0)]);
  (n41', (Expire 1), n14', [(Expired 0)]);
  (n41', (Arm 0 0), n41', []);
  (n41', (Arm 0 1), n27', []);
  (n41', (Arm 1 0), n41', []);
  (n41', (Arm 1 1), n38', []);
  (n41', (Arm 2 0), n45', []);
  (n41', (Arm 2 1), n35', []);
  (n42', (Disarm 0), n43', []);
  (n42', (Disarm 1), n37', []);
  (n42', (Disarm 2), n38', []);
  (n42', (Expire 0), n43', [(Expired 0)]);
  (n42', (Expire 1), n43', [(Expired 0)]);
  (n42', (Arm 0 0), n42', []);
  (n42', (Arm 0 1), n44', []);
  (n42', (Arm 1 0), n45', []);
  (n42', (Arm 1 1), n42', []);
  (n42', (Arm 2 0), n42', []);
  (n42', (Arm 2 1), n36', []);
  (n43', (Disarm 0), n43', []);
  (n43', (Disarm 1), n16', []);
  (n43', (Disarm 2), n30', []);
  (n43', (Expire 0), n30', [(Expired 2)]);
  (n43', (Expire 1), n16', [(Expired 1)]);
  (n43', (Arm 0 0), n42', []);
  (n43', (Arm 0 1), n44', []);
  (n43', (Arm 1 0), n46', []);
  (n43', (Arm 1 1), n43', []);
  (n43', (Arm 2 0), n43', []);
  (n43', (Arm 2 1), n34', []);
  (n44', (Disarm 0), n43', []);
  (n44', (Disarm 1), n28', []);
  (n44', (Disarm 2), n23', []);
  (n44', (Expire 0), n23', [(Expired 2)]);
  (n44', (Expire 1), n43', [(Expired 0)]);
  (n44', (Arm 0 0), n42', []);
  (n44', (Arm 0 1), n44', []);
  (n44', (Arm 1 0), n54', []);
  (n44', (Arm 1 1), n44', []);
  (n44', (Arm 2 0), n44', []);
  (n44', (Arm 2 1), n51', []);
  (n45', (Disarm 0), n46', []);
  (n45', (Disarm 1), n37', []);
  (n45', (Disarm 2), n41', []);
  (n45', (Expire 0), n46', [(Expired 0)]);
  (n45', (Expire 1), n46', [(Expired 0)])].

(* List 6: Step on a node and an event *)
Definition steps6' : list (Node * Event * Node * list Message) := [
  (n45', (Arm 0 0), n45', []);
  (n45', (Arm 0 1), n54', []);
  (n45', (Arm 1 0), n45', []);
  (n45', (Arm 1 1), n42', []);
  (n45', (Arm 2 0), n45', []);
  (n45', (Arm 2 1), n35', []);
  (n46', (Disarm 0), n46', []);
  (n46', (Disarm 1), n16', []);
  (n46', (Disarm 2), n14', []);
  (n46', (Expire 0), n16', [(Expired 1)]);
  (n46', (Expire 1), n16', [(Expired 1)]);
  (n46', (Arm 0 0), n45', []);
  (n46', (Arm 0 1), n54', []);
  (n46', (Arm 1 0), n46', []);
  (n46', (Arm 1 1), n43', []);
  (n46', (Arm 2 0), n46', []);
  (n46', (Arm 2 1), n33', []);
  (n47', (Disarm 0), n43', []);
  (n47', (Disarm 1), n49', []);
  (n47', (Disarm 2), n38', []);
  (n47', (Expire 0), n43', [(Expired 0)]);
  (n47', (Expire 1), n43', [(Expired 0)]);
  (n47', (Arm 0 0), n47', []);
  (n47', (Arm 0 1), n44', []);
  (n47', (Arm 1 0), n39', []);
  (n47', (Arm 1 1), n47', []);
  (n47', (Arm 2 0), n47', []);
  (n47', (Arm 2 1), n36', []);
  (n48', (Disarm 0), n34', []);
  (n48', (Disarm 1), n58', []);
  (n48', (Disarm 2), n8', []);
  (n48', (Expire 0), n34', [(Expired 0)]);
  (n48', (Expire 1), n34', [(Expired 0)]);
  (n48', (Arm 0 0), n48', []);
  (n48', (Arm 0 1), n51', []);
  (n48', (Arm 1 0), n40', []);
  (n48', (Arm 1 1), n48', []);
  (n48', (Arm 2 0), n47', []);
  (n48', (Arm 2 1), n48', []);
  (n49', (Disarm 0), n16', []);
  (n49', (Disarm 1), n49', []);
  (n49', (Disarm 2), n12', []);
  (n49', (Expire 0), n16', [(Expired 0)]);
  (n49', (Expire 1), n16', [(Expired 0)]);
  (n49', (Arm 0 0), n49', []);
  (n49', (Arm 0 1), n28', []);
  (n49', (Arm 1 0), n39', []);
  (n49', (Arm 1 1), n47', []);
  (n49', (Arm 2 0), n49', []);
  (n49', (Arm 2 1), n32', []);
  (n50', (Disarm 0), n10', []);
  (n50', (Disarm 1), n19', []);
  (n50', (Disarm 2), n23', []);
  (n50', (Expire 0), n23', [(Expired 2)]);
  (n50', (Expire 1), n43', [(Expired 0)]);
  (n50', (Arm 0 0), n47', []);
  (n50', (Arm 0 1), n50', []);
  (n50', (Arm 1 0), n24', []);
  (n50', (Arm 1 1), n50', []);
  (n50', (Arm 2 0), n50', []);
  (n50', (Arm 2 1), n51', []);
  (n51', (Disarm 0), n34', []);
  (n51', (Disarm 1), n29', []);
  (n51', (Disarm 2), n23', []);
  (n51', (Expire 0), n59', []);
  (n51', (Expire 1), n56', [(Expired 0)]);
  (n51', (Arm 0 0), n36', []);
  (n51', (Arm 0 1), n51', []);
  (n51', (Arm 1 0), n53', []);
  (n51', (Arm 1 1), n51', []);
  (n51', (Arm 2 0), n44', []);
  (n51', (Arm 2 1), n51', []);
  (n52', (Disarm 0), n52', []);
  (n52', (Disarm 1), n16', []);
  (n52', (Disarm 2), n14', []);
  (n52', (Expire 0), n16', [(Expired 1)]);
  (n52', (Expire 1), n16', [(Expired 1)]);
  (n52', (Arm 0 0), n39', []);
  (n52', (Arm 0 1), n24', []);
  (n52', (Arm 1 0), n52', []);
  (n52', (Arm 1 1), n43', []);
  (n52', (Arm 2 0), n52', []);
  (n52', (Arm 2 1), n33', []);
  (n53', (Disarm 0), n33', []);
  (n53', (Disarm 1), n29', []);
  (n53', (Disarm 2), n27', []);
  (n53', (Expire 0), n29', [(Expired 1)]);
  (n53', (Expire 1), n33', [(Expired 0)]);
  (n53', (Arm 0 0), n35', []);
  (n53', (Arm 0 1), n53', []);
  (n53', (Arm 1 0), n53', []);
  (n53', (Arm 1 1), n51', []);
  (n53', (Arm 2 0), n54', []);
  (n53', (Arm 2 1), n53', []);
  (n54', (Disarm 0), n46', []);
  (n54', (Disarm 1), n28', []);
  (n54', (Disarm 2), n27', []);
  (n54', (Expire 0), n28', [(Expired 1)]);
  (n54', (Expire 1), n46', [(Expired 0)]);
  (n54', (Arm 0 0), n45', [])].

(* List 7: Step on a node and an event *)
Definition steps7' : list (Node * Event * Node * list Message) := [
  (n54', (Arm 0 1), n54', []);
  (n54', (Arm 1 0), n54', []);
  (n54', (Arm 1 1), n44', []);
  (n54', (Arm 2 0), n54', []);
  (n54', (Arm 2 1), n53', []);
  (n55', (Disarm 0), n17', []);
  (n55', (Disarm 1), n55', []);
  (n55', (Disarm 2), n13', []);
  (n55', (Expire 0), n20', []);
  (n55', (Expire 1), n17', [(Expired 0)]);
  (n55', (Arm 0 0), n32', []);
  (n55', (Arm 0 1), n55', []);
  (n55', (Arm 1 0), n53', []);
  (n55', (Arm 1 1), n57', []);
  (n55', (Arm 2 0), n28', []);
  (n55', (Arm 2 1), n55', []);
  (n56', (Disarm 0), n56', []);
  (n56', (Disarm 1), n17', []);
  (n56', (Disarm 2), n15', []);
  (n56', (Expire 0), n11', []);
  (n56', (Expire 1), n17', [(Expired 1)]);
  (n56', (Arm 0 0), n36', []);
  (n56', (Arm 0 1), n57', []);
  (n56', (Arm 1 0), n33', []);
  (n56', (Arm 1 1), n56', []);
  (n56', (Arm 2 0), n43', []);
  (n56', (Arm 2 1), n56', []);
  (n57', (Disarm 0), n56', []);
  (n57', (Disarm 1), n55', []);
  (n57', (Disarm 2), n60', []);
  (n57', (Expire 0), n59', []);
  (n57', (Expire 1), n56', [(Expired 0)]);
  (n57', (Arm 0 0), n36', []);
  (n57', (Arm 0 1), n57', []);
  (n57', (Arm 1 0), n53', []);
  (n57', (Arm 1 1), n57', []);
  (n57', (Arm 2 0), n44', []);
  (n57', (Arm 2 1), n57', []);
  (n58', (Disarm 0), n31', []);
  (n58', (Disarm 1), n58', []);
  (n58', (Disarm 2), n1', []);
  (n58', (Expire 0), n31', [(Expired 0)]);
  (n58', (Expire 1), n31', [(Expired 0)]);
  (n58', (Arm 0 0), n58', []);
  (n58', (Arm 0 1), n29', []);
  (n58', (Arm 1 0), n40', []);
  (n58', (Arm 1 1), n48', []);
  (n58', (Arm 2 0), n49', []);
  (n58', (Arm 2 1), n58', []);
  (n59', (Disarm 0), n56', []);
  (n59', (Disarm 1), n55', []);
  (n59', (Disarm 2), n60', []);
  (n59', (Expire 0), n59', []);
  (n59', (Expire 1), n56', [(Expired 0)]);
  (n59', (Arm 0 0), n48', []);
  (n59', (Arm 0 1), n59', []);
  (n59', (Arm 1 0), n25', []);
  (n59', (Arm 1 1), n59', []);
  (n59', (Arm 2 0), n50', []);
  (n59', (Arm 2 1), n59', []);
  (n60', (Disarm 0), n15', []);
  (n60', (Disarm 1), n13', []);
  (n60', (Disarm 2), n60', []);
  (n60', (Expire 0), n9', []);
  (n60', (Expire 1), n15', [(Expired 0)]);
  (n60', (Arm 0 0), n38', []);
  (n60', (Arm 0 1), n60', []);
  (n60', (Arm 1 0), n27', []);
  (n60', (Arm 1 1), n60', []);
  (n60', (Arm 2 0), n44', []);
  (n60', (Arm 2 1), n57', []);
  (n61', (Disarm 0), n61', []);
  (n61', (Disarm 1), n31', []);
  (n61', (Disarm 2), n3', []);
  (n61', (Expire 0), n31', [(Expired 1)]);
  (n61', (Expire 1), n31', [(Expired 1)]);
  (n61', (Arm 0 0), n40', []);
  (n61', (Arm 0 1), n25', []);
  (n61', (Arm 1 0), n61', []);
  (n61', (Arm 1 1), n34', []);
  (n61', (Arm 2 0), n52', []);
  (n61', (Arm 2 1), n61', []);
  (n62', (Disarm 0), n63', []);
  (n62', (Disarm 1), n64', []);
  (n62', (Disarm 2), n62', []);
  (n62', (Expire 0), n62', []);
  (n62', (Expire 1), n65', [(Expired 0)]);
  (n62', (Arm 0 0), n22', []);
  (n62', (Arm 0 1), n66', []);
  (n62', (Arm 1 0), n22', []);
  (n62', (Arm 1 1), n67', []);
  (n62', (Arm 2 0), n39', []);
  (n62', (Arm 2 1), n68', []);
  (n63', (Disarm 0), n63', []);
  (n63', (Disarm 1), n77', []);
  (n63', (Disarm 2), n63', []);
  (n63', (Expire 0), n63', []);
  (n63', (Expire 1), n7', [(Expired 1)]);
  (n63', (Arm 0 0), n22', []);
  (n63', (Arm 0 1), n66', [])].

(* List 8: Step on a node and an event *)
Definition steps8' : list (Node * Event * Node * list Message) := [
  (n63', (Arm 1 0), n3', []);
  (n63', (Arm 1 1), n4', []);
  (n63', (Arm 2 0), n52', []);
  (n63', (Arm 2 1), n101', []);
  (n64', (Disarm 0), n77', []);
  (n64', (Disarm 1), n64', []);
  (n64', (Disarm 2), n64', []);
  (n64', (Expire 0), n64', []);
  (n64', (Expire 1), n7', [(Expired 0)]);
  (n64', (Arm 0 0), n1', []);
  (n64', (Arm 0 1), n2', []);
  (n64', (Arm 1 0), n22', []);
  (n64', (Arm 1 1), n67', []);
  (n64', (Arm 2 0), n49', []);
  (n64', (Arm 2 1), n134', []);
  (n65', (Disarm 0), n65', []);
  (n65', (Disarm 1), n7', []);
  (n65', (Disarm 2), n65', []);
  (n65', (Expire 0), n26', [(Expired 1)]);
  (n65', (Expire 1), n26', [(Expired 1)]);
  (n65', (Arm 0 0), n41', []);
  (n65', (Arm 0 1), n111', []);
  (n65', (Arm 1 0), n14', []);
  (n65', (Arm 1 1), n15', []);
  (n65', (Arm 2 0), n46', []);
  (n65', (Arm 2 1), n86', []);
  (n66', (Disarm 0), n65', []);
  (n66', (Disarm 1), n2', []);
  (n66', (Disarm 2), n66', []);
  (n66', (Expire 0), n66', []);
  (n66', (Expire 1), n65', [(Expired 0)]);
  (n66', (Arm 0 0), n22', []);
  (n66', (Arm 0 1), n66', []);
  (n66', (Arm 1 0), n18', []);
  (n66', (Arm 1 1), n9', []);
  (n66', (Arm 2 0), n24', []);
  (n66', (Arm 2 1), n92', []);
  (n67', (Disarm 0), n4', []);
  (n67', (Disarm 1), n110', []);
  (n67', (Disarm 2), n67', []);
  (n67', (Expire 0), n67', []);
  (n67', (Expire 1), n15', [(Expired 0)]);
  (n67', (Arm 0 0), n8', []);
  (n67', (Arm 0 1), n9', []);
  (n67', (Arm 1 0), n22', []);
  (n67', (Arm 1 1), n67', []);
  (n67', (Arm 2 0), n47', []);
  (n67', (Arm 2 1), n93', []);
  (n68', (Disarm 0), n101', []);
  (n68', (Disarm 1), n134', []);
  (n68', (Disarm 2), n109', []);
  (n68', (Expire 0), n68', []);
  (n68', (Expire 1), n86', [(Expired 0)]);
  (n68', (Arm 0 0), n40', []);
  (n68', (Arm 0 1), n92', []);
  (n68', (Arm 1 0), n40', []);
  (n68', (Arm 1 1), n93', []);
  (n68', (Arm 2 0), n39', []);
  (n68', (Arm 2 1), n68', []);
  (n69', (Disarm 0), n69', []);
  (n69', (Disarm 1), n69', []);
  (n69', (Disarm 2), n0', []);
  (n69', (Expire 0), n69', []);
  (n69', (Expire 1), n69', []);
  (n69', (Arm 0 0), n58', []);
  (n69', (Arm 0 1), n20', []);
  (n69', (Arm 1 0), n61', []);
  (n69', (Arm 1 1), n11', []);
  (n69', (Arm 2 0), n5', []);
  (n69', (Arm 2 1), n6', []);
  (n70', (Disarm 0), n70', []);
  (n70', (Disarm 1), n70', []);
  (n70', (Disarm 2), n71', []);
  (n70', (Expire 0), n70', []);
  (n70', (Expire 1), n26', [(Expired 2)]);
  (n70', (Arm 0 0), n58', []);
  (n70', (Arm 0 1), n72', []);
  (n70', (Arm 1 0), n61', []);
  (n70', (Arm 1 1), n73', []);
  (n70', (Arm 2 0), n5', []);
  (n70', (Arm 2 1), n70', []);
  (n71', (Disarm 0), n71', []);
  (n71', (Disarm 1), n71', []);
  (n71', (Disarm 2), n71', []);
  (n71', (Expire 0), n71', []);
  (n71', (Expire 1), n71', []);
  (n71', (Arm 0 0), n1', []);
  (n71', (Arm 0 1), n84', []);
  (n71', (Arm 1 0), n3', []);
  (n71', (Arm 1 1), n83', []);
  (n71', (Arm 2 0), n5', []);
  (n71', (Arm 2 1), n70', []);
  (n72', (Disarm 0), n70', []);
  (n72', (Disarm 1), n72', []);
  (n72', (Disarm 2), n84', []);
  (n72', (Expire 0), n72', []);
  (n72', (Expire 1), n31', [(Expired 0)]);
  (n72', (Arm 0 0), n58', []);
  (n72', (Arm 0 1), n72', []);
  (n72', (Arm 1 0), n25', [])].

(* List 9: Step on a node and an event *)
Definition steps9' : list (Node * Event * Node * list Message) := [
  (n72', (Arm 1 1), n85', []);
  (n72', (Arm 2 0), n19', []);
  (n72', (Arm 2 1), n72', []);
  (n73', (Disarm 0), n73', []);
  (n73', (Disarm 1), n70', []);
  (n73', (Disarm 2), n83', []);
  (n73', (Expire 0), n73', []);
  (n73', (Expire 1), n31', [(Expired 1)]);
  (n73', (Arm 0 0), n48', []);
  (n73', (Arm 0 1), n85', []);
  (n73', (Arm 1 0), n61', []);
  (n73', (Arm 1 1), n73', []);
  (n73', (Arm 2 0), n10', []);
  (n73', (Arm 2 1), n73', []);
  (n74', (Disarm 0), n75', []);
  (n74', (Disarm 1), n74', []);
  (n74', (Disarm 2), n74', []);
  (n74', (Expire 0), n2', []);
  (n74', (Expire 1), n7', [(Expired 0)]);
  (n74', (Arm 0 0), n12', []);
  (n74', (Arm 0 1), n13', []);
  (n74', (Arm 1 0), n27', []);
  (n74', (Arm 1 1), n60', []);
  (n74', (Arm 2 0), n28', []);
  (n74', (Arm 2 1), n55', []);
  (n75', (Disarm 0), n75', []);
  (n75', (Disarm 1), n75', []);
  (n75', (Disarm 2), n75', []);
  (n75', (Expire 0), n0', []);
  (n75', (Expire 1), n0', []);
  (n75', (Arm 0 0), n12', []);
  (n75', (Arm 0 1), n13', []);
  (n75', (Arm 1 0), n14', []);
  (n75', (Arm 1 1), n15', []);
  (n75', (Arm 2 0), n16', []);
  (n75', (Arm 2 1), n17', []);
  (n76', (Disarm 0), n76', []);
  (n76', (Disarm 1), n76', []);
  (n76', (Disarm 2), n77', []);
  (n76', (Expire 0), n76', []);
  (n76', (Expire 1), n7', [(Expired 2)]);
  (n76', (Arm 0 0), n49', []);
  (n76', (Arm 0 1), n78', []);
  (n76', (Arm 1 0), n52', []);
  (n76', (Arm 1 1), n79', []);
  (n76', (Arm 2 0), n5', []);
  (n76', (Arm 2 1), n6', []);
  (n77', (Disarm 0), n77', []);
  (n77', (Disarm 1), n77', []);
  (n77', (Disarm 2), n77', []);
  (n77', (Expire 0), n77', []);
  (n77', (Expire 1), n77', []);
  (n77', (Arm 0 0), n1', []);
  (n77', (Arm 0 1), n2', []);
  (n77', (Arm 1 0), n3', []);
  (n77', (Arm 1 1), n4', []);
  (n77', (Arm 2 0), n5', []);
  (n77', (Arm 2 1), n6', []);
  (n78', (Disarm 0), n106', []);
  (n78', (Disarm 1), n78', []);
  (n78', (Disarm 2), n2', []);
  (n78', (Expire 0), n78', []);
  (n78', (Expire 1), n106', [(Expired 0)]);
  (n78', (Arm 0 0), n49', []);
  (n78', (Arm 0 1), n78', []);
  (n78', (Arm 1 0), n24', []);
  (n78', (Arm 1 1), n108', []);
  (n78', (Arm 2 0), n19', []);
  (n78', (Arm 2 1), n20', []);
  (n79', (Disarm 0), n79', []);
  (n79', (Disarm 1), n106', []);
  (n79', (Disarm 2), n4', []);
  (n79', (Expire 0), n79', []);
  (n79', (Expire 1), n106', [(Expired 1)]);
  (n79', (Arm 0 0), n47', []);
  (n79', (Arm 0 1), n108', []);
  (n79', (Arm 1 0), n52', []);
  (n79', (Arm 1 1), n79', []);
  (n79', (Arm 2 0), n10', []);
  (n79', (Arm 2 1), n11', []);
  (n80', (Disarm 0), n80', []);
  (n80', (Disarm 1), n69', []);
  (n80', (Disarm 2), n81', []);
  (n80', (Expire 0), n80', []);
  (n80', (Expire 1), n80', []);
  (n80', (Arm 0 0), n48', []);
  (n80', (Arm 0 1), n59', []);
  (n80', (Arm 1 0), n61', []);
  (n80', (Arm 1 1), n11', []);
  (n80', (Arm 2 0), n10', []);
  (n80', (Arm 2 1), n11', []);
  (n81', (Disarm 0), n81', []);
  (n81', (Disarm 1), n0', []);
  (n81', (Disarm 2), n81', []);
  (n81', (Expire 0), n81', []);
  (n81', (Expire 1), n81', []);
  (n81', (Arm 0 0), n8', []);
  (n81', (Arm 0 1), n9', []);
  (n81', (Arm 1 0), n3', []);
  (n81', (Arm 1 1), n4', [])].

(* List 10: Step on a node and an event *)
Definition steps10' : list (Node * Event * Node * list Message) := [
  (n81', (Arm 2 0), n10', []);
  (n81', (Arm 2 1), n11', []);
  (n82', (Disarm 0), n83', []);
  (n82', (Disarm 1), n84', []);
  (n82', (Disarm 2), n82', []);
  (n82', (Expire 0), n82', []);
  (n82', (Expire 1), n30', [(Expired 0)]);
  (n82', (Arm 0 0), n8', []);
  (n82', (Arm 0 1), n82', []);
  (n82', (Arm 1 0), n18', []);
  (n82', (Arm 1 1), n82', []);
  (n82', (Arm 2 0), n50', []);
  (n82', (Arm 2 1), n85', []);
  (n83', (Disarm 0), n83', []);
  (n83', (Disarm 1), n71', []);
  (n83', (Disarm 2), n83', []);
  (n83', (Expire 0), n83', []);
  (n83', (Expire 1), n26', [(Expired 1)]);
  (n83', (Arm 0 0), n8', []);
  (n83', (Arm 0 1), n82', []);
  (n83', (Arm 1 0), n3', []);
  (n83', (Arm 1 1), n83', []);
  (n83', (Arm 2 0), n10', []);
  (n83', (Arm 2 1), n73', []);
  (n84', (Disarm 0), n71', []);
  (n84', (Disarm 1), n84', []);
  (n84', (Disarm 2), n84', []);
  (n84', (Expire 0), n84', []);
  (n84', (Expire 1), n26', [(Expired 0)]);
  (n84', (Arm 0 0), n1', []);
  (n84', (Arm 0 1), n84', []);
  (n84', (Arm 1 0), n18', []);
  (n84', (Arm 1 1), n82', []);
  (n84', (Arm 2 0), n19', []);
  (n84', (Arm 2 1), n72', []);
  (n85', (Disarm 0), n73', []);
  (n85', (Disarm 1), n72', []);
  (n85', (Disarm 2), n82', []);
  (n85', (Expire 0), n85', []);
  (n85', (Expire 1), n34', [(Expired 0)]);
  (n85', (Arm 0 0), n48', []);
  (n85', (Arm 0 1), n85', []);
  (n85', (Arm 1 0), n25', []);
  (n85', (Arm 1 1), n85', []);
  (n85', (Arm 2 0), n50', []);
  (n85', (Arm 2 1), n85', []);
  (n86', (Disarm 0), n86', []);
  (n86', (Disarm 1), n17', []);
  (n86', (Disarm 2), n65', []);
  (n86', (Expire 0), n31', [(Expired 1)]);
  (n86', (Expire 1), n31', [(Expired 1)]);
  (n86', (Arm 0 0), n35', []);
  (n86', (Arm 0 1), n87', []);
  (n86', (Arm 1 0), n33', []);
  (n86', (Arm 1 1), n56', []);
  (n86', (Arm 2 0), n46', []);
  (n86', (Arm 2 1), n86', []);
  (n87', (Disarm 0), n86', []);
  (n87', (Disarm 1), n55', []);
  (n87', (Disarm 2), n111', []);
  (n87', (Expire 0), n29', [(Expired 1)]);
  (n87', (Expire 1), n33', [(Expired 0)]);
  (n87', (Arm 0 0), n35', []);
  (n87', (Arm 0 1), n87', []);
  (n87', (Arm 1 0), n53', []);
  (n87', (Arm 1 1), n57', []);
  (n87', (Arm 2 0), n54', []);
  (n87', (Arm 2 1), n87', []);
  (n88', (Disarm 0), n89', []);
  (n88', (Disarm 1), n90', []);
  (n88', (Disarm 2), n91', []);
  (n88', (Expire 0), n88', []);
  (n88', (Expire 1), n88', []);
  (n88', (Arm 0 0), n40', []);
  (n88', (Arm 0 1), n92', []);
  (n88', (Arm 1 0), n40', []);
  (n88', (Arm 1 1), n93', []);
  (n88', (Arm 2 0), n39', []);
  (n88', (Arm 2 1), n68', []);
  (n89', (Disarm 0), n89', []);
  (n89', (Disarm 1), n69', []);
  (n89', (Disarm 2), n95', []);
  (n89', (Expire 0), n89', []);
  (n89', (Expire 1), n89', []);
  (n89', (Arm 0 0), n40', []);
  (n89', (Arm 0 1), n92', []);
  (n89', (Arm 1 0), n61', []);
  (n89', (Arm 1 1), n11', []);
  (n89', (Arm 2 0), n52', []);
  (n89', (Arm 2 1), n101', []);
  (n90', (Disarm 0), n69', []);
  (n90', (Disarm 1), n90', []);
  (n90', (Disarm 2), n133', []);
  (n90', (Expire 0), n90', []);
  (n90', (Expire 1), n90', []);
  (n90', (Arm 0 0), n58', []);
  (n90', (Arm 0 1), n20', []);
  (n90', (Arm 1 0), n40', []);
  (n90', (Arm 1 1), n93', []);
  (n90', (Arm 2 0), n49', [])].

(* List 11: Step on a node and an event *)
Definition steps11' : list (Node * Event * Node * list Message) := [
  (n90', (Arm 2 1), n134', []);
  (n91', (Disarm 0), n95', []);
  (n91', (Disarm 1), n133', []);
  (n91', (Disarm 2), n91', []);
  (n91', (Expire 0), n91', []);
  (n91', (Expire 1), n91', []);
  (n91', (Arm 0 0), n22', []);
  (n91', (Arm 0 1), n66', []);
  (n91', (Arm 1 0), n22', []);
  (n91', (Arm 1 1), n67', []);
  (n91', (Arm 2 0), n39', []);
  (n91', (Arm 2 1), n68', []);
  (n92', (Disarm 0), n86', []);
  (n92', (Disarm 1), n20', []);
  (n92', (Disarm 2), n111', []);
  (n92', (Expire 0), n92', []);
  (n92', (Expire 1), n86', [(Expired 0)]);
  (n92', (Arm 0 0), n40', []);
  (n92', (Arm 0 1), n92', []);
  (n92', (Arm 1 0), n25', []);
  (n92', (Arm 1 1), n59', []);
  (n92', (Arm 2 0), n24', []);
  (n92', (Arm 2 1), n92', []);
  (n93', (Disarm 0), n11', []);
  (n93', (Disarm 1), n129', []);
  (n93', (Disarm 2), n112', []);
  (n93', (Expire 0), n93', []);
  (n93', (Expire 1), n56', [(Expired 0)]);
  (n93', (Arm 0 0), n48', []);
  (n93', (Arm 0 1), n59', []);
  (n93', (Arm 1 0), n40', []);
  (n93', (Arm 1 1), n93', []);
  (n93', (Arm 2 0), n47', []);
  (n93', (Arm 2 1), n93', []);
  (n94', (Disarm 0), n95', []);
  (n94', (Disarm 1), n96', []);
  (n94', (Disarm 2), n94', []);
  (n94', (Expire 0), n94', []);
  (n94', (Expire 1), n94', []);
  (n94', (Arm 0 0), n22', []);
  (n94', (Arm 0 1), n66', []);
  (n94', (Arm 1 0), n18', []);
  (n94', (Arm 1 1), n9', []);
  (n94', (Arm 2 0), n24', []);
  (n94', (Arm 2 1), n92', []);
  (n95', (Disarm 0), n95', []);
  (n95', (Disarm 1), n0', []);
  (n95', (Disarm 2), n95', []);
  (n95', (Expire 0), n95', []);
  (n95', (Expire 1), n95', []);
  (n95', (Arm 0 0), n22', []);
  (n95', (Arm 0 1), n66', []);
  (n95', (Arm 1 0), n3', []);
  (n95', (Arm 1 1), n4', []);
  (n95', (Arm 2 0), n52', []);
  (n95', (Arm 2 1), n101', []);
  (n96', (Disarm 0), n0', []);
  (n96', (Disarm 1), n96', []);
  (n96', (Disarm 2), n96', []);
  (n96', (Expire 0), n96', []);
  (n96', (Expire 1), n96', []);
  (n96', (Arm 0 0), n1', []);
  (n96', (Arm 0 1), n2', []);
  (n96', (Arm 1 0), n18', []);
  (n96', (Arm 1 1), n9', []);
  (n96', (Arm 2 0), n19', []);
  (n96', (Arm 2 1), n20', []);
  (n97', (Disarm 0), n98', []);
  (n97', (Disarm 1), n99', []);
  (n97', (Disarm 2), n100', []);
  (n97', (Expire 0), n29', [(Expired 1)]);
  (n97', (Expire 1), n33', [(Expired 0)]);
  (n97', (Arm 0 0), n35', []);
  (n97', (Arm 0 1), n87', []);
  (n97', (Arm 1 0), n53', []);
  (n97', (Arm 1 1), n57', []);
  (n97', (Arm 2 0), n54', []);
  (n97', (Arm 2 1), n87', []);
  (n98', (Disarm 0), n98', []);
  (n98', (Disarm 1), n126', []);
  (n98', (Disarm 2), n137', []);
  (n98', (Expire 0), n31', [(Expired 1)]);
  (n98', (Expire 1), n31', [(Expired 1)]);
  (n98', (Arm 0 0), n35', []);
  (n98', (Arm 0 1), n87', []);
  (n98', (Arm 1 0), n33', []);
  (n98', (Arm 1 1), n56', []);
  (n98', (Arm 2 0), n46', []);
  (n98', (Arm 2 1), n86', []);
  (n99', (Disarm 0), n126', []);
  (n99', (Disarm 1), n99', []);
  (n99', (Disarm 2), n74', []);
  (n99', (Expire 0), n20', []);
  (n99', (Expire 1), n17', [(Expired 0)]);
  (n99', (Arm 0 0), n32', []);
  (n99', (Arm 0 1), n55', []);
  (n99', (Arm 1 0), n53', []);
  (n99', (Arm 1 1), n57', []);
  (n99', (Arm 2 0), n28', []);
  (n99', (Arm 2 1), n55', [])].

(* List 12: Step on a node and an event *)
Definition steps12' : list (Node * Event * Node * list Message) := [
  (n100', (Disarm 0), n137', []);
  (n100', (Disarm 1), n74', []);
  (n100', (Disarm 2), n100', []);
  (n100', (Expire 0), n21', [(Expired 1)]);
  (n100', (Expire 1), n14', [(Expired 0)]);
  (n100', (Arm 0 0), n41', []);
  (n100', (Arm 0 1), n111', []);
  (n100', (Arm 1 0), n27', []);
  (n100', (Arm 1 1), n60', []);
  (n100', (Arm 2 0), n54', []);
  (n100', (Arm 2 1), n87', []);
  (n101', (Disarm 0), n101', []);
  (n101', (Disarm 1), n6', []);
  (n101', (Disarm 2), n65', []);
  (n101', (Expire 0), n101', []);
  (n101', (Expire 1), n17', [(Expired 1)]);
  (n101', (Arm 0 0), n40', []);
  (n101', (Arm 0 1), n92', []);
  (n101', (Arm 1 0), n61', []);
  (n101', (Arm 1 1), n11', []);
  (n101', (Arm 2 0), n52', []);
  (n101', (Arm 2 1), n101', []);
  (n102', (Disarm 0), n102', []);
  (n102', (Disarm 1), n102', []);
  (n102', (Disarm 2), n75', []);
  (n102', (Expire 0), n26', [(Expired 2)]);
  (n102', (Expire 1), n26', [(Expired 2)]);
  (n102', (Arm 0 0), n37', []);
  (n102', (Arm 0 1), n103', []);
  (n102', (Arm 1 0), n46', []);
  (n102', (Arm 1 1), n104', []);
  (n102', (Arm 2 0), n16', []);
  (n102', (Arm 2 1), n17', []);
  (n103', (Disarm 0), n106', []);
  (n103', (Disarm 1), n103', []);
  (n103', (Disarm 2), n13', []);
  (n103', (Expire 0), n21', [(Expired 2)]);
  (n103', (Expire 1), n16', [(Expired 0)]);
  (n103', (Arm 0 0), n37', []);
  (n103', (Arm 0 1), n103', []);
  (n103', (Arm 1 0), n54', []);
  (n103', (Arm 1 1), n118', []);
  (n103', (Arm 2 0), n28', []);
  (n103', (Arm 2 1), n55', []);
  (n104', (Disarm 0), n104', []);
  (n104', (Disarm 1), n106', []);
  (n104', (Disarm 2), n15', []);
  (n104', (Expire 0), n30', [(Expired 2)]);
  (n104', (Expire 1), n16', [(Expired 1)]);
  (n104', (Arm 0 0), n42', []);
  (n104', (Arm 0 1), n118', []);
  (n104', (Arm 1 0), n46', []);
  (n104', (Arm 1 1), n104', []);
  (n104', (Arm 2 0), n43', []);
  (n104', (Arm 2 1), n56', []);
  (n105', (Disarm 0), n105', []);
  (n105', (Disarm 1), n76', []);
  (n105', (Disarm 2), n63', []);
  (n105', (Expire 0), n105', []);
  (n105', (Expire 1), n106', [(Expired 1)]);
  (n105', (Arm 0 0), n39', []);
  (n105', (Arm 0 1), n107', []);
  (n105', (Arm 1 0), n52', []);
  (n105', (Arm 1 1), n79', []);
  (n105', (Arm 2 0), n52', []);
  (n105', (Arm 2 1), n101', []);
  (n106', (Disarm 0), n106', []);
  (n106', (Disarm 1), n106', []);
  (n106', (Disarm 2), n7', []);
  (n106', (Expire 0), n26', [(Expired 2)]);
  (n106', (Expire 1), n26', [(Expired 2)]);
  (n106', (Arm 0 0), n37', []);
  (n106', (Arm 0 1), n103', []);
  (n106', (Arm 1 0), n46', []);
  (n106', (Arm 1 1), n104', []);
  (n106', (Arm 2 0), n16', []);
  (n106', (Arm 2 1), n17', []);
  (n107', (Disarm 0), n132', []);
  (n107', (Disarm 1), n78', []);
  (n107', (Disarm 2), n66', []);
  (n107', (Expire 0), n107', []);
  (n107', (Expire 1), n132', [(Expired 0)]);
  (n107', (Arm 0 0), n39', []);
  (n107', (Arm 0 1), n107', []);
  (n107', (Arm 1 0), n24', []);
  (n107', (Arm 1 1), n108', []);
  (n107', (Arm 2 0), n24', []);
  (n107', (Arm 2 1), n92', []);
  (n108', (Disarm 0), n104', []);
  (n108', (Disarm 1), n103', []);
  (n108', (Disarm 2), n9', []);
  (n108', (Expire 0), n108', []);
  (n108', (Expire 1), n104', [(Expired 0)]);
  (n108', (Arm 0 0), n47', []);
  (n108', (Arm 0 1), n108', []);
  (n108', (Arm 1 0), n24', []);
  (n108', (Arm 1 1), n108', []);
  (n108', (Arm 2 0), n50', []);
  (n108', (Arm 2 1), n59', []);
  (n109', (Disarm 0), n65', [])].

(* List 13: Step on a node and an event *)
Definition steps13' : list (Node * Event * Node * list Message) := [
  (n109', (Disarm 1), n110', []);
  (n109', (Disarm 2), n109', []);
  (n109', (Expire 0), n14', [(Expired 0)]);
  (n109', (Expire 1), n14', [(Expired 0)]);
  (n109', (Arm 0 0), n41', []);
  (n109', (Arm 0 1), n111', []);
  (n109', (Arm 1 0), n41', []);
  (n109', (Arm 1 1), n112', []);
  (n109', (Arm 2 0), n45', []);
  (n109', (Arm 2 1), n113', []);
  (n110', (Disarm 0), n7', []);
  (n110', (Disarm 1), n110', []);
  (n110', (Disarm 2), n110', []);
  (n110', (Expire 0), n26', [(Expired 0)]);
  (n110', (Expire 1), n26', [(Expired 0)]);
  (n110', (Arm 0 0), n12', []);
  (n110', (Arm 0 1), n13', []);
  (n110', (Arm 1 0), n41', []);
  (n110', (Arm 1 1), n112', []);
  (n110', (Arm 2 0), n37', []);
  (n110', (Arm 2 1), n129', []);
  (n111', (Disarm 0), n65', []);
  (n111', (Disarm 1), n13', []);
  (n111', (Disarm 2), n111', []);
  (n111', (Expire 0), n21', [(Expired 1)]);
  (n111', (Expire 1), n14', [(Expired 0)]);
  (n111', (Arm 0 0), n41', []);
  (n111', (Arm 0 1), n111', []);
  (n111', (Arm 1 0), n27', []);
  (n111', (Arm 1 1), n60', []);
  (n111', (Arm 2 0), n54', []);
  (n111', (Arm 2 1), n87', []);
  (n112', (Disarm 0), n15', []);
  (n112', (Disarm 1), n110', []);
  (n112', (Disarm 2), n112', []);
  (n112', (Expire 0), n30', [(Expired 0)]);
  (n112', (Expire 1), n30', [(Expired 0)]);
  (n112', (Arm 0 0), n38', []);
  (n112', (Arm 0 1), n60', []);
  (n112', (Arm 1 0), n41', []);
  (n112', (Arm 1 1), n112', []);
  (n112', (Arm 2 0), n42', []);
  (n112', (Arm 2 1), n128', []);
  (n113', (Disarm 0), n86', []);
  (n113', (Disarm 1), n129', []);
  (n113', (Disarm 2), n109', []);
  (n113', (Expire 0), n33', [(Expired 0)]);
  (n113', (Expire 1), n33', [(Expired 0)]);
  (n113', (Arm 0 0), n35', []);
  (n113', (Arm 0 1), n87', []);
  (n113', (Arm 1 0), n35', []);
  (n113', (Arm 1 1), n128', []);
  (n113', (Arm 2 0), n45', []);
  (n113', (Arm 2 1), n113', []);
  (n114', (Disarm 0), n80', []);
  (n114', (Disarm 1), n90', []);
  (n114', (Disarm 2), n115', []);
  (n114', (Expire 0), n114', []);
  (n114', (Expire 1), n114', []);
  (n114', (Arm 0 0), n48', []);
  (n114', (Arm 0 1), n59', []);
  (n114', (Arm 1 0), n40', []);
  (n114', (Arm 1 1), n93', []);
  (n114', (Arm 2 0), n47', []);
  (n114', (Arm 2 1), n93', []);
  (n115', (Disarm 0), n81', []);
  (n115', (Disarm 1), n133', []);
  (n115', (Disarm 2), n115', []);
  (n115', (Expire 0), n115', []);
  (n115', (Expire 1), n115', []);
  (n115', (Arm 0 0), n8', []);
  (n115', (Arm 0 1), n9', []);
  (n115', (Arm 1 0), n22', []);
  (n115', (Arm 1 1), n67', []);
  (n115', (Arm 2 0), n47', []);
  (n115', (Arm 2 1), n93', []);
  (n116', (Disarm 0), n116', []);
  (n116', (Disarm 1), n102', []);
  (n116', (Disarm 2), n117', []);
  (n116', (Expire 0), n30', [(Expired 2)]);
  (n116', (Expire 1), n16', [(Expired 1)]);
  (n116', (Arm 0 0), n42', []);
  (n116', (Arm 0 1), n118', []);
  (n116', (Arm 1 0), n46', []);
  (n116', (Arm 1 1), n104', []);
  (n116', (Arm 2 0), n43', []);
  (n116', (Arm 2 1), n56', []);
  (n117', (Disarm 0), n117', []);
  (n117', (Disarm 1), n75', []);
  (n117', (Disarm 2), n117', []);
  (n117', (Expire 0), n4', []);
  (n117', (Expire 1), n7', [(Expired 1)]);
  (n117', (Arm 0 0), n38', []);
  (n117', (Arm 0 1), n60', []);
  (n117', (Arm 1 0), n14', []);
  (n117', (Arm 1 1), n15', []);
  (n117', (Arm 2 0), n43', []);
  (n117', (Arm 2 1), n56', []);
  (n118', (Disarm 0), n104', []);
  (n118', (Disarm 1), n103', [])].

(* List 14: Step on a node and an event *)
Definition steps14' : list (Node * Event * Node * list Message) := [
  (n118', (Disarm 2), n60', []);
  (n118', (Expire 0), n23', [(Expired 2)]);
  (n118', (Expire 1), n43', [(Expired 0)]);
  (n118', (Arm 0 0), n42', []);
  (n118', (Arm 0 1), n118', []);
  (n118', (Arm 1 0), n54', []);
  (n118', (Arm 1 1), n118', []);
  (n118', (Arm 2 0), n44', []);
  (n118', (Arm 2 1), n57', []);
  (n119', (Disarm 0), n120', []);
  (n119', (Disarm 1), n121', []);
  (n119', (Disarm 2), n115', []);
  (n119', (Expire 0), n119', []);
  (n119', (Expire 1), n119', []);
  (n119', (Arm 0 0), n47', []);
  (n119', (Arm 0 1), n108', []);
  (n119', (Arm 1 0), n39', []);
  (n119', (Arm 1 1), n122', []);
  (n119', (Arm 2 0), n47', []);
  (n119', (Arm 2 1), n93', []);
  (n120', (Disarm 0), n120', []);
  (n120', (Disarm 1), n124', []);
  (n120', (Disarm 2), n81', []);
  (n120', (Expire 0), n120', []);
  (n120', (Expire 1), n120', []);
  (n120', (Arm 0 0), n47', []);
  (n120', (Arm 0 1), n108', []);
  (n120', (Arm 1 0), n52', []);
  (n120', (Arm 1 1), n79', []);
  (n120', (Arm 2 0), n10', []);
  (n120', (Arm 2 1), n11', []);
  (n121', (Disarm 0), n124', []);
  (n121', (Disarm 1), n121', []);
  (n121', (Disarm 2), n133', []);
  (n121', (Expire 0), n121', []);
  (n121', (Expire 1), n121', []);
  (n121', (Arm 0 0), n49', []);
  (n121', (Arm 0 1), n78', []);
  (n121', (Arm 1 0), n39', []);
  (n121', (Arm 1 1), n122', []);
  (n121', (Arm 2 0), n49', []);
  (n121', (Arm 2 1), n134', []);
  (n122', (Disarm 0), n79', []);
  (n122', (Disarm 1), n159', []);
  (n122', (Disarm 2), n67', []);
  (n122', (Expire 0), n122', []);
  (n122', (Expire 1), n104', [(Expired 0)]);
  (n122', (Arm 0 0), n47', []);
  (n122', (Arm 0 1), n108', []);
  (n122', (Arm 1 0), n39', []);
  (n122', (Arm 1 1), n122', []);
  (n122', (Arm 2 0), n47', []);
  (n122', (Arm 2 1), n93', []);
  (n123', (Disarm 0), n124', []);
  (n123', (Disarm 1), n123', []);
  (n123', (Disarm 2), n96', []);
  (n123', (Expire 0), n123', []);
  (n123', (Expire 1), n123', []);
  (n123', (Arm 0 0), n49', []);
  (n123', (Arm 0 1), n78', []);
  (n123', (Arm 1 0), n24', []);
  (n123', (Arm 1 1), n108', []);
  (n123', (Arm 2 0), n19', []);
  (n123', (Arm 2 1), n20', []);
  (n124', (Disarm 0), n124', []);
  (n124', (Disarm 1), n124', []);
  (n124', (Disarm 2), n0', []);
  (n124', (Expire 0), n124', []);
  (n124', (Expire 1), n124', []);
  (n124', (Arm 0 0), n49', []);
  (n124', (Arm 0 1), n78', []);
  (n124', (Arm 1 0), n52', []);
  (n124', (Arm 1 1), n79', []);
  (n124', (Arm 2 0), n5', []);
  (n124', (Arm 2 1), n6', []);
  (n125', (Disarm 0), n126', []);
  (n125', (Disarm 1), n125', []);
  (n125', (Disarm 2), n127', []);
  (n125', (Expire 0), n31', [(Expired 0)]);
  (n125', (Expire 1), n31', [(Expired 0)]);
  (n125', (Arm 0 0), n32', []);
  (n125', (Arm 0 1), n55', []);
  (n125', (Arm 1 0), n35', []);
  (n125', (Arm 1 1), n128', []);
  (n125', (Arm 2 0), n37', []);
  (n125', (Arm 2 1), n129', []);
  (n126', (Disarm 0), n126', []);
  (n126', (Disarm 1), n126', []);
  (n126', (Disarm 2), n75', []);
  (n126', (Expire 0), n6', []);
  (n126', (Expire 1), n7', [(Expired 2)]);
  (n126', (Arm 0 0), n32', []);
  (n126', (Arm 0 1), n55', []);
  (n126', (Arm 1 0), n33', []);
  (n126', (Arm 1 1), n56', []);
  (n126', (Arm 2 0), n16', []);
  (n126', (Arm 2 1), n17', []);
  (n127', (Disarm 0), n75', []);
  (n127', (Disarm 1), n127', []);
  (n127', (Disarm 2), n127', [])].

(* List 15: Step on a node and an event *)
Definition steps15' : list (Node * Event * Node * list Message) := [
  (n127', (Expire 0), n26', [(Expired 0)]);
  (n127', (Expire 1), n26', [(Expired 0)]);
  (n127', (Arm 0 0), n12', []);
  (n127', (Arm 0 1), n13', []);
  (n127', (Arm 1 0), n41', []);
  (n127', (Arm 1 1), n112', []);
  (n127', (Arm 2 0), n37', []);
  (n127', (Arm 2 1), n129', []);
  (n128', (Disarm 0), n56', []);
  (n128', (Disarm 1), n129', []);
  (n128', (Disarm 2), n112', []);
  (n128', (Expire 0), n34', [(Expired 0)]);
  (n128', (Expire 1), n34', [(Expired 0)]);
  (n128', (Arm 0 0), n36', []);
  (n128', (Arm 0 1), n57', []);
  (n128', (Arm 1 0), n35', []);
  (n128', (Arm 1 1), n128', []);
  (n128', (Arm 2 0), n42', []);
  (n128', (Arm 2 1), n128', []);
  (n129', (Disarm 0), n17', []);
  (n129', (Disarm 1), n129', []);
  (n129', (Disarm 2), n110', []);
  (n129', (Expire 0), n31', [(Expired 0)]);
  (n129', (Expire 1), n31', [(Expired 0)]);
  (n129', (Arm 0 0), n32', []);
  (n129', (Arm 0 1), n55', []);
  (n129', (Arm 1 0), n35', []);
  (n129', (Arm 1 1), n128', []);
  (n129', (Arm 2 0), n37', []);
  (n129', (Arm 2 1), n129', []);
  (n130', (Disarm 0), n105', []);
  (n130', (Disarm 1), n131', []);
  (n130', (Disarm 2), n62', []);
  (n130', (Expire 0), n130', []);
  (n130', (Expire 1), n132', [(Expired 0)]);
  (n130', (Arm 0 0), n39', []);
  (n130', (Arm 0 1), n107', []);
  (n130', (Arm 1 0), n39', []);
  (n130', (Arm 1 1), n122', []);
  (n130', (Arm 2 0), n39', []);
  (n130', (Arm 2 1), n68', []);
  (n131', (Disarm 0), n76', []);
  (n131', (Disarm 1), n131', []);
  (n131', (Disarm 2), n64', []);
  (n131', (Expire 0), n131', []);
  (n131', (Expire 1), n106', [(Expired 0)]);
  (n131', (Arm 0 0), n49', []);
  (n131', (Arm 0 1), n78', []);
  (n131', (Arm 1 0), n39', []);
  (n131', (Arm 1 1), n122', []);
  (n131', (Arm 2 0), n49', []);
  (n131', (Arm 2 1), n134', []);
  (n132', (Disarm 0), n132', []);
  (n132', (Disarm 1), n106', []);
  (n132', (Disarm 2), n65', []);
  (n132', (Expire 0), n16', [(Expired 1)]);
  (n132', (Expire 1), n16', [(Expired 1)]);
  (n132', (Arm 0 0), n45', []);
  (n132', (Arm 0 1), n145', []);
  (n132', (Arm 1 0), n46', []);
  (n132', (Arm 1 1), n104', []);
  (n132', (Arm 2 0), n46', []);
  (n132', (Arm 2 1), n86', []);
  (n133', (Disarm 0), n0', []);
  (n133', (Disarm 1), n133', []);
  (n133', (Disarm 2), n133', []);
  (n133', (Expire 0), n133', []);
  (n133', (Expire 1), n133', []);
  (n133', (Arm 0 0), n1', []);
  (n133', (Arm 0 1), n2', []);
  (n133', (Arm 1 0), n22', []);
  (n133', (Arm 1 1), n67', []);
  (n133', (Arm 2 0), n49', []);
  (n133', (Arm 2 1), n134', []);
  (n134', (Disarm 0), n6', []);
  (n134', (Disarm 1), n134', []);
  (n134', (Disarm 2), n110', []);
  (n134', (Expire 0), n134', []);
  (n134', (Expire 1), n17', [(Expired 0)]);
  (n134', (Arm 0 0), n58', []);
  (n134', (Arm 0 1), n20', []);
  (n134', (Arm 1 0), n40', []);
  (n134', (Arm 1 1), n93', []);
  (n134', (Arm 2 0), n49', []);
  (n134', (Arm 2 1), n134', []);
  (n135', (Disarm 0), n120', []);
  (n135', (Disarm 1), n123', []);
  (n135', (Disarm 2), n136', []);
  (n135', (Expire 0), n135', []);
  (n135', (Expire 1), n135', []);
  (n135', (Arm 0 0), n47', []);
  (n135', (Arm 0 1), n108', []);
  (n135', (Arm 1 0), n24', []);
  (n135', (Arm 1 1), n108', []);
  (n135', (Arm 2 0), n50', []);
  (n135', (Arm 2 1), n59', []);
  (n136', (Disarm 0), n81', []);
  (n136', (Disarm 1), n96', []);
  (n136', (Disarm 2), n136', []);
  (n136', (Expire 0), n136', [])].

(* List 16: Step on a node and an event *)
Definition steps16' : list (Node * Event * Node * list Message) := [
  (n136', (Expire 1), n136', []);
  (n136', (Arm 0 0), n8', []);
  (n136', (Arm 0 1), n9', []);
  (n136', (Arm 1 0), n18', []);
  (n136', (Arm 1 1), n9', []);
  (n136', (Arm 2 0), n50', []);
  (n136', (Arm 2 1), n59', []);
  (n137', (Disarm 0), n137', []);
  (n137', (Disarm 1), n75', []);
  (n137', (Disarm 2), n137', []);
  (n137', (Expire 0), n26', [(Expired 1)]);
  (n137', (Expire 1), n26', [(Expired 1)]);
  (n137', (Arm 0 0), n41', []);
  (n137', (Arm 0 1), n111', []);
  (n137', (Arm 1 0), n14', []);
  (n137', (Arm 1 1), n15', []);
  (n137', (Arm 2 0), n46', []);
  (n137', (Arm 2 1), n86', []);
  (n138', (Disarm 0), n138', []);
  (n138', (Disarm 1), n124', []);
  (n138', (Disarm 2), n95', []);
  (n138', (Expire 0), n138', []);
  (n138', (Expire 1), n138', []);
  (n138', (Arm 0 0), n39', []);
  (n138', (Arm 0 1), n107', []);
  (n138', (Arm 1 0), n52', []);
  (n138', (Arm 1 1), n79', []);
  (n138', (Arm 2 0), n52', []);
  (n138', (Arm 2 1), n101', []);
  (n139', (Disarm 0), n89', []);
  (n139', (Disarm 1), n140', []);
  (n139', (Disarm 2), n94', []);
  (n139', (Expire 0), n139', []);
  (n139', (Expire 1), n139', []);
  (n139', (Arm 0 0), n40', []);
  (n139', (Arm 0 1), n92', []);
  (n139', (Arm 1 0), n25', []);
  (n139', (Arm 1 1), n59', []);
  (n139', (Arm 2 0), n24', []);
  (n139', (Arm 2 1), n92', []);
  (n140', (Disarm 0), n69', []);
  (n140', (Disarm 1), n140', []);
  (n140', (Disarm 2), n96', []);
  (n140', (Expire 0), n140', []);
  (n140', (Expire 1), n140', []);
  (n140', (Arm 0 0), n58', []);
  (n140', (Arm 0 1), n20', []);
  (n140', (Arm 1 0), n25', []);
  (n140', (Arm 1 1), n59', []);
  (n140', (Arm 2 0), n19', []);
  (n140', (Arm 2 1), n20', []);
  (n141', (Disarm 0), n142', []);
  (n141', (Disarm 1), n143', []);
  (n141', (Disarm 2), n144', []);
  (n141', (Expire 0), n46', [(Expired 0)]);
  (n141', (Expire 1), n46', [(Expired 0)]);
  (n141', (Arm 0 0), n45', []);
  (n141', (Arm 0 1), n145', []);
  (n141', (Arm 1 0), n45', []);
  (n141', (Arm 1 1), n146', []);
  (n141', (Arm 2 0), n45', []);
  (n141', (Arm 2 1), n113', []);
  (n142', (Disarm 0), n142', []);
  (n142', (Disarm 1), n102', []);
  (n142', (Disarm 2), n137', []);
  (n142', (Expire 0), n16', [(Expired 1)]);
  (n142', (Expire 1), n16', [(Expired 1)]);
  (n142', (Arm 0 0), n45', []);
  (n142', (Arm 0 1), n145', []);
  (n142', (Arm 1 0), n46', []);
  (n142', (Arm 1 1), n104', []);
  (n142', (Arm 2 0), n46', []);
  (n142', (Arm 2 1), n86', []);
  (n143', (Disarm 0), n102', []);
  (n143', (Disarm 1), n143', []);
  (n143', (Disarm 2), n127', []);
  (n143', (Expire 0), n16', [(Expired 0)]);
  (n143', (Expire 1), n16', [(Expired 0)]);
  (n143', (Arm 0 0), n37', []);
  (n143', (Arm 0 1), n103', []);
  (n143', (Arm 1 0), n45', []);
  (n143', (Arm 1 1), n146', []);
  (n143', (Arm 2 0), n37', []);
  (n143', (Arm 2 1), n129', []);
  (n144', (Disarm 0), n137', []);
  (n144', (Disarm 1), n127', []);
  (n144', (Disarm 2), n144', []);
  (n144', (Expire 0), n14', [(Expired 0)]);
  (n144', (Expire 1), n14', [(Expired 0)]);
  (n144', (Arm 0 0), n41', []);
  (n144', (Arm 0 1), n111', []);
  (n144', (Arm 1 0), n41', []);
  (n144', (Arm 1 1), n112', []);
  (n144', (Arm 2 0), n45', []);
  (n144', (Arm 2 1), n113', []);
  (n145', (Disarm 0), n132', []);
  (n145', (Disarm 1), n103', []);
  (n145', (Disarm 2), n111', []);
  (n145', (Expire 0), n28', [(Expired 1)]);
  (n145', (Expire 1), n46', [(Expired 0)])].

(* List 17: Step on a node and an event *)
Definition steps17' : list (Node * Event * Node * list Message) := [
  (n145', (Arm 0 0), n45', []);
  (n145', (Arm 0 1), n145', []);
  (n145', (Arm 1 0), n54', []);
  (n145', (Arm 1 1), n118', []);
  (n145', (Arm 2 0), n54', []);
  (n145', (Arm 2 1), n87', []);
  (n146', (Disarm 0), n104', []);
  (n146', (Disarm 1), n159', []);
  (n146', (Disarm 2), n112', []);
  (n146', (Expire 0), n43', [(Expired 0)]);
  (n146', (Expire 1), n43', [(Expired 0)]);
  (n146', (Arm 0 0), n42', []);
  (n146', (Arm 0 1), n118', []);
  (n146', (Arm 1 0), n45', []);
  (n146', (Arm 1 1), n146', []);
  (n146', (Arm 2 0), n42', []);
  (n146', (Arm 2 1), n128', []);
  (n147', (Disarm 0), n138', []);
  (n147', (Disarm 1), n121', []);
  (n147', (Disarm 2), n91', []);
  (n147', (Expire 0), n147', []);
  (n147', (Expire 1), n147', []);
  (n147', (Arm 0 0), n39', []);
  (n147', (Arm 0 1), n107', []);
  (n147', (Arm 1 0), n39', []);
  (n147', (Arm 1 1), n122', []);
  (n147', (Arm 2 0), n39', []);
  (n147', (Arm 2 1), n68', []);
  (n148', (Disarm 0), n142', []);
  (n148', (Disarm 1), n149', []);
  (n148', (Disarm 2), n100', []);
  (n148', (Expire 0), n28', [(Expired 1)]);
  (n148', (Expire 1), n46', [(Expired 0)]);
  (n148', (Arm 0 0), n45', []);
  (n148', (Arm 0 1), n145', []);
  (n148', (Arm 1 0), n54', []);
  (n148', (Arm 1 1), n118', []);
  (n148', (Arm 2 0), n54', []);
  (n148', (Arm 2 1), n87', []);
  (n149', (Disarm 0), n102', []);
  (n149', (Disarm 1), n149', []);
  (n149', (Disarm 2), n74', []);
  (n149', (Expire 0), n21', [(Expired 2)]);
  (n149', (Expire 1), n16', [(Expired 0)]);
  (n149', (Arm 0 0), n37', []);
  (n149', (Arm 0 1), n103', []);
  (n149', (Arm 1 0), n54', []);
  (n149', (Arm 1 1), n118', []);
  (n149', (Arm 2 0), n28', []);
  (n149', (Arm 2 1), n55', []);
  (n150', (Disarm 0), n80', []);
  (n150', (Disarm 1), n140', []);
  (n150', (Disarm 2), n136', []);
  (n150', (Expire 0), n150', []);
  (n150', (Expire 1), n150', []);
  (n150', (Arm 0 0), n48', []);
  (n150', (Arm 0 1), n59', []);
  (n150', (Arm 1 0), n25', []);
  (n150', (Arm 1 1), n59', []);
  (n150', (Arm 2 0), n50', []);
  (n150', (Arm 2 1), n59', []);
  (n151', (Disarm 0), n138', []);
  (n151', (Disarm 1), n123', []);
  (n151', (Disarm 2), n94', []);
  (n151', (Expire 0), n151', []);
  (n151', (Expire 1), n151', []);
  (n151', (Arm 0 0), n39', []);
  (n151', (Arm 0 1), n107', []);
  (n151', (Arm 1 0), n24', []);
  (n151', (Arm 1 1), n108', []);
  (n151', (Arm 2 0), n24', []);
  (n151', (Arm 2 1), n92', []);
  (n152', (Disarm 0), n152', []);
  (n152', (Disarm 1), n126', []);
  (n152', (Disarm 2), n117', []);
  (n152', (Expire 0), n11', []);
  (n152', (Expire 1), n17', [(Expired 1)]);
  (n152', (Arm 0 0), n36', []);
  (n152', (Arm 0 1), n57', []);
  (n152', (Arm 1 0), n33', []);
  (n152', (Arm 1 1), n56', []);
  (n152', (Arm 2 0), n43', []);
  (n152', (Arm 2 1), n56', []);
  (n153', (Disarm 0), n116', []);
  (n153', (Disarm 1), n149', []);
  (n153', (Disarm 2), n154', []);
  (n153', (Expire 0), n23', [(Expired 2)]);
  (n153', (Expire 1), n43', [(Expired 0)]);
  (n153', (Arm 0 0), n42', []);
  (n153', (Arm 0 1), n118', []);
  (n153', (Arm 1 0), n54', []);
  (n153', (Arm 1 1), n118', []);
  (n153', (Arm 2 0), n44', []);
  (n153', (Arm 2 1), n57', []);
  (n154', (Disarm 0), n117', []);
  (n154', (Disarm 1), n74', []);
  (n154', (Disarm 2), n154', []);
  (n154', (Expire 0), n9', []);
  (n154', (Expire 1), n15', [(Expired 0)]);
  (n154', (Arm 0 0), n38', [])].

(* List 18: Step on a node and an event *)
Definition steps18' : list (Node * Event * Node * list Message) := [
  (n154', (Arm 0 1), n60', []);
  (n154', (Arm 1 0), n27', []);
  (n154', (Arm 1 1), n60', []);
  (n154', (Arm 2 0), n44', []);
  (n154', (Arm 2 1), n57', []);
  (n155', (Disarm 0), n152', []);
  (n155', (Disarm 1), n125', []);
  (n155', (Disarm 2), n156', []);
  (n155', (Expire 0), n34', [(Expired 0)]);
  (n155', (Expire 1), n34', [(Expired 0)]);
  (n155', (Arm 0 0), n36', []);
  (n155', (Arm 0 1), n57', []);
  (n155', (Arm 1 0), n35', []);
  (n155', (Arm 1 1), n128', []);
  (n155', (Arm 2 0), n42', []);
  (n155', (Arm 2 1), n128', []);
  (n156', (Disarm 0), n117', []);
  (n156', (Disarm 1), n127', []);
  (n156', (Disarm 2), n156', []);
  (n156', (Expire 0), n30', [(Expired 0)]);
  (n156', (Expire 1), n30', [(Expired 0)]);
  (n156', (Arm 0 0), n38', []);
  (n156', (Arm 0 1), n60', []);
  (n156', (Arm 1 0), n41', []);
  (n156', (Arm 1 1), n112', []);
  (n156', (Arm 2 0), n42', []);
  (n156', (Arm 2 1), n128', []);
  (n157', (Disarm 0), n98', []);
  (n157', (Disarm 1), n125', []);
  (n157', (Disarm 2), n144', []);
  (n157', (Expire 0), n33', [(Expired 0)]);
  (n157', (Expire 1), n33', [(Expired 0)]);
  (n157', (Arm 0 0), n35', []);
  (n157', (Arm 0 1), n87', []);
  (n157', (Arm 1 0), n35', []);
  (n157', (Arm 1 1), n128', []);
  (n157', (Arm 2 0), n45', []);
  (n157', (Arm 2 1), n113', []);
  (n158', (Disarm 0), n116', []);
  (n158', (Disarm 1), n143', []);
  (n158', (Disarm 2), n156', []);
  (n158', (Expire 0), n43', [(Expired 0)]);
  (n158', (Expire 1), n43', [(Expired 0)]);
  (n158', (Arm 0 0), n42', []);
  (n158', (Arm 0 1), n118', []);
  (n158', (Arm 1 0), n45', []);
  (n158', (Arm 1 1), n146', []);
  (n158', (Arm 2 0), n42', []);
  (n158', (Arm 2 1), n128', []);
  (n159', (Disarm 0), n106', []);
  (n159', (Disarm 1), n159', []);
  (n159', (Disarm 2), n110', []);
  (n159', (Expire 0), n16', [(Expired 0)]);
  (n159', (Expire 1), n16', [(Expired 0)]);
  (n159', (Arm 0 0), n37', []);
  (n159', (Arm 0 1), n103', []);
  (n159', (Arm 1 0), n45', []);
  (n159', (Arm 1 1), n146', []);
  (n159', (Arm 2 0), n37', []);
  (n159', (Arm 2 1), n129', []);
  (n160', (Disarm 0), n152', []);
  (n160', (Disarm 1), n99', []);
  (n160', (Disarm 2), n154', []);
  (n160', (Expire 0), n59', []);
  (n160', (Expire 1), n56', [(Expired 0)]);
  (n160', (Arm 0 0), n36', []);
  (n160', (Arm 0 1), n57', []);
  (n160', (Arm 1 0), n53', []);
  (n160', (Arm 1 1), n57', []);
  (n160', (Arm 2 0), n44', []);
  (n160', (Arm 2 1), n57', []);
  (n161', (Disarm 0), n132', []);
  (n161', (Disarm 1), n159', []);
  (n161', (Disarm 2), n109', []);
  (n161', (Expire 0), n46', [(Expired 0)]);
  (n161', (Expire 1), n46', [(Expired 0)]);
  (n161', (Arm 0 0), n45', []);
  (n161', (Arm 0 1), n145', []);
  (n161', (Arm 1 0), n45', []);
  (n161', (Arm 1 1), n146', []);
  (n161', (Arm 2 0), n45', []);
  (n161', (Arm 2 1), n113', [])].

Definition checked' : list (list bool) := [
  map step_ok' steps1';
  map step_ok' steps2';
  map step_ok' steps3';
  map step_ok' steps4';
  map step_ok' steps5';
  map step_ok' steps6';
  map step_ok' steps7';
  map step_ok' steps8';
  map step_ok' steps9';
  map step_ok' steps10';
  map step_ok' steps11';
  map step_ok' steps12';
  map step_ok' steps13';
  map step_ok' steps14';
  map step_ok' steps15';
  map step_ok' steps16';
  map step_ok' steps17';
  map step_ok' steps18'].

Definition all_cases : bool := every' (every' (fun b : bool => b)) checked'.

Theorem agree : all_cases = true.
Proof.
  first
    [ vm_compute; reflexivity
    | let w := eval vm_compute in (wrong' 1 checked') in
      fail 1 "These cases disagree, each as (list, case):" w ].
Qed.
