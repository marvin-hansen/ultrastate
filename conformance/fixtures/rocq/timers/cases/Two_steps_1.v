(* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
 *
 * Licensed under the Apache License, Version 2.0 (the "License").
 * SPDX-License-Identifier: Apache-2.0
 *)
(* The cases of steps at config/Two.cfg, part 1. *)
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

#[local] Instance constants' : Constants := mkConstants 2 2.
Definition step_ok' (c : Node * Event * Node * list Message) : bool :=
  let '(s, e, t, o) := c in let r := Step s e in
  if Node_eqb (node r) t then seq' Message_eqb (out r) o else false.

Definition n0' : Node := (mkNode (fun _ : Z => 3) 3 true).
Definition n1' : Node := (mkNode (at' [(0, 0)] 3) 0 true).
Definition n2' : Node := (mkNode (at' [(0, 1)] 3) 1 true).
Definition n3' : Node := (mkNode (at' [(0, 2)] 3) 2 true).
Definition n4' : Node := (mkNode (at' [(1, 0)] 3) 0 true).
Definition n5' : Node := (mkNode (at' [(1, 1)] 3) 1 true).
Definition n6' : Node := (mkNode (at' [(1, 2)] 3) 2 true).
Definition n7' : Node := (mkNode (fun _ : Z => 3) 0 false).
Definition n8' : Node := (mkNode (fun _ : Z => 0) 0 true).
Definition n9' : Node := (mkNode (at' [(1, 0)] 1) 0 true).
Definition n10' : Node := (mkNode (at' [(1, 0)] 2) 0 true).
Definition n11' : Node := (mkNode (at' [(1, 1)] 3) 0 false).
Definition n12' : Node := (mkNode (at' [(1, 2)] 3) 0 false).
Definition n13' : Node := (mkNode (at' [(0, 0)] 3) 0 false).
Definition n14' : Node := (mkNode (at' [(0, 1)] 3) 0 false).
Definition n15' : Node := (mkNode (at' [(0, 2)] 3) 0 false).
Definition n16' : Node := (mkNode (at' [(1, 0)] 3) 0 false).
Definition n17' : Node := (mkNode (fun _ : Z => 3) 2 false).
Definition n18' : Node := (mkNode (at' [(0, 0)] 2) 0 false).
Definition n19' : Node := (mkNode (at' [(0, 1)] 2) 0 false).
Definition n20' : Node := (mkNode (fun _ : Z => 2) 0 false).
Definition n21' : Node := (mkNode (at' [(0, 1)] 3) 1 false).
Definition n22' : Node := (mkNode (at' [(0, 2)] 3) 2 false).
Definition n23' : Node := (mkNode (at' [(1, 1)] 3) 1 false).
Definition n24' : Node := (mkNode (at' [(1, 2)] 3) 2 false).
Definition n25' : Node := (mkNode (at' [(0, 1)] 2) 1 false).
Definition n26' : Node := (mkNode (fun _ : Z => 2) 2 false).
Definition n27' : Node := (mkNode (fun _ : Z => 2) 2 true).
Definition n28' : Node := (mkNode (at' [(1, 0)] 2) 0 false).
Definition n29' : Node := (mkNode (at' [(1, 1)] 2) 1 false).
Definition n30' : Node := (mkNode (at' [(0, 0)] 2) 0 true).
Definition n31' : Node := (mkNode (at' [(0, 1)] 2) 1 true).
Definition n32' : Node := (mkNode (at' [(1, 1)] 2) 1 true).
Definition n33' : Node := (mkNode (fun _ : Z => 3) 1 false).
Definition n34' : Node := (mkNode (at' [(1, 0)] 1) 0 false).
Definition n35' : Node := (mkNode (fun _ : Z => 1) 0 false).
Definition n36' : Node := (mkNode (at' [(0, 2)] 3) 1 false).
Definition n37' : Node := (mkNode (at' [(1, 2)] 3) 1 false).
Definition n38' : Node := (mkNode (at' [(0, 0)] 1) 0 true).
Definition n39' : Node := (mkNode (fun _ : Z => 1) 1 true).
Definition n40' : Node := (mkNode (at' [(0, 0)] 1) 0 false).
Definition n41' : Node := (mkNode (at' [(1, 1)] 2) 0 false).
Definition n42' : Node := (mkNode (fun _ : Z => 0) 0 false).
Definition n43' : Node := (mkNode (fun _ : Z => 2) 1 false).
Definition n44' : Node := (mkNode (fun _ : Z => 1) 1 false).
Definition n45' : Node := (mkNode (fun _ : Z => 2) 3 true).
Definition n46' : Node := (mkNode (at' [(1, 2)] 3) 3 true).
Definition n47' : Node := (mkNode (at' [(0, 2)] 3) 3 true).
Definition n48' : Node := (mkNode (fun _ : Z => 3) 0 true).
Definition n49' : Node := (mkNode (at' [(0, 1)] 3) 0 true).
Definition n50' : Node := (mkNode (at' [(0, 2)] 3) 0 true).
Definition n51' : Node := (mkNode (at' [(1, 1)] 3) 0 true).
Definition n52' : Node := (mkNode (at' [(1, 2)] 3) 0 true).
Definition n53' : Node := (mkNode (at' [(0, 0)] 1) 3 false).
Definition n54' : Node := (mkNode (at' [(1, 1)] 3) 3 false).
Definition n55' : Node := (mkNode (at' [(0, 0)] 3) 3 false).
Definition n56' : Node := (mkNode (at' [(1, 1)] 2) 2 false).
Definition n57' : Node := (mkNode (at' [(0, 0)] 1) 1 false).
Definition n58' : Node := (mkNode (at' [(0, 0)] 2) 2 false).
Definition n59' : Node := (mkNode (fun _ : Z => 3) 3 false).
Definition n60' : Node := (mkNode (at' [(1, 0)] 1) 3 true).
Definition n61' : Node := (mkNode (at' [(1, 0)] 3) 3 true).
Definition n62' : Node := (mkNode (at' [(0, 1)] 3) 3 true).
Definition n63' : Node := (mkNode (at' [(1, 0)] 1) 1 true).
Definition n64' : Node := (mkNode (at' [(1, 0)] 2) 2 true).
Definition n65' : Node := (mkNode (at' [(0, 1)] 2) 2 true).
Definition n66' : Node := (mkNode (at' [(0, 0)] 1) 1 true).
Definition n67' : Node := (mkNode (at' [(0, 0)] 3) 1 false).
Definition n68' : Node := (mkNode (at' [(0, 0)] 2) 1 false).
Definition n69' : Node := (mkNode (at' [(0, 2)] 3) 1 true).
Definition n70' : Node := (mkNode (fun _ : Z => 3) 1 true).
Definition n71' : Node := (mkNode (fun _ : Z => 2) 1 true).
Definition n72' : Node := (mkNode (at' [(0, 2)] 3) 3 false).
Definition n73' : Node := (mkNode (at' [(1, 0)] 2) 3 true).
Definition n74' : Node := (mkNode (at' [(1, 0)] 3) 2 false).
Definition n75' : Node := (mkNode (fun _ : Z => 1) 0 true).
Definition n76' : Node := (mkNode (at' [(1, 1)] 2) 0 true).
Definition n77' : Node := (mkNode (at' [(0, 1)] 2) 0 true).
Definition n78' : Node := (mkNode (at' [(0, 0)] 2) 1 true).
Definition n79' : Node := (mkNode (at' [(1, 2)] 3) 1 true).
Definition n80' : Node := (mkNode (at' [(0, 0)] 3) 1 true).
Definition n81' : Node := (mkNode (at' [(0, 0)] 3) 3 true).
Definition n82' : Node := (mkNode (at' [(0, 0)] 2) 2 true).
Definition n83' : Node := (mkNode (fun _ : Z => 2) 0 true).
Definition n84' : Node := (mkNode (at' [(1, 0)] 3) 1 false).
Definition n85' : Node := (mkNode (at' [(1, 0)] 1) 1 false).
Definition n86' : Node := (mkNode (at' [(1, 0)] 2) 1 false).
Definition n87' : Node := (mkNode (at' [(0, 0)] 3) 2 true).
Definition n88' : Node := (mkNode (fun _ : Z => 3) 2 true).
Definition n89' : Node := (mkNode (at' [(0, 0)] 3) 2 false).
Definition n90' : Node := (mkNode (at' [(0, 1)] 2) 3 false).
Definition n91' : Node := (mkNode (at' [(1, 2)] 3) 3 false).
Definition n92' : Node := (mkNode (at' [(0, 1)] 3) 3 false).
Definition n93' : Node := (mkNode (at' [(0, 1)] 2) 2 false).
Definition n94' : Node := (mkNode (at' [(0, 1)] 2) 3 true).
Definition n95' : Node := (mkNode (at' [(1, 1)] 3) 3 true).
Definition n96' : Node := (mkNode (at' [(1, 1)] 2) 2 true).
Definition n97' : Node := (mkNode (at' [(1, 1)] 3) 2 true).
Definition n98' : Node := (mkNode (at' [(1, 1)] 3) 2 false).
Definition n99' : Node := (mkNode (at' [(1, 0)] 2) 2 false).
Definition n100' : Node := (mkNode (at' [(0, 0)] 2) 3 true).
Definition n101' : Node := (mkNode (at' [(0, 1)] 3) 2 false).
Definition n102' : Node := (mkNode (fun _ : Z => 1) 3 true).
Definition n103' : Node := (mkNode (at' [(1, 0)] 3) 1 true).
Definition n104' : Node := (mkNode (at' [(1, 0)] 2) 1 true).
Definition n105' : Node := (mkNode (fun _ : Z => 0) 3 false).
Definition n106' : Node := (mkNode (at' [(1, 0)] 3) 3 false).
Definition n107' : Node := (mkNode (fun _ : Z => 0) 3 true).
Definition n108' : Node := (mkNode (at' [(1, 0)] 3) 2 true).
Definition n109' : Node := (mkNode (at' [(1, 0)] 1) 2 true).
Definition n110' : Node := (mkNode (at' [(0, 1)] 3) 2 true).
Definition n111' : Node := (mkNode (at' [(1, 1)] 2) 3 true).
Definition n112' : Node := (mkNode (fun _ : Z => 1) 2 false).
Definition n113' : Node := (mkNode (at' [(0, 0)] 1) 2 true).
Definition n114' : Node := (mkNode (at' [(1, 1)] 2) 3 false).
Definition n115' : Node := (mkNode (at' [(0, 0)] 1) 3 true).
Definition n116' : Node := (mkNode (fun _ : Z => 1) 3 false).
Definition n117' : Node := (mkNode (fun _ : Z => 1) 2 true).
Definition n118' : Node := (mkNode (at' [(1, 0)] 2) 3 false).
Definition n119' : Node := (mkNode (at' [(1, 0)] 1) 2 false).
Definition n120' : Node := (mkNode (fun _ : Z => 0) 2 true).
Definition n121' : Node := (mkNode (fun _ : Z => 0) 1 false).
Definition n122' : Node := (mkNode (fun _ : Z => 0) 1 true).
Definition n123' : Node := (mkNode (at' [(0, 0)] 2) 3 false).
Definition n124' : Node := (mkNode (fun _ : Z => 2) 3 false).
Definition n125' : Node := (mkNode (at' [(1, 0)] 1) 3 false).
Definition n126' : Node := (mkNode (at' [(0, 0)] 1) 2 false).
Definition n127' : Node := (mkNode (fun _ : Z => 0) 2 false).

