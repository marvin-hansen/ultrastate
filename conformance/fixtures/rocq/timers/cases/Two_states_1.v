(* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
 *
 * Licensed under the Apache License, Version 2.0 (the "License").
 * SPDX-License-Identifier: Apache-2.0
 *)
(* The cases of states at config/Two.cfg, part 1. *)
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
Definition same_state' (a b : StateX) : bool :=
  Node_eqb (tableX a) (tableX b).
Definition next_ok' (c : StateX * (StateX -> list StateX)) : bool :=
  let (x, f) := c in same_set' same_state' (nextX x) (f x).
Definition truths_ok' (c : StateX * list bool) : bool :=
  let (x, t) := c in seq' Bool.eqb [FirstIsEarliestX x; NoneEarlierX x] t.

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
Definition x0' : StateX := mkStateX n0'.
Definition x1' : StateX := mkStateX n4'.
Definition x2' : StateX := mkStateX n7'.
Definition x3' : StateX := mkStateX n12'.
Definition x4' : StateX := mkStateX n17'.
Definition x5' : StateX := mkStateX n24'.
Definition x6' : StateX := mkStateX n26'.
Definition x7' : StateX := mkStateX n27'.
Definition x8' : StateX := mkStateX n14'.
Definition x9' : StateX := mkStateX n33'.
Definition x10' : StateX := mkStateX n5'.
Definition x11' : StateX := mkStateX n8'.
Definition x12' : StateX := mkStateX n40'.
Definition x13' : StateX := mkStateX n41'.
Definition x14' : StateX := mkStateX n42'.
Definition x15' : StateX := mkStateX n39'.
Definition x16' : StateX := mkStateX n16'.
Definition x17' : StateX := mkStateX n38'.
Definition x18' : StateX := mkStateX n34'.
Definition x19' : StateX := mkStateX n30'.
Definition x20' : StateX := mkStateX n32'.
Definition x21' : StateX := mkStateX n2'.
Definition x22' : StateX := mkStateX n22'.
Definition x23' : StateX := mkStateX n10'.
Definition x24' : StateX := mkStateX n31'.
Definition x25' : StateX := mkStateX n35'.
Definition x26' : StateX := mkStateX n23'.
Definition x27' : StateX := mkStateX n13'.
Definition x28' : StateX := mkStateX n1'.
Definition x29' : StateX := mkStateX n19'.
Definition x30' : StateX := mkStateX n18'.
Definition x31' : StateX := mkStateX n36'.
Definition x32' : StateX := mkStateX n25'.
Definition x33' : StateX := mkStateX n20'.
Definition x34' : StateX := mkStateX n28'.
Definition x35' : StateX := mkStateX n44'.
Definition x36' : StateX := mkStateX n37'.
Definition x37' : StateX := mkStateX n21'.
Definition x38' : StateX := mkStateX n29'.
Definition x39' : StateX := mkStateX n9'.
Definition x40' : StateX := mkStateX n6'.
Definition x41' : StateX := mkStateX n43'.
Definition x42' : StateX := mkStateX n3'.
Definition x43' : StateX := mkStateX n11'.
Definition x44' : StateX := mkStateX n15'.
Definition x45' : StateX := mkStateX n45'.
Definition x46' : StateX := mkStateX n47'.
Definition x47' : StateX := mkStateX n48'.
Definition x48' : StateX := mkStateX n53'.
Definition x49' : StateX := mkStateX n59'.
Definition x50' : StateX := mkStateX n60'.
Definition x51' : StateX := mkStateX n66'.
Definition x52' : StateX := mkStateX n69'.
Definition x53' : StateX := mkStateX n72'.
Definition x54' : StateX := mkStateX n73'.
Definition x55' : StateX := mkStateX n64'.
Definition x56' : StateX := mkStateX n75'.
Definition x57' : StateX := mkStateX n67'.
Definition x58' : StateX := mkStateX n78'.
Definition x59' : StateX := mkStateX n81'.
Definition x60' : StateX := mkStateX n77'.
Definition x61' : StateX := mkStateX n84'.
Definition x62' : StateX := mkStateX n87'.
Definition x63' : StateX := mkStateX n82'.
Definition x64' : StateX := mkStateX n88'.
Definition x65' : StateX := mkStateX n90'.
Definition x66' : StateX := mkStateX n94'.
Definition x67' : StateX := mkStateX n95'.
Definition x68' : StateX := mkStateX n51'.
Definition x69' : StateX := mkStateX n91'.
Definition x70' : StateX := mkStateX n97'.
Definition x71' : StateX := mkStateX n96'.
Definition x72' : StateX := mkStateX n79'.
Definition x73' : StateX := mkStateX n74'.
Definition x74' : StateX := mkStateX n100'.
Definition x75' : StateX := mkStateX n65'.
Definition x76' : StateX := mkStateX n70'.
Definition x77' : StateX := mkStateX n101'.
Definition x78' : StateX := mkStateX n102'.
Definition x79' : StateX := mkStateX n63'.
Definition x80' : StateX := mkStateX n76'.
Definition x81' : StateX := mkStateX n57'.
Definition x82' : StateX := mkStateX n103'.
Definition x83' : StateX := mkStateX n61'.
Definition x84' : StateX := mkStateX n83'.
Definition x85' : StateX := mkStateX n105'.
Definition x86' : StateX := mkStateX n107'.
Definition x87' : StateX := mkStateX n62'.
Definition x88' : StateX := mkStateX n50'.
Definition x89' : StateX := mkStateX n68'.
Definition x90' : StateX := mkStateX n108'.
Definition x91' : StateX := mkStateX n46'.
Definition x92' : StateX := mkStateX n52'.
Definition x93' : StateX := mkStateX n56'.
Definition x94' : StateX := mkStateX n109'.
Definition x95' : StateX := mkStateX n49'.
Definition x96' : StateX := mkStateX n86'.
Definition x97' : StateX := mkStateX n111'.
Definition x98' : StateX := mkStateX n71'.
Definition x99' : StateX := mkStateX n112'.
Definition x100' : StateX := mkStateX n113'.
Definition x101' : StateX := mkStateX n99'.
Definition x102' : StateX := mkStateX n80'.
Definition x103' : StateX := mkStateX n114'.
Definition x104' : StateX := mkStateX n110'.
Definition x105' : StateX := mkStateX n92'.
Definition x106' : StateX := mkStateX n115'.
Definition x107' : StateX := mkStateX n116'.
Definition x108' : StateX := mkStateX n117'.
Definition x109' : StateX := mkStateX n118'.
Definition x110' : StateX := mkStateX n104'.
Definition x111' : StateX := mkStateX n119'.
Definition x112' : StateX := mkStateX n120'.
Definition x113' : StateX := mkStateX n121'.
Definition x114' : StateX := mkStateX n122'.
Definition x115' : StateX := mkStateX n123'.
Definition x116' : StateX := mkStateX n58'.
Definition x117' : StateX := mkStateX n85'.
Definition x118' : StateX := mkStateX n124'.
Definition x119' : StateX := mkStateX n98'.
Definition x120' : StateX := mkStateX n89'.
Definition x121' : StateX := mkStateX n93'.
Definition x122' : StateX := mkStateX n54'.
Definition x123' : StateX := mkStateX n106'.
Definition x124' : StateX := mkStateX n55'.
Definition x125' : StateX := mkStateX n125'.
Definition x126' : StateX := mkStateX n126'.
Definition x127' : StateX := mkStateX n127'.

(* List 1: the successors of a state under Next *)
Definition next1' : list (StateX * (StateX -> list StateX)) := [
  (x0', fun s' : StateX => [
    mkStateX (tableX s');
    mkStateX n1';
    mkStateX n2';
    mkStateX n3';
    mkStateX n4';
    mkStateX n5';
    mkStateX n6']);
  (x1', fun s' : StateX => [
    mkStateX (tableX s');
    mkStateX n7';
    mkStateX n8';
    mkStateX n9';
    mkStateX n10';
    mkStateX n11';
    mkStateX n12']);
  (x2', fun s' : StateX => [
    mkStateX (tableX s');
    mkStateX n0';
    mkStateX n13';
    mkStateX n14';
    mkStateX n15';
    mkStateX n16';
    mkStateX n11';
    mkStateX n12']);
  (x3', fun s' : StateX => [
    mkStateX (tableX s');
    mkStateX n7';
    mkStateX n6';
    mkStateX n17';
    mkStateX n18';
    mkStateX n19';
    mkStateX n20';
    mkStateX n16';
    mkStateX n11']);
  (x4', fun s' : StateX => [
    mkStateX (tableX s');
    mkStateX n0';
    mkStateX n13';
    mkStateX n21';
    mkStateX n22';
    mkStateX n16';
    mkStateX n23';
    mkStateX n24']);
  (x5', fun s' : StateX => [
    mkStateX (tableX s');
    mkStateX n17';
    mkStateX n6';
    mkStateX n18';
    mkStateX n25';
    mkStateX n26';
    mkStateX n16';
    mkStateX n23']);
  (x6', fun s' : StateX => [
    mkStateX n24';
    mkStateX n22';
    mkStateX n27';
    mkStateX n18';
    mkStateX n25';
    mkStateX (tableX s');
    mkStateX n28';
    mkStateX n29']);
  (x7', fun s' : StateX => [
    mkStateX n24';
    mkStateX n22';
    mkStateX (tableX s');
    mkStateX n30';
    mkStateX n31';
    mkStateX n10';
    mkStateX n32']);
  (x8', fun s' : StateX => [
    mkStateX n7';
    mkStateX (tableX s');
    mkStateX n2';
    mkStateX n33';
    mkStateX n13';
    mkStateX n15';
    mkStateX n34';
    mkStateX n35';
    mkStateX n19']);
  (x9', fun s' : StateX => [
    mkStateX (tableX s');
    mkStateX n0';
    mkStateX n13';
    mkStateX n21';
    mkStateX n36';
    mkStateX n16';
    mkStateX n23';
    mkStateX n37']);
  (x10', fun s' : StateX => [
    mkStateX (tableX s');
    mkStateX n33';
    mkStateX n38';
    mkStateX n39';
    mkStateX n32';
    mkStateX n4';
    mkStateX n37']);
  (x11', fun s' : StateX => [
    mkStateX n16';
    mkStateX n13';
    mkStateX (tableX s');
    mkStateX n34';
    mkStateX n28';
    mkStateX n40';
    mkStateX n18']);
  (x12', fun s' : StateX => [
    mkStateX n11';
    mkStateX n13';
    mkStateX (tableX s');
    mkStateX n35';
    mkStateX n41';
    mkStateX n42';
    mkStateX n18']);
  (x13', fun s' : StateX => [
    mkStateX n11';
    mkStateX n15';
    mkStateX n32';
    mkStateX n36';
    mkStateX n23';
    mkStateX n40';
    mkStateX n35';
    mkStateX (tableX s');
    mkStateX n28';
    mkStateX n20']);
  (x14', fun s' : StateX => [
    mkStateX n16';
    mkStateX n13';
    mkStateX (tableX s');
    mkStateX n34';
    mkStateX n28';
    mkStateX n40';
    mkStateX n18']);
  (x15', fun s' : StateX => [
    mkStateX n23';
    mkStateX n21';
    mkStateX (tableX s');
    mkStateX n38';
    mkStateX n29';
    mkStateX n9';
    mkStateX n25']);
  (x16', fun s' : StateX => [
    mkStateX (tableX s');
    mkStateX n7';
    mkStateX n42';
    mkStateX n34';
    mkStateX n28';
    mkStateX n11';
    mkStateX n12']);
  (x17', fun s' : StateX => [
    mkStateX n11';
    mkStateX n1';
    mkStateX (tableX s');
    mkStateX n35';
    mkStateX n41';
    mkStateX n8';
    mkStateX n30']);
  (x18', fun s' : StateX => [
    mkStateX n16';
    mkStateX n14';
    mkStateX n42';
    mkStateX (tableX s');
    mkStateX n28';
    mkStateX n35';
    mkStateX n19']);
  (x19', fun s' : StateX => [
    mkStateX n12';
    mkStateX n1';
    mkStateX (tableX s');
    mkStateX n19';
    mkStateX n20';
    mkStateX n8';
    mkStateX n38']);
  (x20', fun s' : StateX => [
    mkStateX n5';
    mkStateX n36';
    mkStateX (tableX s');
    mkStateX n23';
    mkStateX n38';
    mkStateX n39';
    mkStateX n10';
    mkStateX n43']);
  (x21', fun s' : StateX => [
    mkStateX n33';
    mkStateX (tableX s');
    mkStateX n1';
    mkStateX n36';
    mkStateX n9';
    mkStateX n39';
    mkStateX n31']);
  (x22', fun s' : StateX => [
    mkStateX n17';
    mkStateX (tableX s');
    mkStateX n3';
    mkStateX n13';
    mkStateX n21';
    mkStateX n28';
    mkStateX n29';
    mkStateX n26']);
  (x23', fun s' : StateX => [
    mkStateX n4';
    mkStateX n15';
    mkStateX n16';
    mkStateX n8';
    mkStateX n9';
    mkStateX (tableX s');
    mkStateX n41';
    mkStateX n20']);
  (x24', fun s' : StateX => [
    mkStateX n37';
    mkStateX n2';
    mkStateX (tableX s');
    mkStateX n30';
    mkStateX n43';
    mkStateX n9';
    mkStateX n39']);
  (x25', fun s' : StateX => [
    mkStateX n11';
    mkStateX n14';
    mkStateX n39';
    mkStateX n23';
    mkStateX n40';
    mkStateX (tableX s');
    mkStateX n41';
    mkStateX n34';
    mkStateX n19']);
  (x26', fun s' : StateX => [
    mkStateX (tableX s');
    mkStateX n33';
    mkStateX n5';
    mkStateX n40';
    mkStateX n44';
    mkStateX n29';
    mkStateX n16';
    mkStateX n37']);
  (x27', fun s' : StateX => [
    mkStateX n7';
    mkStateX (tableX s');
    mkStateX n14';
    mkStateX n15';
    mkStateX n42';
    mkStateX n40';
    mkStateX n18']);
  (x28', fun s' : StateX => [
    mkStateX n7';
    mkStateX (tableX s');
    mkStateX n14';
    mkStateX n15';
    mkStateX n8';
    mkStateX n38';
    mkStateX n30']);
  (x29', fun s' : StateX => [
    mkStateX n12';
    mkStateX n14';
    mkStateX n31';
    mkStateX n37';
    mkStateX n18';
    mkStateX (tableX s');
    mkStateX n20';
    mkStateX n34';
    mkStateX n35']);
  (x30', fun s' : StateX => [
    mkStateX n12';
    mkStateX n13';
    mkStateX (tableX s');
    mkStateX n19';
    mkStateX n20';
    mkStateX n42';
    mkStateX n40']);
  (x31', fun s' : StateX => [
    mkStateX n33';
    mkStateX (tableX s');
    mkStateX n3';
    mkStateX n17';
    mkStateX n13';
    mkStateX n21';
    mkStateX n28';
    mkStateX n29';
    mkStateX n43']);
  (x32', fun s' : StateX => [
    mkStateX n37';
    mkStateX n21';
    mkStateX n31';
    mkStateX n18';
    mkStateX (tableX s');
    mkStateX n43';
    mkStateX n34';
    mkStateX n44']);
  (x33', fun s' : StateX => [
    mkStateX n12';
    mkStateX n15';
    mkStateX n27';
    mkStateX n24';
    mkStateX n18';
    mkStateX n19';
    mkStateX (tableX s');
    mkStateX n28';
    mkStateX n41']);
  (x34', fun s' : StateX => [
    mkStateX n16';
    mkStateX n15';
    mkStateX n42';
    mkStateX n34';
    mkStateX (tableX s');
    mkStateX n41';
    mkStateX n20']);
  (x35', fun s' : StateX => [
    mkStateX n23';
    mkStateX n21';
    mkStateX n39';
    mkStateX n40';
    mkStateX (tableX s');
    mkStateX n29';
    mkStateX n34';
    mkStateX n25']);
  (x36', fun s' : StateX => [
    mkStateX (tableX s');
    mkStateX n33';
    mkStateX n6';
    mkStateX n17';
    mkStateX n18';
    mkStateX n25';
    mkStateX n43';
    mkStateX n16';
    mkStateX n23']);
  (x37', fun s' : StateX => [
    mkStateX n33';
    mkStateX (tableX s');
    mkStateX n2';
    mkStateX n13';
    mkStateX n36';
    mkStateX n34';
    mkStateX n44';
    mkStateX n25']);
  (x38', fun s' : StateX => [
    mkStateX n23';
    mkStateX n36';
    mkStateX n32';
    mkStateX n40';
    mkStateX n44';
    mkStateX (tableX s');
    mkStateX n28';
    mkStateX n43']);
  (x39', fun s' : StateX => [
    mkStateX n4';
    mkStateX n14';
    mkStateX n16';
    mkStateX n8';
    mkStateX (tableX s');
    mkStateX n10';
    mkStateX n35';
    mkStateX n19']);
  (x40', fun s' : StateX => [
    mkStateX (tableX s');
    mkStateX n17';
    mkStateX n30';
    mkStateX n31';
    mkStateX n27';
    mkStateX n4';
    mkStateX n5']);
  (x41', fun s' : StateX => [
    mkStateX n37';
    mkStateX n36';
    mkStateX n27';
    mkStateX n24';
    mkStateX n18';
    mkStateX n25';
    mkStateX (tableX s');
    mkStateX n28';
    mkStateX n29']);
  (x42', fun s' : StateX => [
    mkStateX n17';
    mkStateX (tableX s');
    mkStateX n1';
    mkStateX n2';
    mkStateX n10';
    mkStateX n32';
    mkStateX n27']);
  (x43', fun s' : StateX => [
    mkStateX (tableX s');
    mkStateX n7';
    mkStateX n5';
    mkStateX n33';
    mkStateX n40';
    mkStateX n35';
    mkStateX n41';
    mkStateX n16';
    mkStateX n12']);
  (x44', fun s' : StateX => [
    mkStateX n7';
    mkStateX (tableX s');
    mkStateX n3';
    mkStateX n17';
    mkStateX n13';
    mkStateX n14';
    mkStateX n28';
    mkStateX n41';
    mkStateX n20']);
  (x45', fun s' : StateX => [
    mkStateX n46';
    mkStateX n47';
    mkStateX (tableX s');
    mkStateX n30';
    mkStateX n31';
    mkStateX n27';
    mkStateX n10';
    mkStateX n32']);
  (x46', fun s' : StateX => [
    mkStateX n0';
    mkStateX (tableX s');
    mkStateX n1';
    mkStateX n2';
    mkStateX n3';
    mkStateX n10';
    mkStateX n32';
    mkStateX n27']);
  (x47', fun s' : StateX => [
    mkStateX (tableX s');
    mkStateX n1';
    mkStateX n49';
    mkStateX n50';
    mkStateX n4';
    mkStateX n51';
    mkStateX n52']);
  (x48', fun s' : StateX => [
    mkStateX n54';
    mkStateX n55';
    mkStateX n11';
    mkStateX n40';
    mkStateX n44';
    mkStateX n56';
    mkStateX n42';
    mkStateX n57';
    mkStateX n58']);
  (x49', fun s' : StateX => [
    mkStateX (tableX s');
    mkStateX n0';
    mkStateX n13';
    mkStateX n21';
    mkStateX n22';
    mkStateX n16';
    mkStateX n23';
    mkStateX n24']);
  (x50', fun s' : StateX => [
    mkStateX n61';
    mkStateX n62';
    mkStateX (tableX s');
    mkStateX n8';
    mkStateX n63';
    mkStateX n64';
    mkStateX n9';
    mkStateX n39';
    mkStateX n65']);
  (x51', fun s' : StateX => [
    mkStateX n5';
    mkStateX n67';
    mkStateX (tableX s');
    mkStateX n23';
    mkStateX n38';
    mkStateX n39';
    mkStateX n32';
    mkStateX n8';
    mkStateX n68']);
  (x52', fun s' : StateX => [
    mkStateX n70';
    mkStateX (tableX s');
    mkStateX n33';
    mkStateX n1';
    mkStateX n2';
    mkStateX n10';
    mkStateX n32';
    mkStateX n71']);
  (x53', fun s' : StateX => [
    mkStateX n59';
    mkStateX (tableX s');
    mkStateX n3';
    mkStateX n17';
    mkStateX n13';
    mkStateX n21';
    mkStateX n22';
    mkStateX n28';
    mkStateX n29';
    mkStateX n26']);
  (x54', fun s' : StateX => [
    mkStateX n61';
    mkStateX n47';
    mkStateX (tableX s');
    mkStateX n8';
    mkStateX n63';
    mkStateX n64';
    mkStateX n10';
    mkStateX n32';
    mkStateX n27']);
  (x55', fun s' : StateX => [
    mkStateX n74';
    mkStateX n3';
    mkStateX (tableX s');
    mkStateX n8';
    mkStateX n63';
    mkStateX n10';
    mkStateX n32';
    mkStateX n27']);
  (x56', fun s' : StateX => [
    mkStateX n51';
    mkStateX n49';
    mkStateX (tableX s');
    mkStateX n11';
    mkStateX n38';
    mkStateX n76';
    mkStateX n9';
    mkStateX n77']);
  (x57', fun s' : StateX => [
    mkStateX n33';
    mkStateX (tableX s');
    mkStateX n7';
    mkStateX n13';
    mkStateX n21';
    mkStateX n36';
    mkStateX n42';
    mkStateX n57';
    mkStateX n68']);
  (x58', fun s' : StateX => [
    mkStateX n79';
    mkStateX n80';
    mkStateX (tableX s');
    mkStateX n37';
    mkStateX n30';
    mkStateX n31';
    mkStateX n71';
    mkStateX n8';
    mkStateX n66']);
  (x59', fun s' : StateX => [
    mkStateX n0';
    mkStateX (tableX s');
    mkStateX n1';
    mkStateX n2';
    mkStateX n3';
    mkStateX n8';
    mkStateX n66';
    mkStateX n82']);
  (x60', fun s' : StateX => [
    mkStateX n52';
    mkStateX n49';
    mkStateX (tableX s');
    mkStateX n12';
    mkStateX n30';
    mkStateX n83';
    mkStateX n9';
    mkStateX n75']);
  (x61', fun s' : StateX => [
    mkStateX (tableX s');
    mkStateX n33';
    mkStateX n7';
    mkStateX n42';
    mkStateX n85';
    mkStateX n86';
    mkStateX n16';
    mkStateX n23';
    mkStateX n37']);
  (x62', fun s' : StateX => [
    mkStateX n88';
    mkStateX (tableX s');
    mkStateX n17';
    mkStateX n1';
    mkStateX n2';
    mkStateX n3';
    mkStateX n8';
    mkStateX n66';
    mkStateX n82']);
  (x63', fun s' : StateX => [
    mkStateX n6';
    mkStateX n89';
    mkStateX (tableX s');
    mkStateX n24';
    mkStateX n30';
    mkStateX n31';
    mkStateX n27';
    mkStateX n8';
    mkStateX n66']);
  (x64', fun s' : StateX => [
    mkStateX (tableX s');
    mkStateX n1';
    mkStateX n2';
    mkStateX n3';
    mkStateX n4';
    mkStateX n5';
    mkStateX n6']);
  (x65', fun s' : StateX => [
    mkStateX n91';
    mkStateX n92';
    mkStateX n31';
    mkStateX n37';
    mkStateX n18';
    mkStateX n25';
    mkStateX n26';
    mkStateX n34';
    mkStateX n44';
    mkStateX n93']);
  (x66', fun s' : StateX => [
    mkStateX n46';
    mkStateX n62';
    mkStateX (tableX s');
    mkStateX n30';
    mkStateX n31';
    mkStateX n27';
    mkStateX n9';
    mkStateX n39';
    mkStateX n65']);
  (x67', fun s' : StateX => [
    mkStateX (tableX s');
    mkStateX n0';
    mkStateX n38';
    mkStateX n39';
    mkStateX n96';
    mkStateX n4';
    mkStateX n5';
    mkStateX n6']);
  (x68', fun s' : StateX => [
    mkStateX (tableX s');
    mkStateX n48';
    mkStateX n7';
    mkStateX n38';
    mkStateX n75';
    mkStateX n76';
    mkStateX n4';
    mkStateX n52']);
  (x69', fun s' : StateX => [
    mkStateX (tableX s');
    mkStateX n59';
    mkStateX n6';
    mkStateX n17';
    mkStateX n18';
    mkStateX n25';
    mkStateX n26';
    mkStateX n16';
    mkStateX n23';
    mkStateX n24']);
  (x70', fun s' : StateX => [
    mkStateX (tableX s');
    mkStateX n88';
    mkStateX n17';
    mkStateX n38';
    mkStateX n39';
    mkStateX n96';
    mkStateX n4';
    mkStateX n5';
    mkStateX n6']);
  (x71', fun s' : StateX => [
    mkStateX n98';
    mkStateX n3';
    mkStateX (tableX s');
    mkStateX n38';
    mkStateX n39';
    mkStateX n10';
    mkStateX n32';
    mkStateX n27']);
  (x72', fun s' : StateX => [
    mkStateX (tableX s');
    mkStateX n70';
    mkStateX n33';
    mkStateX n30';
    mkStateX n31';
    mkStateX n71';
    mkStateX n4';
    mkStateX n5']);
  (x73', fun s' : StateX => [
    mkStateX (tableX s');
    mkStateX n17';
    mkStateX n7';
    mkStateX n42';
    mkStateX n85';
    mkStateX n99';
    mkStateX n16';
    mkStateX n23';
    mkStateX n24']);
  (x74', fun s' : StateX => [
    mkStateX n46';
    mkStateX n81';
    mkStateX (tableX s');
    mkStateX n30';
    mkStateX n31';
    mkStateX n27';
    mkStateX n8';
    mkStateX n66';
    mkStateX n82']);
  (x75', fun s' : StateX => [
    mkStateX n6';
    mkStateX n101';
    mkStateX (tableX s');
    mkStateX n24';
    mkStateX n30';
    mkStateX n31';
    mkStateX n27';
    mkStateX n9';
    mkStateX n39']);
  (x76', fun s' : StateX => [
    mkStateX (tableX s');
    mkStateX n1';
    mkStateX n2';
    mkStateX n69';
    mkStateX n4';
    mkStateX n5';
    mkStateX n79']);
  (x77', fun s' : StateX => [
    mkStateX n17';
    mkStateX (tableX s');
    mkStateX n2';
    mkStateX n33';
    mkStateX n13';
    mkStateX n21';
    mkStateX n22';
    mkStateX n34';
    mkStateX n44';
    mkStateX n93']);
  (x78', fun s' : StateX => [
    mkStateX n95';
    mkStateX n62';
    mkStateX (tableX s');
    mkStateX n38';
    mkStateX n39';
    mkStateX n96';
    mkStateX n9';
    mkStateX n65']);
  (x79', fun s' : StateX => [
    mkStateX n84';
    mkStateX n2';
    mkStateX (tableX s');
    mkStateX n8';
    mkStateX n86';
    mkStateX n9';
    mkStateX n39';
    mkStateX n31']);
  (x80', fun s' : StateX => [
    mkStateX n51';
    mkStateX n50';
    mkStateX (tableX s');
    mkStateX n15';
    mkStateX n11';
    mkStateX n38';
    mkStateX n75';
    mkStateX n10';
    mkStateX n83']);
  (x81', fun s' : StateX => [
    mkStateX n23';
    mkStateX n67';
    mkStateX n11';
    mkStateX n40';
    mkStateX n44';
    mkStateX n29';
    mkStateX n42';
    mkStateX (tableX s');
    mkStateX n68']);
  (x82', fun s' : StateX => [
    mkStateX (tableX s');
    mkStateX n70';
    mkStateX n33';
    mkStateX n8';
    mkStateX n63';
    mkStateX n104';
    mkStateX n4';
    mkStateX n5';
    mkStateX n79']);
  (x83', fun s' : StateX => [
    mkStateX (tableX s');
    mkStateX n0';
    mkStateX n8';
    mkStateX n63';
    mkStateX n64';
    mkStateX n4';
    mkStateX n5';
    mkStateX n6']);
  (x84', fun s' : StateX => [
    mkStateX n52';
    mkStateX n50';
    mkStateX (tableX s');
    mkStateX n12';
    mkStateX n30';
    mkStateX n77';
    mkStateX n10';
    mkStateX n76']);
  (x85', fun s' : StateX => [
    mkStateX n106';
    mkStateX n55';
    mkStateX n16';
    mkStateX n42';
    mkStateX n85';
    mkStateX n99';
    mkStateX n57';
    mkStateX n58']);
  (x86', fun s' : StateX => [
    mkStateX n61';
    mkStateX n81';
    mkStateX (tableX s');
    mkStateX n8';
    mkStateX n63';
    mkStateX n64';
    mkStateX n66';
    mkStateX n82']);
  (x87', fun s' : StateX => [
    mkStateX n0';
    mkStateX (tableX s');
    mkStateX n1';
    mkStateX n2';
    mkStateX n3';
    mkStateX n9';
    mkStateX n39';
    mkStateX n65']);
  (x88', fun s' : StateX => [
    mkStateX n48';
    mkStateX (tableX s');
    mkStateX n7';
    mkStateX n1';
    mkStateX n49';
    mkStateX n10';
    mkStateX n76';
    mkStateX n83']);
  (x89', fun s' : StateX => [
    mkStateX n37';
    mkStateX n67';
    mkStateX n12';
    mkStateX n18';
    mkStateX n25';
    mkStateX n43';
    mkStateX n42';
    mkStateX n57';
    mkStateX (tableX s')]);
  (x90', fun s' : StateX => [
    mkStateX (tableX s');
    mkStateX n88';
    mkStateX n17';
    mkStateX n8';
    mkStateX n63';
    mkStateX n64';
    mkStateX n4';
    mkStateX n5';
    mkStateX n6']);
  (x91', fun s' : StateX => [
    mkStateX (tableX s');
    mkStateX n0';
    mkStateX n30';
    mkStateX n31';
    mkStateX n27';
    mkStateX n4';
    mkStateX n5';
    mkStateX n6']);
  (x92', fun s' : StateX => [
    mkStateX (tableX s');
    mkStateX n48';
    mkStateX n7';
    mkStateX n30';
    mkStateX n77';
    mkStateX n83';
    mkStateX n4';
    mkStateX n51']);
  (x93', fun s' : StateX => [
    mkStateX n98';
    mkStateX n22';
    mkStateX n32';
    mkStateX n36';
    mkStateX n23';
    mkStateX n40';
    mkStateX n44';
    mkStateX (tableX s');
    mkStateX n28';
    mkStateX n29';
    mkStateX n26']);
  (x94', fun s' : StateX => [
    mkStateX n108';
    mkStateX n110';
    mkStateX (tableX s');
    mkStateX n74';
    mkStateX n8';
    mkStateX n63';
    mkStateX n64';
    mkStateX n9';
    mkStateX n39';
    mkStateX n65']);
  (x95', fun s' : StateX => [
    mkStateX n48';
    mkStateX (tableX s');
    mkStateX n7';
    mkStateX n1';
    mkStateX n50';
    mkStateX n9';
    mkStateX n75';
    mkStateX n77']);
  (x96', fun s' : StateX => [
    mkStateX n84';
    mkStateX n36';
    mkStateX n15';
    mkStateX n16';
    mkStateX n42';
    mkStateX n85';
    mkStateX (tableX s');
    mkStateX n28';
    mkStateX n29';
    mkStateX n43']);
  (x97', fun s' : StateX => [
    mkStateX n95';
    mkStateX n47';
    mkStateX (tableX s');
    mkStateX n38';
    mkStateX n39';
    mkStateX n96';
    mkStateX n10';
    mkStateX n32';
    mkStateX n27']);
  (x98', fun s' : StateX => [
    mkStateX n79';
    mkStateX n69';
    mkStateX (tableX s');
    mkStateX n37';
    mkStateX n30';
    mkStateX n31';
    mkStateX n10';
    mkStateX n32']);
  (x99', fun s' : StateX => [
    mkStateX n98';
    mkStateX n101';
    mkStateX n39';
    mkStateX n23';
    mkStateX n40';
    mkStateX n44';
    mkStateX n56';
    mkStateX n34';
    mkStateX n93'])].

(* List 2: the successors of a state under Next *)
Definition next2' : list (StateX * (StateX -> list StateX)) := [
  (x100', fun s' : StateX => [
    mkStateX n97';
    mkStateX n87';
    mkStateX (tableX s');
    mkStateX n98';
    mkStateX n38';
    mkStateX n39';
    mkStateX n96';
    mkStateX n8';
    mkStateX n66';
    mkStateX n82']);
  (x101', fun s' : StateX => [
    mkStateX n74';
    mkStateX n22';
    mkStateX n15';
    mkStateX n16';
    mkStateX n42';
    mkStateX n85';
    mkStateX (tableX s');
    mkStateX n28';
    mkStateX n29';
    mkStateX n26']);
  (x102', fun s' : StateX => [
    mkStateX n70';
    mkStateX (tableX s');
    mkStateX n33';
    mkStateX n1';
    mkStateX n2';
    mkStateX n69';
    mkStateX n8';
    mkStateX n66';
    mkStateX n78']);
  (x103', fun s' : StateX => [
    mkStateX n54';
    mkStateX n72';
    mkStateX n32';
    mkStateX n36';
    mkStateX n23';
    mkStateX n40';
    mkStateX n44';
    mkStateX n56';
    mkStateX n28';
    mkStateX n29';
    mkStateX n26']);
  (x104', fun s' : StateX => [
    mkStateX n88';
    mkStateX (tableX s');
    mkStateX n17';
    mkStateX n1';
    mkStateX n2';
    mkStateX n3';
    mkStateX n9';
    mkStateX n39';
    mkStateX n65']);
  (x105', fun s' : StateX => [
    mkStateX n59';
    mkStateX (tableX s');
    mkStateX n2';
    mkStateX n33';
    mkStateX n13';
    mkStateX n21';
    mkStateX n22';
    mkStateX n34';
    mkStateX n44';
    mkStateX n93']);
  (x106', fun s' : StateX => [
    mkStateX n95';
    mkStateX n81';
    mkStateX (tableX s');
    mkStateX n38';
    mkStateX n39';
    mkStateX n96';
    mkStateX n8';
    mkStateX n66';
    mkStateX n82']);
  (x107', fun s' : StateX => [
    mkStateX n54';
    mkStateX n92';
    mkStateX n39';
    mkStateX n23';
    mkStateX n40';
    mkStateX n44';
    mkStateX n56';
    mkStateX n34';
    mkStateX n93']);
  (x108', fun s' : StateX => [
    mkStateX n97';
    mkStateX n110';
    mkStateX (tableX s');
    mkStateX n98';
    mkStateX n38';
    mkStateX n39';
    mkStateX n96';
    mkStateX n9';
    mkStateX n65']);
  (x109', fun s' : StateX => [
    mkStateX n106';
    mkStateX n72';
    mkStateX n15';
    mkStateX n16';
    mkStateX n42';
    mkStateX n85';
    mkStateX n99';
    mkStateX n28';
    mkStateX n29';
    mkStateX n26']);
  (x110', fun s' : StateX => [
    mkStateX n103';
    mkStateX n69';
    mkStateX (tableX s');
    mkStateX n36';
    mkStateX n84';
    mkStateX n8';
    mkStateX n63';
    mkStateX n10';
    mkStateX n32';
    mkStateX n71']);
  (x111', fun s' : StateX => [
    mkStateX n74';
    mkStateX n101';
    mkStateX n14';
    mkStateX n16';
    mkStateX n42';
    mkStateX n85';
    mkStateX n99';
    mkStateX n34';
    mkStateX n44';
    mkStateX n93']);
  (x112', fun s' : StateX => [
    mkStateX n108';
    mkStateX n87';
    mkStateX (tableX s');
    mkStateX n74';
    mkStateX n8';
    mkStateX n63';
    mkStateX n64';
    mkStateX n66';
    mkStateX n82']);
  (x113', fun s' : StateX => [
    mkStateX n84';
    mkStateX n67';
    mkStateX n16';
    mkStateX n42';
    mkStateX n85';
    mkStateX n86';
    mkStateX n57';
    mkStateX n68']);
  (x114', fun s' : StateX => [
    mkStateX n103';
    mkStateX n80';
    mkStateX (tableX s');
    mkStateX n84';
    mkStateX n8';
    mkStateX n63';
    mkStateX n104';
    mkStateX n66';
    mkStateX n78']);
  (x115', fun s' : StateX => [
    mkStateX n91';
    mkStateX n55';
    mkStateX n12';
    mkStateX n18';
    mkStateX n25';
    mkStateX n26';
    mkStateX n42';
    mkStateX n57';
    mkStateX n58']);
  (x116', fun s' : StateX => [
    mkStateX n24';
    mkStateX n89';
    mkStateX n12';
    mkStateX n18';
    mkStateX n25';
    mkStateX n26';
    mkStateX n42';
    mkStateX n57';
    mkStateX (tableX s')]);
  (x117', fun s' : StateX => [
    mkStateX n84';
    mkStateX n21';
    mkStateX n14';
    mkStateX n16';
    mkStateX n42';
    mkStateX (tableX s');
    mkStateX n86';
    mkStateX n34';
    mkStateX n44';
    mkStateX n25']);
  (x118', fun s' : StateX => [
    mkStateX n91';
    mkStateX n72';
    mkStateX n27';
    mkStateX n24';
    mkStateX n18';
    mkStateX n25';
    mkStateX n26';
    mkStateX n28';
    mkStateX n29']);
  (x119', fun s' : StateX => [
    mkStateX (tableX s');
    mkStateX n17';
    mkStateX n5';
    mkStateX n33';
    mkStateX n40';
    mkStateX n44';
    mkStateX n56';
    mkStateX n16';
    mkStateX n23';
    mkStateX n24']);
  (x120', fun s' : StateX => [
    mkStateX n17';
    mkStateX (tableX s');
    mkStateX n7';
    mkStateX n13';
    mkStateX n21';
    mkStateX n22';
    mkStateX n42';
    mkStateX n57';
    mkStateX n58']);
  (x121', fun s' : StateX => [
    mkStateX n24';
    mkStateX n101';
    mkStateX n31';
    mkStateX n37';
    mkStateX n18';
    mkStateX n25';
    mkStateX n26';
    mkStateX n34';
    mkStateX n44';
    mkStateX (tableX s')]);
  (x122', fun s' : StateX => [
    mkStateX (tableX s');
    mkStateX n59';
    mkStateX n5';
    mkStateX n33';
    mkStateX n40';
    mkStateX n44';
    mkStateX n56';
    mkStateX n16';
    mkStateX n23';
    mkStateX n24']);
  (x123', fun s' : StateX => [
    mkStateX (tableX s');
    mkStateX n59';
    mkStateX n7';
    mkStateX n42';
    mkStateX n85';
    mkStateX n99';
    mkStateX n16';
    mkStateX n23';
    mkStateX n24']);
  (x124', fun s' : StateX => [
    mkStateX n59';
    mkStateX (tableX s');
    mkStateX n7';
    mkStateX n13';
    mkStateX n21';
    mkStateX n22';
    mkStateX n42';
    mkStateX n57';
    mkStateX n58']);
  (x125', fun s' : StateX => [
    mkStateX n106';
    mkStateX n92';
    mkStateX n14';
    mkStateX n16';
    mkStateX n42';
    mkStateX n85';
    mkStateX n99';
    mkStateX n34';
    mkStateX n44';
    mkStateX n93']);
  (x126', fun s' : StateX => [
    mkStateX n98';
    mkStateX n89';
    mkStateX n11';
    mkStateX n40';
    mkStateX n44';
    mkStateX n56';
    mkStateX n42';
    mkStateX n57';
    mkStateX n58']);
  (x127', fun s' : StateX => [
    mkStateX n74';
    mkStateX n89';
    mkStateX n16';
    mkStateX n42';
    mkStateX n85';
    mkStateX n99';
    mkStateX n57';
    mkStateX n58'])].

(* List 3: the truth of the properties in a state *)
Definition truths1' : list (StateX * list bool) := [
  (x0', [true; true]);
  (x1', [true; true]);
  (x2', [true; true]);
  (x3', [true; true]);
  (x4', [true; true]);
  (x5', [true; true]);
  (x6', [true; true]);
  (x7', [true; true]);
  (x8', [true; true]);
  (x9', [true; true]);
  (x10', [true; true]);
  (x11', [true; true]);
  (x12', [true; true]);
  (x13', [true; true]);
  (x14', [true; true]);
  (x15', [true; true]);
  (x16', [true; true]);
  (x17', [true; true]);
  (x18', [true; true]);
  (x19', [true; true]);
  (x20', [true; true]);
  (x21', [true; true]);
  (x22', [true; true]);
  (x23', [true; true]);
  (x24', [true; true]);
  (x25', [true; true]);
  (x26', [true; true]);
  (x27', [true; true]);
  (x28', [true; true]);
  (x29', [true; true]);
  (x30', [true; true]);
  (x31', [true; true]);
  (x32', [true; true]);
  (x33', [true; true]);
  (x34', [true; true]);
  (x35', [true; true]);
  (x36', [true; true]);
  (x37', [true; true]);
  (x38', [true; true]);
  (x39', [true; true]);
  (x40', [true; true]);
  (x41', [true; true]);
  (x42', [true; true]);
  (x43', [true; true]);
  (x44', [true; true]);
  (x45', [false; false]);
  (x46', [false; false]);
  (x47', [false; true]);
  (x48', [true; false]);
  (x49', [true; true]);
  (x50', [false; false]);
  (x51', [false; false]);
  (x52', [false; true]);
  (x53', [true; false]);
  (x54', [false; false]);
  (x55', [false; false]);
  (x56', [false; true]);
  (x57', [true; false]);
  (x58', [false; false]);
  (x59', [false; false]);
  (x60', [false; true]);
  (x61', [true; false]);
  (x62', [false; false]);
  (x63', [false; false]);
  (x64', [false; true]);
  (x65', [true; false]);
  (x66', [false; false]);
  (x67', [false; false]);
  (x68', [false; true]);
  (x69', [true; false]);
  (x70', [false; false]);
  (x71', [false; false]);
  (x72', [false; true]);
  (x73', [true; false]);
  (x74', [false; false]);
  (x75', [false; false]);
  (x76', [false; true]);
  (x77', [true; false]);
  (x78', [false; false]);
  (x79', [false; false]);
  (x80', [false; true]);
  (x81', [true; false]);
  (x82', [false; false]);
  (x83', [false; false]);
  (x84', [false; true]);
  (x85', [true; false]);
  (x86', [false; false]);
  (x87', [false; false]);
  (x88', [false; true]);
  (x89', [true; false]);
  (x90', [false; false]);
  (x91', [false; false]);
  (x92', [false; true]);
  (x93', [true; false]);
  (x94', [false; false]);
  (x95', [false; true]);
  (x96', [true; false]);
  (x97', [false; false]);
  (x98', [false; true]);
  (x99', [true; false])].

(* List 4: the truth of the properties in a state *)
Definition truths2' : list (StateX * list bool) := [
  (x100', [false; false]);
  (x101', [true; false]);
  (x102', [false; false]);
  (x103', [true; false]);
  (x104', [false; false]);
  (x105', [true; false]);
  (x106', [false; false]);
  (x107', [true; false]);
  (x108', [false; false]);
  (x109', [true; false]);
  (x110', [false; false]);
  (x111', [true; false]);
  (x112', [false; false]);
  (x113', [true; false]);
  (x114', [false; false]);
  (x115', [true; false]);
  (x116', [true; false]);
  (x117', [true; false]);
  (x118', [true; false]);
  (x119', [true; false]);
  (x120', [true; false]);
  (x121', [true; false]);
  (x122', [true; false]);
  (x123', [true; false]);
  (x124', [true; false]);
  (x125', [true; false]);
  (x126', [true; false]);
  (x127', [true; false])].

Definition checked' : list (list bool) := [
  map next_ok' next1';
  map next_ok' next2';
  map truths_ok' truths1';
  map truths_ok' truths2'].

Definition all_cases : bool := every' (every' (fun b : bool => b)) checked'.

Theorem agree : all_cases = true.
Proof.
  first
    [ vm_compute; reflexivity
    | let w := eval vm_compute in (wrong' 1 checked') in
      fail 1 "These cases disagree, each as (list, case):" w ].
Qed.