(* List 1: Step on a node and an event *)
Definition steps1' : list (Node * Event * Node * list Message) := [
  (n0', (Disarm 0), n0', []);
  (n0', (Disarm 1), n0', []);
  (n0', (Expire 0), n0', []);
  (n0', (Expire 1), n0', []);
  (n0', (Expire 2), n0', []);
  (n0', (Arm 0 0), n1', []);
  (n0', (Arm 0 1), n2', []);
  (n0', (Arm 0 2), n3', []);
  (n0', (Arm 1 0), n4', []);
  (n0', (Arm 1 1), n5', []);
  (n0', (Arm 1 2), n6', []);
  (n1', (Disarm 0), n7', []);
  (n1', (Disarm 1), n1', []);
  (n1', (Expire 0), n7', [(Expired 0)]);
  (n1', (Expire 1), n7', [(Expired 0)]);
  (n1', (Expire 2), n7', [(Expired 0)]);
  (n1', (Arm 0 0), n1', []);
  (n1', (Arm 0 1), n14', []);
  (n1', (Arm 0 2), n15', []);
  (n1', (Arm 1 0), n8', []);
  (n1', (Arm 1 1), n38', []);
  (n1', (Arm 1 2), n30', []);
  (n2', (Disarm 0), n33', []);
  (n2', (Disarm 1), n2', []);
  (n2', (Expire 0), n2', []);
  (n2', (Expire 1), n33', [(Expired 0)]);
  (n2', (Expire 2), n33', [(Expired 0)]);
  (n2', (Arm 0 0), n1', []);
  (n2', (Arm 0 1), n2', []);
  (n2', (Arm 0 2), n36', []);
  (n2', (Arm 1 0), n9', []);
  (n2', (Arm 1 1), n39', []);
  (n2', (Arm 1 2), n31', []);
  (n3', (Disarm 0), n17', []);
  (n3', (Disarm 1), n3', []);
  (n3', (Expire 0), n3', []);
  (n3', (Expire 1), n3', []);
  (n3', (Expire 2), n17', [(Expired 0)]);
  (n3', (Arm 0 0), n1', []);
  (n3', (Arm 0 1), n2', []);
  (n3', (Arm 0 2), n3', []);
  (n3', (Arm 1 0), n10', []);
  (n3', (Arm 1 1), n32', []);
  (n3', (Arm 1 2), n27', []);
  (n4', (Disarm 0), n4', []);
  (n4', (Disarm 1), n7', []);
  (n4', (Expire 0), n7', [(Expired 1)]);
  (n4', (Expire 1), n7', [(Expired 1)]);
  (n4', (Expire 2), n7', [(Expired 1)]);
  (n4', (Arm 0 0), n8', []);
  (n4', (Arm 0 1), n9', []);
  (n4', (Arm 0 2), n10', []);
  (n4', (Arm 1 0), n4', []);
  (n4', (Arm 1 1), n11', []);
  (n4', (Arm 1 2), n12', []);
  (n5', (Disarm 0), n5', []);
  (n5', (Disarm 1), n33', []);
  (n5', (Expire 0), n5', []);
  (n5', (Expire 1), n33', [(Expired 1)]);
  (n5', (Expire 2), n33', [(Expired 1)]);
  (n5', (Arm 0 0), n38', []);
  (n5', (Arm 0 1), n39', []);
  (n5', (Arm 0 2), n32', []);
  (n5', (Arm 1 0), n4', []);
  (n5', (Arm 1 1), n5', []);
  (n5', (Arm 1 2), n37', []);
  (n6', (Disarm 0), n6', []);
  (n6', (Disarm 1), n17', []);
  (n6', (Expire 0), n6', []);
  (n6', (Expire 1), n6', []);
  (n6', (Expire 2), n17', [(Expired 1)]);
  (n6', (Arm 0 0), n30', []);
  (n6', (Arm 0 1), n31', []);
  (n6', (Arm 0 2), n27', []);
  (n6', (Arm 1 0), n4', []);
  (n6', (Arm 1 1), n5', []);
  (n6', (Arm 1 2), n6', []);
  (n7', (Disarm 0), n7', []);
  (n7', (Disarm 1), n7', []);
  (n7', (Expire 0), n0', []);
  (n7', (Expire 1), n0', []);
  (n7', (Expire 2), n0', []);
  (n7', (Arm 0 0), n13', []);
  (n7', (Arm 0 1), n14', []);
  (n7', (Arm 0 2), n15', []);
  (n7', (Arm 1 0), n16', []);
  (n7', (Arm 1 1), n11', []);
  (n7', (Arm 1 2), n12', []);
  (n8', (Disarm 0), n16', []);
  (n8', (Disarm 1), n13', []);
  (n8', (Expire 0), n16', [(Expired 0)]);
  (n8', (Expire 1), n16', [(Expired 0)]);
  (n8', (Expire 2), n16', [(Expired 0)]);
  (n8', (Arm 0 0), n8', []);
  (n8', (Arm 0 1), n34', []);
  (n8', (Arm 0 2), n28', []);
  (n8', (Arm 1 0), n8', []);
  (n8', (Arm 1 1), n40', []);
  (n8', (Arm 1 2), n18', []);
  (n9', (Disarm 0), n4', [])].

(* List 2: Step on a node and an event *)
Definition steps2' : list (Node * Event * Node * list Message) := [
  (n9', (Disarm 1), n14', []);
  (n9', (Expire 0), n14', [(Expired 1)]);
  (n9', (Expire 1), n16', [(Expired 0)]);
  (n9', (Expire 2), n16', [(Expired 0)]);
  (n9', (Arm 0 0), n8', []);
  (n9', (Arm 0 1), n9', []);
  (n9', (Arm 0 2), n10', []);
  (n9', (Arm 1 0), n9', []);
  (n9', (Arm 1 1), n35', []);
  (n9', (Arm 1 2), n19', []);
  (n10', (Disarm 0), n4', []);
  (n10', (Disarm 1), n15', []);
  (n10', (Expire 0), n15', [(Expired 1)]);
  (n10', (Expire 1), n15', [(Expired 1)]);
  (n10', (Expire 2), n16', [(Expired 0)]);
  (n10', (Arm 0 0), n8', []);
  (n10', (Arm 0 1), n9', []);
  (n10', (Arm 0 2), n10', []);
  (n10', (Arm 1 0), n10', []);
  (n10', (Arm 1 1), n41', []);
  (n10', (Arm 1 2), n20', []);
  (n11', (Disarm 0), n11', []);
  (n11', (Disarm 1), n7', []);
  (n11', (Expire 0), n5', []);
  (n11', (Expire 1), n33', [(Expired 1)]);
  (n11', (Expire 2), n33', [(Expired 1)]);
  (n11', (Arm 0 0), n40', []);
  (n11', (Arm 0 1), n35', []);
  (n11', (Arm 0 2), n41', []);
  (n11', (Arm 1 0), n16', []);
  (n11', (Arm 1 1), n11', []);
  (n11', (Arm 1 2), n12', []);
  (n12', (Disarm 0), n12', []);
  (n12', (Disarm 1), n7', []);
  (n12', (Expire 0), n6', []);
  (n12', (Expire 1), n6', []);
  (n12', (Expire 2), n17', [(Expired 1)]);
  (n12', (Arm 0 0), n18', []);
  (n12', (Arm 0 1), n19', []);
  (n12', (Arm 0 2), n20', []);
  (n12', (Arm 1 0), n16', []);
  (n12', (Arm 1 1), n11', []);
  (n12', (Arm 1 2), n12', []);
  (n13', (Disarm 0), n7', []);
  (n13', (Disarm 1), n13', []);
  (n13', (Expire 0), n7', [(Expired 0)]);
  (n13', (Expire 1), n7', [(Expired 0)]);
  (n13', (Expire 2), n7', [(Expired 0)]);
  (n13', (Arm 0 0), n13', []);
  (n13', (Arm 0 1), n14', []);
  (n13', (Arm 0 2), n15', []);
  (n13', (Arm 1 0), n42', []);
  (n13', (Arm 1 1), n40', []);
  (n13', (Arm 1 2), n18', []);
  (n14', (Disarm 0), n7', []);
  (n14', (Disarm 1), n14', []);
  (n14', (Expire 0), n2', []);
  (n14', (Expire 1), n33', [(Expired 0)]);
  (n14', (Expire 2), n33', [(Expired 0)]);
  (n14', (Arm 0 0), n13', []);
  (n14', (Arm 0 1), n14', []);
  (n14', (Arm 0 2), n15', []);
  (n14', (Arm 1 0), n34', []);
  (n14', (Arm 1 1), n35', []);
  (n14', (Arm 1 2), n19', []);
  (n15', (Disarm 0), n7', []);
  (n15', (Disarm 1), n15', []);
  (n15', (Expire 0), n3', []);
  (n15', (Expire 1), n3', []);
  (n15', (Expire 2), n17', [(Expired 0)]);
  (n15', (Arm 0 0), n13', []);
  (n15', (Arm 0 1), n14', []);
  (n15', (Arm 0 2), n15', []);
  (n15', (Arm 1 0), n28', []);
  (n15', (Arm 1 1), n41', []);
  (n15', (Arm 1 2), n20', []);
  (n16', (Disarm 0), n16', []);
  (n16', (Disarm 1), n7', []);
  (n16', (Expire 0), n7', [(Expired 1)]);
  (n16', (Expire 1), n7', [(Expired 1)]);
  (n16', (Expire 2), n7', [(Expired 1)]);
  (n16', (Arm 0 0), n42', []);
  (n16', (Arm 0 1), n34', []);
  (n16', (Arm 0 2), n28', []);
  (n16', (Arm 1 0), n16', []);
  (n16', (Arm 1 1), n11', []);
  (n16', (Arm 1 2), n12', []);
  (n17', (Disarm 0), n17', []);
  (n17', (Disarm 1), n17', []);
  (n17', (Expire 0), n0', []);
  (n17', (Expire 1), n0', []);
  (n17', (Expire 2), n0', []);
  (n17', (Arm 0 0), n13', []);
  (n17', (Arm 0 1), n21', []);
  (n17', (Arm 0 2), n22', []);
  (n17', (Arm 1 0), n16', []);
  (n17', (Arm 1 1), n23', []);
  (n17', (Arm 1 2), n24', []);
  (n18', (Disarm 0), n12', []);
  (n18', (Disarm 1), n13', [])].

(* List 3: Step on a node and an event *)
Definition steps3' : list (Node * Event * Node * list Message) := [
  (n18', (Expire 0), n12', [(Expired 0)]);
  (n18', (Expire 1), n12', [(Expired 0)]);
  (n18', (Expire 2), n12', [(Expired 0)]);
  (n18', (Arm 0 0), n18', []);
  (n18', (Arm 0 1), n19', []);
  (n18', (Arm 0 2), n20', []);
  (n18', (Arm 1 0), n42', []);
  (n18', (Arm 1 1), n40', []);
  (n18', (Arm 1 2), n18', []);
  (n19', (Disarm 0), n12', []);
  (n19', (Disarm 1), n14', []);
  (n19', (Expire 0), n31', []);
  (n19', (Expire 1), n37', [(Expired 0)]);
  (n19', (Expire 2), n37', [(Expired 0)]);
  (n19', (Arm 0 0), n18', []);
  (n19', (Arm 0 1), n19', []);
  (n19', (Arm 0 2), n20', []);
  (n19', (Arm 1 0), n34', []);
  (n19', (Arm 1 1), n35', []);
  (n19', (Arm 1 2), n19', []);
  (n20', (Disarm 0), n12', []);
  (n20', (Disarm 1), n15', []);
  (n20', (Expire 0), n27', []);
  (n20', (Expire 1), n27', []);
  (n20', (Expire 2), n24', [(Expired 0)]);
  (n20', (Arm 0 0), n18', []);
  (n20', (Arm 0 1), n19', []);
  (n20', (Arm 0 2), n20', []);
  (n20', (Arm 1 0), n28', []);
  (n20', (Arm 1 1), n41', []);
  (n20', (Arm 1 2), n20', []);
  (n21', (Disarm 0), n33', []);
  (n21', (Disarm 1), n21', []);
  (n21', (Expire 0), n2', []);
  (n21', (Expire 1), n33', [(Expired 0)]);
  (n21', (Expire 2), n33', [(Expired 0)]);
  (n21', (Arm 0 0), n13', []);
  (n21', (Arm 0 1), n21', []);
  (n21', (Arm 0 2), n36', []);
  (n21', (Arm 1 0), n34', []);
  (n21', (Arm 1 1), n44', []);
  (n21', (Arm 1 2), n25', []);
  (n22', (Disarm 0), n17', []);
  (n22', (Disarm 1), n22', []);
  (n22', (Expire 0), n3', []);
  (n22', (Expire 1), n3', []);
  (n22', (Expire 2), n17', [(Expired 0)]);
  (n22', (Arm 0 0), n13', []);
  (n22', (Arm 0 1), n21', []);
  (n22', (Arm 0 2), n22', []);
  (n22', (Arm 1 0), n28', []);
  (n22', (Arm 1 1), n29', []);
  (n22', (Arm 1 2), n26', []);
  (n23', (Disarm 0), n23', []);
  (n23', (Disarm 1), n33', []);
  (n23', (Expire 0), n5', []);
  (n23', (Expire 1), n33', [(Expired 1)]);
  (n23', (Expire 2), n33', [(Expired 1)]);
  (n23', (Arm 0 0), n40', []);
  (n23', (Arm 0 1), n44', []);
  (n23', (Arm 0 2), n29', []);
  (n23', (Arm 1 0), n16', []);
  (n23', (Arm 1 1), n23', []);
  (n23', (Arm 1 2), n37', []);
  (n24', (Disarm 0), n24', []);
  (n24', (Disarm 1), n17', []);
  (n24', (Expire 0), n6', []);
  (n24', (Expire 1), n6', []);
  (n24', (Expire 2), n17', [(Expired 1)]);
  (n24', (Arm 0 0), n18', []);
  (n24', (Arm 0 1), n25', []);
  (n24', (Arm 0 2), n26', []);
  (n24', (Arm 1 0), n16', []);
  (n24', (Arm 1 1), n23', []);
  (n24', (Arm 1 2), n24', []);
  (n25', (Disarm 0), n37', []);
  (n25', (Disarm 1), n21', []);
  (n25', (Expire 0), n31', []);
  (n25', (Expire 1), n37', [(Expired 0)]);
  (n25', (Expire 2), n37', [(Expired 0)]);
  (n25', (Arm 0 0), n18', []);
  (n25', (Arm 0 1), n25', []);
  (n25', (Arm 0 2), n43', []);
  (n25', (Arm 1 0), n34', []);
  (n25', (Arm 1 1), n44', []);
  (n25', (Arm 1 2), n25', []);
  (n26', (Disarm 0), n24', []);
  (n26', (Disarm 1), n22', []);
  (n26', (Expire 0), n27', []);
  (n26', (Expire 1), n27', []);
  (n26', (Expire 2), n24', [(Expired 0)]);
  (n26', (Arm 0 0), n18', []);
  (n26', (Arm 0 1), n25', []);
  (n26', (Arm 0 2), n26', []);
  (n26', (Arm 1 0), n28', []);
  (n26', (Arm 1 1), n29', []);
  (n26', (Arm 1 2), n26', []);
  (n27', (Disarm 0), n24', []);
  (n27', (Disarm 1), n22', []);
  (n27', (Expire 0), n27', [])].

(* List 4: Step on a node and an event *)
Definition steps4' : list (Node * Event * Node * list Message) := [
  (n27', (Expire 1), n27', []);
  (n27', (Expire 2), n24', [(Expired 0)]);
  (n27', (Arm 0 0), n30', []);
  (n27', (Arm 0 1), n31', []);
  (n27', (Arm 0 2), n27', []);
  (n27', (Arm 1 0), n10', []);
  (n27', (Arm 1 1), n32', []);
  (n27', (Arm 1 2), n27', []);
  (n28', (Disarm 0), n16', []);
  (n28', (Disarm 1), n15', []);
  (n28', (Expire 0), n15', [(Expired 1)]);
  (n28', (Expire 1), n15', [(Expired 1)]);
  (n28', (Expire 2), n16', [(Expired 0)]);
  (n28', (Arm 0 0), n42', []);
  (n28', (Arm 0 1), n34', []);
  (n28', (Arm 0 2), n28', []);
  (n28', (Arm 1 0), n28', []);
  (n28', (Arm 1 1), n41', []);
  (n28', (Arm 1 2), n20', []);
  (n29', (Disarm 0), n23', []);
  (n29', (Disarm 1), n36', []);
  (n29', (Expire 0), n32', []);
  (n29', (Expire 1), n36', [(Expired 1)]);
  (n29', (Expire 2), n23', [(Expired 0)]);
  (n29', (Arm 0 0), n40', []);
  (n29', (Arm 0 1), n44', []);
  (n29', (Arm 0 2), n29', []);
  (n29', (Arm 1 0), n28', []);
  (n29', (Arm 1 1), n29', []);
  (n29', (Arm 1 2), n43', []);
  (n30', (Disarm 0), n12', []);
  (n30', (Disarm 1), n1', []);
  (n30', (Expire 0), n12', [(Expired 0)]);
  (n30', (Expire 1), n12', [(Expired 0)]);
  (n30', (Expire 2), n12', [(Expired 0)]);
  (n30', (Arm 0 0), n30', []);
  (n30', (Arm 0 1), n19', []);
  (n30', (Arm 0 2), n20', []);
  (n30', (Arm 1 0), n8', []);
  (n30', (Arm 1 1), n38', []);
  (n30', (Arm 1 2), n30', []);
  (n31', (Disarm 0), n37', []);
  (n31', (Disarm 1), n2', []);
  (n31', (Expire 0), n31', []);
  (n31', (Expire 1), n37', [(Expired 0)]);
  (n31', (Expire 2), n37', [(Expired 0)]);
  (n31', (Arm 0 0), n30', []);
  (n31', (Arm 0 1), n31', []);
  (n31', (Arm 0 2), n43', []);
  (n31', (Arm 1 0), n9', []);
  (n31', (Arm 1 1), n39', []);
  (n31', (Arm 1 2), n31', []);
  (n32', (Disarm 0), n5', []);
  (n32', (Disarm 1), n36', []);
  (n32', (Expire 0), n32', []);
  (n32', (Expire 1), n36', [(Expired 1)]);
  (n32', (Expire 2), n23', [(Expired 0)]);
  (n32', (Arm 0 0), n38', []);
  (n32', (Arm 0 1), n39', []);
  (n32', (Arm 0 2), n32', []);
  (n32', (Arm 1 0), n10', []);
  (n32', (Arm 1 1), n32', []);
  (n32', (Arm 1 2), n43', []);
  (n33', (Disarm 0), n33', []);
  (n33', (Disarm 1), n33', []);
  (n33', (Expire 0), n0', []);
  (n33', (Expire 1), n0', []);
  (n33', (Expire 2), n0', []);
  (n33', (Arm 0 0), n13', []);
  (n33', (Arm 0 1), n21', []);
  (n33', (Arm 0 2), n36', []);
  (n33', (Arm 1 0), n16', []);
  (n33', (Arm 1 1), n23', []);
  (n33', (Arm 1 2), n37', []);
  (n34', (Disarm 0), n16', []);
  (n34', (Disarm 1), n14', []);
  (n34', (Expire 0), n14', [(Expired 1)]);
  (n34', (Expire 1), n16', [(Expired 0)]);
  (n34', (Expire 2), n16', [(Expired 0)]);
  (n34', (Arm 0 0), n42', []);
  (n34', (Arm 0 1), n34', []);
  (n34', (Arm 0 2), n28', []);
  (n34', (Arm 1 0), n34', []);
  (n34', (Arm 1 1), n35', []);
  (n34', (Arm 1 2), n19', []);
  (n35', (Disarm 0), n11', []);
  (n35', (Disarm 1), n14', []);
  (n35', (Expire 0), n39', []);
  (n35', (Expire 1), n23', [(Expired 0)]);
  (n35', (Expire 2), n23', [(Expired 0)]);
  (n35', (Arm 0 0), n40', []);
  (n35', (Arm 0 1), n35', []);
  (n35', (Arm 0 2), n41', []);
  (n35', (Arm 1 0), n34', []);
  (n35', (Arm 1 1), n35', []);
  (n35', (Arm 1 2), n19', []);
  (n36', (Disarm 0), n33', []);
  (n36', (Disarm 1), n36', []);
  (n36', (Expire 0), n3', []);
  (n36', (Expire 1), n3', [])].

(* List 5: Step on a node and an event *)
Definition steps5' : list (Node * Event * Node * list Message) := [
  (n36', (Expire 2), n17', [(Expired 0)]);
  (n36', (Arm 0 0), n13', []);
  (n36', (Arm 0 1), n21', []);
  (n36', (Arm 0 2), n36', []);
  (n36', (Arm 1 0), n28', []);
  (n36', (Arm 1 1), n29', []);
  (n36', (Arm 1 2), n43', []);
  (n37', (Disarm 0), n37', []);
  (n37', (Disarm 1), n33', []);
  (n37', (Expire 0), n6', []);
  (n37', (Expire 1), n6', []);
  (n37', (Expire 2), n17', [(Expired 1)]);
  (n37', (Arm 0 0), n18', []);
  (n37', (Arm 0 1), n25', []);
  (n37', (Arm 0 2), n43', []);
  (n37', (Arm 1 0), n16', []);
  (n37', (Arm 1 1), n23', []);
  (n37', (Arm 1 2), n37', []);
  (n38', (Disarm 0), n11', []);
  (n38', (Disarm 1), n1', []);
  (n38', (Expire 0), n11', [(Expired 0)]);
  (n38', (Expire 1), n11', [(Expired 0)]);
  (n38', (Expire 2), n11', [(Expired 0)]);
  (n38', (Arm 0 0), n38', []);
  (n38', (Arm 0 1), n35', []);
  (n38', (Arm 0 2), n41', []);
  (n38', (Arm 1 0), n8', []);
  (n38', (Arm 1 1), n38', []);
  (n38', (Arm 1 2), n30', []);
  (n39', (Disarm 0), n23', []);
  (n39', (Disarm 1), n21', []);
  (n39', (Expire 0), n39', []);
  (n39', (Expire 1), n23', [(Expired 0)]);
  (n39', (Expire 2), n23', [(Expired 0)]);
  (n39', (Arm 0 0), n38', []);
  (n39', (Arm 0 1), n39', []);
  (n39', (Arm 0 2), n29', []);
  (n39', (Arm 1 0), n9', []);
  (n39', (Arm 1 1), n39', []);
  (n39', (Arm 1 2), n25', []);
  (n40', (Disarm 0), n11', []);
  (n40', (Disarm 1), n13', []);
  (n40', (Expire 0), n11', [(Expired 0)]);
  (n40', (Expire 1), n11', [(Expired 0)]);
  (n40', (Expire 2), n11', [(Expired 0)]);
  (n40', (Arm 0 0), n40', []);
  (n40', (Arm 0 1), n35', []);
  (n40', (Arm 0 2), n41', []);
  (n40', (Arm 1 0), n42', []);
  (n40', (Arm 1 1), n40', []);
  (n40', (Arm 1 2), n18', []);
  (n41', (Disarm 0), n11', []);
  (n41', (Disarm 1), n15', []);
  (n41', (Expire 0), n32', []);
  (n41', (Expire 1), n36', [(Expired 1)]);
  (n41', (Expire 2), n23', [(Expired 0)]);
  (n41', (Arm 0 0), n40', []);
  (n41', (Arm 0 1), n35', []);
  (n41', (Arm 0 2), n41', []);
  (n41', (Arm 1 0), n28', []);
  (n41', (Arm 1 1), n41', []);
  (n41', (Arm 1 2), n20', []);
  (n42', (Disarm 0), n16', []);
  (n42', (Disarm 1), n13', []);
  (n42', (Expire 0), n16', [(Expired 0)]);
  (n42', (Expire 1), n16', [(Expired 0)]);
  (n42', (Expire 2), n16', [(Expired 0)]);
  (n42', (Arm 0 0), n42', []);
  (n42', (Arm 0 1), n34', []);
  (n42', (Arm 0 2), n28', []);
  (n42', (Arm 1 0), n42', []);
  (n42', (Arm 1 1), n40', []);
  (n42', (Arm 1 2), n18', []);
  (n43', (Disarm 0), n37', []);
  (n43', (Disarm 1), n36', []);
  (n43', (Expire 0), n27', []);
  (n43', (Expire 1), n27', []);
  (n43', (Expire 2), n24', [(Expired 0)]);
  (n43', (Arm 0 0), n18', []);
  (n43', (Arm 0 1), n25', []);
  (n43', (Arm 0 2), n43', []);
  (n43', (Arm 1 0), n28', []);
  (n43', (Arm 1 1), n29', []);
  (n43', (Arm 1 2), n43', []);
  (n44', (Disarm 0), n23', []);
  (n44', (Disarm 1), n21', []);
  (n44', (Expire 0), n39', []);
  (n44', (Expire 1), n23', [(Expired 0)]);
  (n44', (Expire 2), n23', [(Expired 0)]);
  (n44', (Arm 0 0), n40', []);
  (n44', (Arm 0 1), n44', []);
  (n44', (Arm 0 2), n29', []);
  (n44', (Arm 1 0), n34', []);
  (n44', (Arm 1 1), n44', []);
  (n44', (Arm 1 2), n25', []);
  (n45', (Disarm 0), n46', []);
  (n45', (Disarm 1), n47', []);
  (n45', (Expire 0), n45', []);
  (n45', (Expire 1), n45', []);
  (n45', (Expire 2), n45', [])].

(* List 6: Step on a node and an event *)
Definition steps6' : list (Node * Event * Node * list Message) := [
  (n45', (Arm 0 0), n30', []);
  (n45', (Arm 0 1), n31', []);
  (n45', (Arm 0 2), n27', []);
  (n45', (Arm 1 0), n10', []);
  (n45', (Arm 1 1), n32', []);
  (n45', (Arm 1 2), n27', []);
  (n46', (Disarm 0), n46', []);
  (n46', (Disarm 1), n0', []);
  (n46', (Expire 0), n46', []);
  (n46', (Expire 1), n46', []);
  (n46', (Expire 2), n46', []);
  (n46', (Arm 0 0), n30', []);
  (n46', (Arm 0 1), n31', []);
  (n46', (Arm 0 2), n27', []);
  (n46', (Arm 1 0), n4', []);
  (n46', (Arm 1 1), n5', []);
  (n46', (Arm 1 2), n6', []);
  (n47', (Disarm 0), n0', []);
  (n47', (Disarm 1), n47', []);
  (n47', (Expire 0), n47', []);
  (n47', (Expire 1), n47', []);
  (n47', (Expire 2), n47', []);
  (n47', (Arm 0 0), n1', []);
  (n47', (Arm 0 1), n2', []);
  (n47', (Arm 0 2), n3', []);
  (n47', (Arm 1 0), n10', []);
  (n47', (Arm 1 1), n32', []);
  (n47', (Arm 1 2), n27', []);
  (n48', (Disarm 0), n48', []);
  (n48', (Disarm 1), n48', []);
  (n48', (Expire 0), n48', []);
  (n48', (Expire 1), n48', []);
  (n48', (Expire 2), n48', []);
  (n48', (Arm 0 0), n1', []);
  (n48', (Arm 0 1), n49', []);
  (n48', (Arm 0 2), n50', []);
  (n48', (Arm 1 0), n4', []);
  (n48', (Arm 1 1), n51', []);
  (n48', (Arm 1 2), n52', []);
  (n49', (Disarm 0), n48', []);
  (n49', (Disarm 1), n49', []);
  (n49', (Expire 0), n49', []);
  (n49', (Expire 1), n7', [(Expired 0)]);
  (n49', (Expire 2), n7', [(Expired 0)]);
  (n49', (Arm 0 0), n1', []);
  (n49', (Arm 0 1), n49', []);
  (n49', (Arm 0 2), n50', []);
  (n49', (Arm 1 0), n9', []);
  (n49', (Arm 1 1), n75', []);
  (n49', (Arm 1 2), n77', []);
  (n50', (Disarm 0), n48', []);
  (n50', (Disarm 1), n50', []);
  (n50', (Expire 0), n50', []);
  (n50', (Expire 1), n50', []);
  (n50', (Expire 2), n7', [(Expired 0)]);
  (n50', (Arm 0 0), n1', []);
  (n50', (Arm 0 1), n49', []);
  (n50', (Arm 0 2), n50', []);
  (n50', (Arm 1 0), n10', []);
  (n50', (Arm 1 1), n76', []);
  (n50', (Arm 1 2), n83', []);
  (n51', (Disarm 0), n51', []);
  (n51', (Disarm 1), n48', []);
  (n51', (Expire 0), n51', []);
  (n51', (Expire 1), n7', [(Expired 1)]);
  (n51', (Expire 2), n7', [(Expired 1)]);
  (n51', (Arm 0 0), n38', []);
  (n51', (Arm 0 1), n75', []);
  (n51', (Arm 0 2), n76', []);
  (n51', (Arm 1 0), n4', []);
  (n51', (Arm 1 1), n51', []);
  (n51', (Arm 1 2), n52', []);
  (n52', (Disarm 0), n52', []);
  (n52', (Disarm 1), n48', []);
  (n52', (Expire 0), n52', []);
  (n52', (Expire 1), n52', []);
  (n52', (Expire 2), n7', [(Expired 1)]);
  (n52', (Arm 0 0), n30', []);
  (n52', (Arm 0 1), n77', []);
  (n52', (Arm 0 2), n83', []);
  (n52', (Arm 1 0), n4', []);
  (n52', (Arm 1 1), n51', []);
  (n52', (Arm 1 2), n52', []);
  (n53', (Disarm 0), n54', []);
  (n53', (Disarm 1), n55', []);
  (n53', (Expire 0), n11', [(Expired 0)]);
  (n53', (Expire 1), n11', [(Expired 0)]);
  (n53', (Expire 2), n11', [(Expired 0)]);
  (n53', (Arm 0 0), n40', []);
  (n53', (Arm 0 1), n44', []);
  (n53', (Arm 0 2), n56', []);
  (n53', (Arm 1 0), n42', []);
  (n53', (Arm 1 1), n57', []);
  (n53', (Arm 1 2), n58', []);
  (n54', (Disarm 0), n54', []);
  (n54', (Disarm 1), n59', []);
  (n54', (Expire 0), n5', []);
  (n54', (Expire 1), n33', [(Expired 1)]);
  (n54', (Expire 2), n33', [(Expired 1)]);
  (n54', (Arm 0 0), n40', [])].

(* List 7: Step on a node and an event *)
Definition steps7' : list (Node * Event * Node * list Message) := [
  (n54', (Arm 0 1), n44', []);
  (n54', (Arm 0 2), n56', []);
  (n54', (Arm 1 0), n16', []);
  (n54', (Arm 1 1), n23', []);
  (n54', (Arm 1 2), n24', []);
  (n55', (Disarm 0), n59', []);
  (n55', (Disarm 1), n55', []);
  (n55', (Expire 0), n7', [(Expired 0)]);
  (n55', (Expire 1), n7', [(Expired 0)]);
  (n55', (Expire 2), n7', [(Expired 0)]);
  (n55', (Arm 0 0), n13', []);
  (n55', (Arm 0 1), n21', []);
  (n55', (Arm 0 2), n22', []);
  (n55', (Arm 1 0), n42', []);
  (n55', (Arm 1 1), n57', []);
  (n55', (Arm 1 2), n58', []);
  (n56', (Disarm 0), n98', []);
  (n56', (Disarm 1), n22', []);
  (n56', (Expire 0), n32', []);
  (n56', (Expire 1), n36', [(Expired 1)]);
  (n56', (Expire 2), n23', [(Expired 0)]);
  (n56', (Arm 0 0), n40', []);
  (n56', (Arm 0 1), n44', []);
  (n56', (Arm 0 2), n56', []);
  (n56', (Arm 1 0), n28', []);
  (n56', (Arm 1 1), n29', []);
  (n56', (Arm 1 2), n26', []);
  (n57', (Disarm 0), n23', []);
  (n57', (Disarm 1), n67', []);
  (n57', (Expire 0), n11', [(Expired 0)]);
  (n57', (Expire 1), n11', [(Expired 0)]);
  (n57', (Expire 2), n11', [(Expired 0)]);
  (n57', (Arm 0 0), n40', []);
  (n57', (Arm 0 1), n44', []);
  (n57', (Arm 0 2), n29', []);
  (n57', (Arm 1 0), n42', []);
  (n57', (Arm 1 1), n57', []);
  (n57', (Arm 1 2), n68', []);
  (n58', (Disarm 0), n24', []);
  (n58', (Disarm 1), n89', []);
  (n58', (Expire 0), n12', [(Expired 0)]);
  (n58', (Expire 1), n12', [(Expired 0)]);
  (n58', (Expire 2), n12', [(Expired 0)]);
  (n58', (Arm 0 0), n18', []);
  (n58', (Arm 0 1), n25', []);
  (n58', (Arm 0 2), n26', []);
  (n58', (Arm 1 0), n42', []);
  (n58', (Arm 1 1), n57', []);
  (n58', (Arm 1 2), n58', []);
  (n59', (Disarm 0), n59', []);
  (n59', (Disarm 1), n59', []);
  (n59', (Expire 0), n0', []);
  (n59', (Expire 1), n0', []);
  (n59', (Expire 2), n0', []);
  (n59', (Arm 0 0), n13', []);
  (n59', (Arm 0 1), n21', []);
  (n59', (Arm 0 2), n22', []);
  (n59', (Arm 1 0), n16', []);
  (n59', (Arm 1 1), n23', []);
  (n59', (Arm 1 2), n24', []);
  (n60', (Disarm 0), n61', []);
  (n60', (Disarm 1), n62', []);
  (n60', (Expire 0), n60', []);
  (n60', (Expire 1), n60', []);
  (n60', (Expire 2), n60', []);
  (n60', (Arm 0 0), n8', []);
  (n60', (Arm 0 1), n63', []);
  (n60', (Arm 0 2), n64', []);
  (n60', (Arm 1 0), n9', []);
  (n60', (Arm 1 1), n39', []);
  (n60', (Arm 1 2), n65', []);
  (n61', (Disarm 0), n61', []);
  (n61', (Disarm 1), n0', []);
  (n61', (Expire 0), n61', []);
  (n61', (Expire 1), n61', []);
  (n61', (Expire 2), n61', []);
  (n61', (Arm 0 0), n8', []);
  (n61', (Arm 0 1), n63', []);
  (n61', (Arm 0 2), n64', []);
  (n61', (Arm 1 0), n4', []);
  (n61', (Arm 1 1), n5', []);
  (n61', (Arm 1 2), n6', []);
  (n62', (Disarm 0), n0', []);
  (n62', (Disarm 1), n62', []);
  (n62', (Expire 0), n62', []);
  (n62', (Expire 1), n62', []);
  (n62', (Expire 2), n62', []);
  (n62', (Arm 0 0), n1', []);
  (n62', (Arm 0 1), n2', []);
  (n62', (Arm 0 2), n3', []);
  (n62', (Arm 1 0), n9', []);
  (n62', (Arm 1 1), n39', []);
  (n62', (Arm 1 2), n65', []);
  (n63', (Disarm 0), n84', []);
  (n63', (Disarm 1), n2', []);
  (n63', (Expire 0), n63', []);
  (n63', (Expire 1), n84', [(Expired 0)]);
  (n63', (Expire 2), n84', [(Expired 0)]);
  (n63', (Arm 0 0), n8', []);
  (n63', (Arm 0 1), n63', [])].

(* List 8: Step on a node and an event *)
Definition steps8' : list (Node * Event * Node * list Message) := [
  (n63', (Arm 0 2), n86', []);
  (n63', (Arm 1 0), n9', []);
  (n63', (Arm 1 1), n39', []);
  (n63', (Arm 1 2), n31', []);
  (n64', (Disarm 0), n74', []);
  (n64', (Disarm 1), n3', []);
  (n64', (Expire 0), n64', []);
  (n64', (Expire 1), n64', []);
  (n64', (Expire 2), n74', [(Expired 0)]);
  (n64', (Arm 0 0), n8', []);
  (n64', (Arm 0 1), n63', []);
  (n64', (Arm 0 2), n64', []);
  (n64', (Arm 1 0), n10', []);
  (n64', (Arm 1 1), n32', []);
  (n64', (Arm 1 2), n27', []);
  (n65', (Disarm 0), n6', []);
  (n65', (Disarm 1), n101', []);
  (n65', (Expire 0), n65', []);
  (n65', (Expire 1), n65', []);
  (n65', (Expire 2), n24', [(Expired 0)]);
  (n65', (Arm 0 0), n30', []);
  (n65', (Arm 0 1), n31', []);
  (n65', (Arm 0 2), n27', []);
  (n65', (Arm 1 0), n9', []);
  (n65', (Arm 1 1), n39', []);
  (n65', (Arm 1 2), n65', []);
  (n66', (Disarm 0), n5', []);
  (n66', (Disarm 1), n67', []);
  (n66', (Expire 0), n66', []);
  (n66', (Expire 1), n23', [(Expired 0)]);
  (n66', (Expire 2), n23', [(Expired 0)]);
  (n66', (Arm 0 0), n38', []);
  (n66', (Arm 0 1), n39', []);
  (n66', (Arm 0 2), n32', []);
  (n66', (Arm 1 0), n8', []);
  (n66', (Arm 1 1), n66', []);
  (n66', (Arm 1 2), n68', []);
  (n67', (Disarm 0), n33', []);
  (n67', (Disarm 1), n67', []);
  (n67', (Expire 0), n7', [(Expired 0)]);
  (n67', (Expire 1), n7', [(Expired 0)]);
  (n67', (Expire 2), n7', [(Expired 0)]);
  (n67', (Arm 0 0), n13', []);
  (n67', (Arm 0 1), n21', []);
  (n67', (Arm 0 2), n36', []);
  (n67', (Arm 1 0), n42', []);
  (n67', (Arm 1 1), n57', []);
  (n67', (Arm 1 2), n68', []);
  (n68', (Disarm 0), n37', []);
  (n68', (Disarm 1), n67', []);
  (n68', (Expire 0), n12', [(Expired 0)]);
  (n68', (Expire 1), n12', [(Expired 0)]);
  (n68', (Expire 2), n12', [(Expired 0)]);
  (n68', (Arm 0 0), n18', []);
  (n68', (Arm 0 1), n25', []);
  (n68', (Arm 0 2), n43', []);
  (n68', (Arm 1 0), n42', []);
  (n68', (Arm 1 1), n57', []);
  (n68', (Arm 1 2), n68', []);
  (n69', (Disarm 0), n70', []);
  (n69', (Disarm 1), n69', []);
  (n69', (Expire 0), n69', []);
  (n69', (Expire 1), n69', []);
  (n69', (Expire 2), n33', [(Expired 0)]);
  (n69', (Arm 0 0), n1', []);
  (n69', (Arm 0 1), n2', []);
  (n69', (Arm 0 2), n69', []);
  (n69', (Arm 1 0), n10', []);
  (n69', (Arm 1 1), n32', []);
  (n69', (Arm 1 2), n71', []);
  (n70', (Disarm 0), n70', []);
  (n70', (Disarm 1), n70', []);
  (n70', (Expire 0), n70', []);
  (n70', (Expire 1), n70', []);
  (n70', (Expire 2), n70', []);
  (n70', (Arm 0 0), n1', []);
  (n70', (Arm 0 1), n2', []);
  (n70', (Arm 0 2), n69', []);
  (n70', (Arm 1 0), n4', []);
  (n70', (Arm 1 1), n5', []);
  (n70', (Arm 1 2), n79', []);
  (n71', (Disarm 0), n79', []);
  (n71', (Disarm 1), n69', []);
  (n71', (Expire 0), n71', []);
  (n71', (Expire 1), n71', []);
  (n71', (Expire 2), n37', [(Expired 0)]);
  (n71', (Arm 0 0), n30', []);
  (n71', (Arm 0 1), n31', []);
  (n71', (Arm 0 2), n71', []);
  (n71', (Arm 1 0), n10', []);
  (n71', (Arm 1 1), n32', []);
  (n71', (Arm 1 2), n71', []);
  (n72', (Disarm 0), n59', []);
  (n72', (Disarm 1), n72', []);
  (n72', (Expire 0), n3', []);
  (n72', (Expire 1), n3', []);
  (n72', (Expire 2), n17', [(Expired 0)]);
  (n72', (Arm 0 0), n13', []);
  (n72', (Arm 0 1), n21', []);
  (n72', (Arm 0 2), n22', [])].

(* List 9: Step on a node and an event *)
Definition steps9' : list (Node * Event * Node * list Message) := [
  (n72', (Arm 1 0), n28', []);
  (n72', (Arm 1 1), n29', []);
  (n72', (Arm 1 2), n26', []);
  (n73', (Disarm 0), n61', []);
  (n73', (Disarm 1), n47', []);
  (n73', (Expire 0), n73', []);
  (n73', (Expire 1), n73', []);
  (n73', (Expire 2), n73', []);
  (n73', (Arm 0 0), n8', []);
  (n73', (Arm 0 1), n63', []);
  (n73', (Arm 0 2), n64', []);
  (n73', (Arm 1 0), n10', []);
  (n73', (Arm 1 1), n32', []);
  (n73', (Arm 1 2), n27', []);
  (n74', (Disarm 0), n74', []);
  (n74', (Disarm 1), n17', []);
  (n74', (Expire 0), n7', [(Expired 1)]);
  (n74', (Expire 1), n7', [(Expired 1)]);
  (n74', (Expire 2), n7', [(Expired 1)]);
  (n74', (Arm 0 0), n42', []);
  (n74', (Arm 0 1), n85', []);
  (n74', (Arm 0 2), n99', []);
  (n74', (Arm 1 0), n16', []);
  (n74', (Arm 1 1), n23', []);
  (n74', (Arm 1 2), n24', []);
  (n75', (Disarm 0), n51', []);
  (n75', (Disarm 1), n49', []);
  (n75', (Expire 0), n75', []);
  (n75', (Expire 1), n11', [(Expired 0)]);
  (n75', (Expire 2), n11', [(Expired 0)]);
  (n75', (Arm 0 0), n38', []);
  (n75', (Arm 0 1), n75', []);
  (n75', (Arm 0 2), n76', []);
  (n75', (Arm 1 0), n9', []);
  (n75', (Arm 1 1), n75', []);
  (n75', (Arm 1 2), n77', []);
  (n76', (Disarm 0), n51', []);
  (n76', (Disarm 1), n50', []);
  (n76', (Expire 0), n76', []);
  (n76', (Expire 1), n15', [(Expired 1)]);
  (n76', (Expire 2), n11', [(Expired 0)]);
  (n76', (Arm 0 0), n38', []);
  (n76', (Arm 0 1), n75', []);
  (n76', (Arm 0 2), n76', []);
  (n76', (Arm 1 0), n10', []);
  (n76', (Arm 1 1), n76', []);
  (n76', (Arm 1 2), n83', []);
  (n77', (Disarm 0), n52', []);
  (n77', (Disarm 1), n49', []);
  (n77', (Expire 0), n77', []);
  (n77', (Expire 1), n12', [(Expired 0)]);
  (n77', (Expire 2), n12', [(Expired 0)]);
  (n77', (Arm 0 0), n30', []);
  (n77', (Arm 0 1), n77', []);
  (n77', (Arm 0 2), n83', []);
  (n77', (Arm 1 0), n9', []);
  (n77', (Arm 1 1), n75', []);
  (n77', (Arm 1 2), n77', []);
  (n78', (Disarm 0), n79', []);
  (n78', (Disarm 1), n80', []);
  (n78', (Expire 0), n78', []);
  (n78', (Expire 1), n37', [(Expired 0)]);
  (n78', (Expire 2), n37', [(Expired 0)]);
  (n78', (Arm 0 0), n30', []);
  (n78', (Arm 0 1), n31', []);
  (n78', (Arm 0 2), n71', []);
  (n78', (Arm 1 0), n8', []);
  (n78', (Arm 1 1), n66', []);
  (n78', (Arm 1 2), n78', []);
  (n79', (Disarm 0), n79', []);
  (n79', (Disarm 1), n70', []);
  (n79', (Expire 0), n79', []);
  (n79', (Expire 1), n79', []);
  (n79', (Expire 2), n33', [(Expired 1)]);
  (n79', (Arm 0 0), n30', []);
  (n79', (Arm 0 1), n31', []);
  (n79', (Arm 0 2), n71', []);
  (n79', (Arm 1 0), n4', []);
  (n79', (Arm 1 1), n5', []);
  (n79', (Arm 1 2), n79', []);
  (n80', (Disarm 0), n70', []);
  (n80', (Disarm 1), n80', []);
  (n80', (Expire 0), n80', []);
  (n80', (Expire 1), n33', [(Expired 0)]);
  (n80', (Expire 2), n33', [(Expired 0)]);
  (n80', (Arm 0 0), n1', []);
  (n80', (Arm 0 1), n2', []);
  (n80', (Arm 0 2), n69', []);
  (n80', (Arm 1 0), n8', []);
  (n80', (Arm 1 1), n66', []);
  (n80', (Arm 1 2), n78', []);
  (n81', (Disarm 0), n0', []);
  (n81', (Disarm 1), n81', []);
  (n81', (Expire 0), n81', []);
  (n81', (Expire 1), n81', []);
  (n81', (Expire 2), n81', []);
  (n81', (Arm 0 0), n1', []);
  (n81', (Arm 0 1), n2', []);
  (n81', (Arm 0 2), n3', []);
  (n81', (Arm 1 0), n8', [])].

(* List 10: Step on a node and an event *)
Definition steps10' : list (Node * Event * Node * list Message) := [
  (n81', (Arm 1 1), n66', []);
  (n81', (Arm 1 2), n82', []);
  (n82', (Disarm 0), n6', []);
  (n82', (Disarm 1), n89', []);
  (n82', (Expire 0), n82', []);
  (n82', (Expire 1), n82', []);
  (n82', (Expire 2), n24', [(Expired 0)]);
  (n82', (Arm 0 0), n30', []);
  (n82', (Arm 0 1), n31', []);
  (n82', (Arm 0 2), n27', []);
  (n82', (Arm 1 0), n8', []);
  (n82', (Arm 1 1), n66', []);
  (n82', (Arm 1 2), n82', []);
  (n83', (Disarm 0), n52', []);
  (n83', (Disarm 1), n50', []);
  (n83', (Expire 0), n83', []);
  (n83', (Expire 1), n83', []);
  (n83', (Expire 2), n12', [(Expired 0)]);
  (n83', (Arm 0 0), n30', []);
  (n83', (Arm 0 1), n77', []);
  (n83', (Arm 0 2), n83', []);
  (n83', (Arm 1 0), n10', []);
  (n83', (Arm 1 1), n76', []);
  (n83', (Arm 1 2), n83', []);
  (n84', (Disarm 0), n84', []);
  (n84', (Disarm 1), n33', []);
  (n84', (Expire 0), n7', [(Expired 1)]);
  (n84', (Expire 1), n7', [(Expired 1)]);
  (n84', (Expire 2), n7', [(Expired 1)]);
  (n84', (Arm 0 0), n42', []);
  (n84', (Arm 0 1), n85', []);
  (n84', (Arm 0 2), n86', []);
  (n84', (Arm 1 0), n16', []);
  (n84', (Arm 1 1), n23', []);
  (n84', (Arm 1 2), n37', []);
  (n85', (Disarm 0), n84', []);
  (n85', (Disarm 1), n21', []);
  (n85', (Expire 0), n14', [(Expired 1)]);
  (n85', (Expire 1), n16', [(Expired 0)]);
  (n85', (Expire 2), n16', [(Expired 0)]);
  (n85', (Arm 0 0), n42', []);
  (n85', (Arm 0 1), n85', []);
  (n85', (Arm 0 2), n86', []);
  (n85', (Arm 1 0), n34', []);
  (n85', (Arm 1 1), n44', []);
  (n85', (Arm 1 2), n25', []);
  (n86', (Disarm 0), n84', []);
  (n86', (Disarm 1), n36', []);
  (n86', (Expire 0), n15', [(Expired 1)]);
  (n86', (Expire 1), n15', [(Expired 1)]);
  (n86', (Expire 2), n16', [(Expired 0)]);
  (n86', (Arm 0 0), n42', []);
  (n86', (Arm 0 1), n85', []);
  (n86', (Arm 0 2), n86', []);
  (n86', (Arm 1 0), n28', []);
  (n86', (Arm 1 1), n29', []);
  (n86', (Arm 1 2), n43', []);
  (n87', (Disarm 0), n88', []);
  (n87', (Disarm 1), n87', []);
  (n87', (Expire 0), n87', []);
  (n87', (Expire 1), n87', []);
  (n87', (Expire 2), n17', [(Expired 0)]);
  (n87', (Arm 0 0), n1', []);
  (n87', (Arm 0 1), n2', []);
  (n87', (Arm 0 2), n3', []);
  (n87', (Arm 1 0), n8', []);
  (n87', (Arm 1 1), n66', []);
  (n87', (Arm 1 2), n82', []);
  (n88', (Disarm 0), n88', []);
  (n88', (Disarm 1), n88', []);
  (n88', (Expire 0), n88', []);
  (n88', (Expire 1), n88', []);
  (n88', (Expire 2), n88', []);
  (n88', (Arm 0 0), n1', []);
  (n88', (Arm 0 1), n2', []);
  (n88', (Arm 0 2), n3', []);
  (n88', (Arm 1 0), n4', []);
  (n88', (Arm 1 1), n5', []);
  (n88', (Arm 1 2), n6', []);
  (n89', (Disarm 0), n17', []);
  (n89', (Disarm 1), n89', []);
  (n89', (Expire 0), n7', [(Expired 0)]);
  (n89', (Expire 1), n7', [(Expired 0)]);
  (n89', (Expire 2), n7', [(Expired 0)]);
  (n89', (Arm 0 0), n13', []);
  (n89', (Arm 0 1), n21', []);
  (n89', (Arm 0 2), n22', []);
  (n89', (Arm 1 0), n42', []);
  (n89', (Arm 1 1), n57', []);
  (n89', (Arm 1 2), n58', []);
  (n90', (Disarm 0), n91', []);
  (n90', (Disarm 1), n92', []);
  (n90', (Expire 0), n31', []);
  (n90', (Expire 1), n37', [(Expired 0)]);
  (n90', (Expire 2), n37', [(Expired 0)]);
  (n90', (Arm 0 0), n18', []);
  (n90', (Arm 0 1), n25', []);
  (n90', (Arm 0 2), n26', []);
  (n90', (Arm 1 0), n34', []);
  (n90', (Arm 1 1), n44', [])].

(* List 11: Step on a node and an event *)
Definition steps11' : list (Node * Event * Node * list Message) := [
  (n90', (Arm 1 2), n93', []);
  (n91', (Disarm 0), n91', []);
  (n91', (Disarm 1), n59', []);
  (n91', (Expire 0), n6', []);
  (n91', (Expire 1), n6', []);
  (n91', (Expire 2), n17', [(Expired 1)]);
  (n91', (Arm 0 0), n18', []);
  (n91', (Arm 0 1), n25', []);
  (n91', (Arm 0 2), n26', []);
  (n91', (Arm 1 0), n16', []);
  (n91', (Arm 1 1), n23', []);
  (n91', (Arm 1 2), n24', []);
  (n92', (Disarm 0), n59', []);
  (n92', (Disarm 1), n92', []);
  (n92', (Expire 0), n2', []);
  (n92', (Expire 1), n33', [(Expired 0)]);
  (n92', (Expire 2), n33', [(Expired 0)]);
  (n92', (Arm 0 0), n13', []);
  (n92', (Arm 0 1), n21', []);
  (n92', (Arm 0 2), n22', []);
  (n92', (Arm 1 0), n34', []);
  (n92', (Arm 1 1), n44', []);
  (n92', (Arm 1 2), n93', []);
  (n93', (Disarm 0), n24', []);
  (n93', (Disarm 1), n101', []);
  (n93', (Expire 0), n31', []);
  (n93', (Expire 1), n37', [(Expired 0)]);
  (n93', (Expire 2), n37', [(Expired 0)]);
  (n93', (Arm 0 0), n18', []);
  (n93', (Arm 0 1), n25', []);
  (n93', (Arm 0 2), n26', []);
  (n93', (Arm 1 0), n34', []);
  (n93', (Arm 1 1), n44', []);
  (n93', (Arm 1 2), n93', []);
  (n94', (Disarm 0), n46', []);
  (n94', (Disarm 1), n62', []);
  (n94', (Expire 0), n94', []);
  (n94', (Expire 1), n94', []);
  (n94', (Expire 2), n94', []);
  (n94', (Arm 0 0), n30', []);
  (n94', (Arm 0 1), n31', []);
  (n94', (Arm 0 2), n27', []);
  (n94', (Arm 1 0), n9', []);
  (n94', (Arm 1 1), n39', []);
  (n94', (Arm 1 2), n65', []);
  (n95', (Disarm 0), n95', []);
  (n95', (Disarm 1), n0', []);
  (n95', (Expire 0), n95', []);
  (n95', (Expire 1), n95', []);
  (n95', (Expire 2), n95', []);
  (n95', (Arm 0 0), n38', []);
  (n95', (Arm 0 1), n39', []);
  (n95', (Arm 0 2), n96', []);
  (n95', (Arm 1 0), n4', []);
  (n95', (Arm 1 1), n5', []);
  (n95', (Arm 1 2), n6', []);
  (n96', (Disarm 0), n98', []);
  (n96', (Disarm 1), n3', []);
  (n96', (Expire 0), n96', []);
  (n96', (Expire 1), n96', []);
  (n96', (Expire 2), n98', [(Expired 0)]);
  (n96', (Arm 0 0), n38', []);
  (n96', (Arm 0 1), n39', []);
  (n96', (Arm 0 2), n96', []);
  (n96', (Arm 1 0), n10', []);
  (n96', (Arm 1 1), n32', []);
  (n96', (Arm 1 2), n27', []);
  (n97', (Disarm 0), n97', []);
  (n97', (Disarm 1), n88', []);
  (n97', (Expire 0), n97', []);
  (n97', (Expire 1), n97', []);
  (n97', (Expire 2), n17', [(Expired 1)]);
  (n97', (Arm 0 0), n38', []);
  (n97', (Arm 0 1), n39', []);
  (n97', (Arm 0 2), n96', []);
  (n97', (Arm 1 0), n4', []);
  (n97', (Arm 1 1), n5', []);
  (n97', (Arm 1 2), n6', []);
  (n98', (Disarm 0), n98', []);
  (n98', (Disarm 1), n17', []);
  (n98', (Expire 0), n5', []);
  (n98', (Expire 1), n33', [(Expired 1)]);
  (n98', (Expire 2), n33', [(Expired 1)]);
  (n98', (Arm 0 0), n40', []);
  (n98', (Arm 0 1), n44', []);
  (n98', (Arm 0 2), n56', []);
  (n98', (Arm 1 0), n16', []);
  (n98', (Arm 1 1), n23', []);
  (n98', (Arm 1 2), n24', []);
  (n99', (Disarm 0), n74', []);
  (n99', (Disarm 1), n22', []);
  (n99', (Expire 0), n15', [(Expired 1)]);
  (n99', (Expire 1), n15', [(Expired 1)]);
  (n99', (Expire 2), n16', [(Expired 0)]);
  (n99', (Arm 0 0), n42', []);
  (n99', (Arm 0 1), n85', []);
  (n99', (Arm 0 2), n99', []);
  (n99', (Arm 1 0), n28', []);
  (n99', (Arm 1 1), n29', []);
  (n99', (Arm 1 2), n26', [])].

(* List 12: Step on a node and an event *)
Definition steps12' : list (Node * Event * Node * list Message) := [
  (n100', (Disarm 0), n46', []);
  (n100', (Disarm 1), n81', []);
  (n100', (Expire 0), n100', []);
  (n100', (Expire 1), n100', []);
  (n100', (Expire 2), n100', []);
  (n100', (Arm 0 0), n30', []);
  (n100', (Arm 0 1), n31', []);
  (n100', (Arm 0 2), n27', []);
  (n100', (Arm 1 0), n8', []);
  (n100', (Arm 1 1), n66', []);
  (n100', (Arm 1 2), n82', []);
  (n101', (Disarm 0), n17', []);
  (n101', (Disarm 1), n101', []);
  (n101', (Expire 0), n2', []);
  (n101', (Expire 1), n33', [(Expired 0)]);
  (n101', (Expire 2), n33', [(Expired 0)]);
  (n101', (Arm 0 0), n13', []);
  (n101', (Arm 0 1), n21', []);
  (n101', (Arm 0 2), n22', []);
  (n101', (Arm 1 0), n34', []);
  (n101', (Arm 1 1), n44', []);
  (n101', (Arm 1 2), n93', []);
  (n102', (Disarm 0), n95', []);
  (n102', (Disarm 1), n62', []);
  (n102', (Expire 0), n102', []);
  (n102', (Expire 1), n102', []);
  (n102', (Expire 2), n102', []);
  (n102', (Arm 0 0), n38', []);
  (n102', (Arm 0 1), n39', []);
  (n102', (Arm 0 2), n96', []);
  (n102', (Arm 1 0), n9', []);
  (n102', (Arm 1 1), n39', []);
  (n102', (Arm 1 2), n65', []);
  (n103', (Disarm 0), n103', []);
  (n103', (Disarm 1), n70', []);
  (n103', (Expire 0), n103', []);
  (n103', (Expire 1), n33', [(Expired 1)]);
  (n103', (Expire 2), n33', [(Expired 1)]);
  (n103', (Arm 0 0), n8', []);
  (n103', (Arm 0 1), n63', []);
  (n103', (Arm 0 2), n104', []);
  (n103', (Arm 1 0), n4', []);
  (n103', (Arm 1 1), n5', []);
  (n103', (Arm 1 2), n79', []);
  (n104', (Disarm 0), n103', []);
  (n104', (Disarm 1), n69', []);
  (n104', (Expire 0), n104', []);
  (n104', (Expire 1), n36', [(Expired 1)]);
  (n104', (Expire 2), n84', [(Expired 0)]);
  (n104', (Arm 0 0), n8', []);
  (n104', (Arm 0 1), n63', []);
  (n104', (Arm 0 2), n104', []);
  (n104', (Arm 1 0), n10', []);
  (n104', (Arm 1 1), n32', []);
  (n104', (Arm 1 2), n71', []);
  (n105', (Disarm 0), n106', []);
  (n105', (Disarm 1), n55', []);
  (n105', (Expire 0), n16', [(Expired 0)]);
  (n105', (Expire 1), n16', [(Expired 0)]);
  (n105', (Expire 2), n16', [(Expired 0)]);
  (n105', (Arm 0 0), n42', []);
  (n105', (Arm 0 1), n85', []);
  (n105', (Arm 0 2), n99', []);
  (n105', (Arm 1 0), n42', []);
  (n105', (Arm 1 1), n57', []);
  (n105', (Arm 1 2), n58', []);
  (n106', (Disarm 0), n106', []);
  (n106', (Disarm 1), n59', []);
  (n106', (Expire 0), n7', [(Expired 1)]);
  (n106', (Expire 1), n7', [(Expired 1)]);
  (n106', (Expire 2), n7', [(Expired 1)]);
  (n106', (Arm 0 0), n42', []);
  (n106', (Arm 0 1), n85', []);
  (n106', (Arm 0 2), n99', []);
  (n106', (Arm 1 0), n16', []);
  (n106', (Arm 1 1), n23', []);
  (n106', (Arm 1 2), n24', []);
  (n107', (Disarm 0), n61', []);
  (n107', (Disarm 1), n81', []);
  (n107', (Expire 0), n107', []);
  (n107', (Expire 1), n107', []);
  (n107', (Expire 2), n107', []);
  (n107', (Arm 0 0), n8', []);
  (n107', (Arm 0 1), n63', []);
  (n107', (Arm 0 2), n64', []);
  (n107', (Arm 1 0), n8', []);
  (n107', (Arm 1 1), n66', []);
  (n107', (Arm 1 2), n82', []);
  (n108', (Disarm 0), n108', []);
  (n108', (Disarm 1), n88', []);
  (n108', (Expire 0), n108', []);
  (n108', (Expire 1), n108', []);
  (n108', (Expire 2), n17', [(Expired 1)]);
  (n108', (Arm 0 0), n8', []);
  (n108', (Arm 0 1), n63', []);
  (n108', (Arm 0 2), n64', []);
  (n108', (Arm 1 0), n4', []);
  (n108', (Arm 1 1), n5', []);
  (n108', (Arm 1 2), n6', []);
  (n109', (Disarm 0), n108', [])].

(* List 13: Step on a node and an event *)
Definition steps13' : list (Node * Event * Node * list Message) := [
  (n109', (Disarm 1), n110', []);
  (n109', (Expire 0), n109', []);
  (n109', (Expire 1), n109', []);
  (n109', (Expire 2), n74', [(Expired 0)]);
  (n109', (Arm 0 0), n8', []);
  (n109', (Arm 0 1), n63', []);
  (n109', (Arm 0 2), n64', []);
  (n109', (Arm 1 0), n9', []);
  (n109', (Arm 1 1), n39', []);
  (n109', (Arm 1 2), n65', []);
  (n110', (Disarm 0), n88', []);
  (n110', (Disarm 1), n110', []);
  (n110', (Expire 0), n110', []);
  (n110', (Expire 1), n110', []);
  (n110', (Expire 2), n17', [(Expired 0)]);
  (n110', (Arm 0 0), n1', []);
  (n110', (Arm 0 1), n2', []);
  (n110', (Arm 0 2), n3', []);
  (n110', (Arm 1 0), n9', []);
  (n110', (Arm 1 1), n39', []);
  (n110', (Arm 1 2), n65', []);
  (n111', (Disarm 0), n95', []);
  (n111', (Disarm 1), n47', []);
  (n111', (Expire 0), n111', []);
  (n111', (Expire 1), n111', []);
  (n111', (Expire 2), n111', []);
  (n111', (Arm 0 0), n38', []);
  (n111', (Arm 0 1), n39', []);
  (n111', (Arm 0 2), n96', []);
  (n111', (Arm 1 0), n10', []);
  (n111', (Arm 1 1), n32', []);
  (n111', (Arm 1 2), n27', []);
  (n112', (Disarm 0), n98', []);
  (n112', (Disarm 1), n101', []);
  (n112', (Expire 0), n39', []);
  (n112', (Expire 1), n23', [(Expired 0)]);
  (n112', (Expire 2), n23', [(Expired 0)]);
  (n112', (Arm 0 0), n40', []);
  (n112', (Arm 0 1), n44', []);
  (n112', (Arm 0 2), n56', []);
  (n112', (Arm 1 0), n34', []);
  (n112', (Arm 1 1), n44', []);
  (n112', (Arm 1 2), n93', []);
  (n113', (Disarm 0), n97', []);
  (n113', (Disarm 1), n87', []);
  (n113', (Expire 0), n113', []);
  (n113', (Expire 1), n113', []);
  (n113', (Expire 2), n98', [(Expired 0)]);
  (n113', (Arm 0 0), n38', []);
  (n113', (Arm 0 1), n39', []);
  (n113', (Arm 0 2), n96', []);
  (n113', (Arm 1 0), n8', []);
  (n113', (Arm 1 1), n66', []);
  (n113', (Arm 1 2), n82', []);
  (n114', (Disarm 0), n54', []);
  (n114', (Disarm 1), n72', []);
  (n114', (Expire 0), n32', []);
  (n114', (Expire 1), n36', [(Expired 1)]);
  (n114', (Expire 2), n23', [(Expired 0)]);
  (n114', (Arm 0 0), n40', []);
  (n114', (Arm 0 1), n44', []);
  (n114', (Arm 0 2), n56', []);
  (n114', (Arm 1 0), n28', []);
  (n114', (Arm 1 1), n29', []);
  (n114', (Arm 1 2), n26', []);
  (n115', (Disarm 0), n95', []);
  (n115', (Disarm 1), n81', []);
  (n115', (Expire 0), n115', []);
  (n115', (Expire 1), n115', []);
  (n115', (Expire 2), n115', []);
  (n115', (Arm 0 0), n38', []);
  (n115', (Arm 0 1), n39', []);
  (n115', (Arm 0 2), n96', []);
  (n115', (Arm 1 0), n8', []);
  (n115', (Arm 1 1), n66', []);
  (n115', (Arm 1 2), n82', []);
  (n116', (Disarm 0), n54', []);
  (n116', (Disarm 1), n92', []);
  (n116', (Expire 0), n39', []);
  (n116', (Expire 1), n23', [(Expired 0)]);
  (n116', (Expire 2), n23', [(Expired 0)]);
  (n116', (Arm 0 0), n40', []);
  (n116', (Arm 0 1), n44', []);
  (n116', (Arm 0 2), n56', []);
  (n116', (Arm 1 0), n34', []);
  (n116', (Arm 1 1), n44', []);
  (n116', (Arm 1 2), n93', []);
  (n117', (Disarm 0), n97', []);
  (n117', (Disarm 1), n110', []);
  (n117', (Expire 0), n117', []);
  (n117', (Expire 1), n117', []);
  (n117', (Expire 2), n98', [(Expired 0)]);
  (n117', (Arm 0 0), n38', []);
  (n117', (Arm 0 1), n39', []);
  (n117', (Arm 0 2), n96', []);
  (n117', (Arm 1 0), n9', []);
  (n117', (Arm 1 1), n39', []);
  (n117', (Arm 1 2), n65', []);
  (n118', (Disarm 0), n106', []);
  (n118', (Disarm 1), n72', [])].

(* List 14: Step on a node and an event *)
Definition steps14' : list (Node * Event * Node * list Message) := [
  (n118', (Expire 0), n15', [(Expired 1)]);
  (n118', (Expire 1), n15', [(Expired 1)]);
  (n118', (Expire 2), n16', [(Expired 0)]);
  (n118', (Arm 0 0), n42', []);
  (n118', (Arm 0 1), n85', []);
  (n118', (Arm 0 2), n99', []);
  (n118', (Arm 1 0), n28', []);
  (n118', (Arm 1 1), n29', []);
  (n118', (Arm 1 2), n26', []);
  (n119', (Disarm 0), n74', []);
  (n119', (Disarm 1), n101', []);
  (n119', (Expire 0), n14', [(Expired 1)]);
  (n119', (Expire 1), n16', [(Expired 0)]);
  (n119', (Expire 2), n16', [(Expired 0)]);
  (n119', (Arm 0 0), n42', []);
  (n119', (Arm 0 1), n85', []);
  (n119', (Arm 0 2), n99', []);
  (n119', (Arm 1 0), n34', []);
  (n119', (Arm 1 1), n44', []);
  (n119', (Arm 1 2), n93', []);
  (n120', (Disarm 0), n108', []);
  (n120', (Disarm 1), n87', []);
  (n120', (Expire 0), n120', []);
  (n120', (Expire 1), n120', []);
  (n120', (Expire 2), n74', [(Expired 0)]);
  (n120', (Arm 0 0), n8', []);
  (n120', (Arm 0 1), n63', []);
  (n120', (Arm 0 2), n64', []);
  (n120', (Arm 1 0), n8', []);
  (n120', (Arm 1 1), n66', []);
  (n120', (Arm 1 2), n82', []);
  (n121', (Disarm 0), n84', []);
  (n121', (Disarm 1), n67', []);
  (n121', (Expire 0), n16', [(Expired 0)]);
  (n121', (Expire 1), n16', [(Expired 0)]);
  (n121', (Expire 2), n16', [(Expired 0)]);
  (n121', (Arm 0 0), n42', []);
  (n121', (Arm 0 1), n85', []);
  (n121', (Arm 0 2), n86', []);
  (n121', (Arm 1 0), n42', []);
  (n121', (Arm 1 1), n57', []);
  (n121', (Arm 1 2), n68', []);
  (n122', (Disarm 0), n103', []);
  (n122', (Disarm 1), n80', []);
  (n122', (Expire 0), n122', []);
  (n122', (Expire 1), n84', [(Expired 0)]);
  (n122', (Expire 2), n84', [(Expired 0)]);
  (n122', (Arm 0 0), n8', []);
  (n122', (Arm 0 1), n63', []);
  (n122', (Arm 0 2), n104', []);
  (n122', (Arm 1 0), n8', []);
  (n122', (Arm 1 1), n66', []);
  (n122', (Arm 1 2), n78', []);
  (n123', (Disarm 0), n91', []);
  (n123', (Disarm 1), n55', []);
  (n123', (Expire 0), n12', [(Expired 0)]);
  (n123', (Expire 1), n12', [(Expired 0)]);
  (n123', (Expire 2), n12', [(Expired 0)]);
  (n123', (Arm 0 0), n18', []);
  (n123', (Arm 0 1), n25', []);
  (n123', (Arm 0 2), n26', []);
  (n123', (Arm 1 0), n42', []);
  (n123', (Arm 1 1), n57', []);
  (n123', (Arm 1 2), n58', []);
  (n124', (Disarm 0), n91', []);
  (n124', (Disarm 1), n72', []);
  (n124', (Expire 0), n27', []);
  (n124', (Expire 1), n27', []);
  (n124', (Expire 2), n24', [(Expired 0)]);
  (n124', (Arm 0 0), n18', []);
  (n124', (Arm 0 1), n25', []);
  (n124', (Arm 0 2), n26', []);
  (n124', (Arm 1 0), n28', []);
  (n124', (Arm 1 1), n29', []);
  (n124', (Arm 1 2), n26', []);
  (n125', (Disarm 0), n106', []);
  (n125', (Disarm 1), n92', []);
  (n125', (Expire 0), n14', [(Expired 1)]);
  (n125', (Expire 1), n16', [(Expired 0)]);
  (n125', (Expire 2), n16', [(Expired 0)]);
  (n125', (Arm 0 0), n42', []);
  (n125', (Arm 0 1), n85', []);
  (n125', (Arm 0 2), n99', []);
  (n125', (Arm 1 0), n34', []);
  (n125', (Arm 1 1), n44', []);
  (n125', (Arm 1 2), n93', []);
  (n126', (Disarm 0), n98', []);
  (n126', (Disarm 1), n89', []);
  (n126', (Expire 0), n11', [(Expired 0)]);
  (n126', (Expire 1), n11', [(Expired 0)]);
  (n126', (Expire 2), n11', [(Expired 0)]);
  (n126', (Arm 0 0), n40', []);
  (n126', (Arm 0 1), n44', []);
  (n126', (Arm 0 2), n56', []);
  (n126', (Arm 1 0), n42', []);
  (n126', (Arm 1 1), n57', []);
  (n126', (Arm 1 2), n58', []);
  (n127', (Disarm 0), n74', []);
  (n127', (Disarm 1), n89', []);
  (n127', (Expire 0), n16', [(Expired 0)])].

(* List 15: Step on a node and an event *)
Definition steps15' : list (Node * Event * Node * list Message) := [
  (n127', (Expire 1), n16', [(Expired 0)]);
  (n127', (Expire 2), n16', [(Expired 0)]);
  (n127', (Arm 0 0), n42', []);
  (n127', (Arm 0 1), n85', []);
  (n127', (Arm 0 2), n99', []);
  (n127', (Arm 1 0), n42', []);
  (n127', (Arm 1 1), n57', []);
  (n127', (Arm 1 2), n58', [])].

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
  map step_ok' steps15'].

Definition all_cases : bool := every' (every' (fun b : bool => b)) checked'.

Theorem agree : all_cases = true.
Proof.
  first
    [ vm_compute; reflexivity
    | let w := eval vm_compute in (wrong' 1 checked') in
      fail 1 "These cases disagree, each as (list, case):" w ].
Qed.
