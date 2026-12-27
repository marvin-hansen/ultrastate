(* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
 *
 * Licensed under the Apache License, Version 2.0 (the "License").
 * SPDX-License-Identifier: Apache-2.0
 *)
(* The cases of states at config/Three.cfg, part 1. *)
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
Definition next_ok' (c : StateX * (StateX -> list StateX)) : bool :=
  let (x, f) := c in same_set' same_state' (nextX x) (f x).
Definition truths_ok' (c : StateX * list bool) : bool :=
  let (x, t) := c in seq' Bool.eqb [FirstIsEarliestX x; NoneEarlierX x] t.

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
Definition x0' : StateX := mkStateX n0'.
Definition x1' : StateX := mkStateX n4'.
Definition x2' : StateX := mkStateX n7'.
Definition x3' : StateX := mkStateX n2'.
Definition x4' : StateX := mkStateX n18'.
Definition x5' : StateX := mkStateX n21'.
Definition x6' : StateX := mkStateX n26'.
Definition x7' : StateX := mkStateX n31'.
Definition x8' : StateX := mkStateX n32'.
Definition x9' : StateX := mkStateX n22'.
Definition x10' : StateX := mkStateX n38'.
Definition x11' : StateX := mkStateX n42'.
Definition x12' : StateX := mkStateX n43'.
Definition x13' : StateX := mkStateX n8'.
Definition x14' : StateX := mkStateX n19'.
Definition x15' : StateX := mkStateX n49'.
Definition x16' : StateX := mkStateX n50'.
Definition x17' : StateX := mkStateX n24'.
Definition x18' : StateX := mkStateX n52'.
Definition x19' : StateX := mkStateX n53'.
Definition x20' : StateX := mkStateX n54'.
Definition x21' : StateX := mkStateX n14'.
Definition x22' : StateX := mkStateX n17'.
Definition x23' : StateX := mkStateX n55'.
Definition x24' : StateX := mkStateX n35'.
Definition x25' : StateX := mkStateX n20'.
Definition x26' : StateX := mkStateX n59'.
Definition x27' : StateX := mkStateX n60'.
Definition x28' : StateX := mkStateX n45'.
Definition x29' : StateX := mkStateX n39'.
Definition x30' : StateX := mkStateX n41'.
Definition x31' : StateX := mkStateX n40'.
Definition x32' : StateX := mkStateX n29'.
Definition x33' : StateX := mkStateX n1'.
Definition x34' : StateX := mkStateX n47'.
Definition x35' : StateX := mkStateX n34'.
Definition x36' : StateX := mkStateX n33'.
Definition x37' : StateX := mkStateX n30'.
Definition x38' : StateX := mkStateX n28'.
Definition x39' : StateX := mkStateX n27'.
Definition x40' : StateX := mkStateX n58'.
Definition x41' : StateX := mkStateX n37'.
Definition x42' : StateX := mkStateX n51'.
Definition x43' : StateX := mkStateX n13'.
Definition x44' : StateX := mkStateX n25'.
Definition x45' : StateX := mkStateX n61'.
Definition x46' : StateX := mkStateX n56'.
Definition x47' : StateX := mkStateX n57'.
Definition x48' : StateX := mkStateX n16'.
Definition x49' : StateX := mkStateX n23'.
Definition x50' : StateX := mkStateX n46'.
Definition x51' : StateX := mkStateX n6'.
Definition x52' : StateX := mkStateX n12'.
Definition x53' : StateX := mkStateX n11'.
Definition x54' : StateX := mkStateX n44'.
Definition x55' : StateX := mkStateX n36'.
Definition x56' : StateX := mkStateX n48'.
Definition x57' : StateX := mkStateX n5'.
Definition x58' : StateX := mkStateX n3'.
Definition x59' : StateX := mkStateX n10'.
Definition x60' : StateX := mkStateX n15'.
Definition x61' : StateX := mkStateX n9'.
Definition x62' : StateX := mkStateX n62'.
Definition x63' : StateX := mkStateX n69'.
Definition x64' : StateX := mkStateX n70'.
Definition x65' : StateX := mkStateX n74'.
Definition x66' : StateX := mkStateX n75'.
Definition x67' : StateX := mkStateX n76'.
Definition x68' : StateX := mkStateX n80'.
Definition x69' : StateX := mkStateX n82'.
Definition x70' : StateX := mkStateX n86'.
Definition x71' : StateX := mkStateX n88'.
Definition x72' : StateX := mkStateX n94'.
Definition x73' : StateX := mkStateX n84'.
Definition x74' : StateX := mkStateX n97'.
Definition x75' : StateX := mkStateX n63'.
Definition x76' : StateX := mkStateX n81'.
Definition x77' : StateX := mkStateX n73'.
Definition x78' : StateX := mkStateX n102'.
Definition x79' : StateX := mkStateX n105'.
Definition x80' : StateX := mkStateX n78'.
Definition x81' : StateX := mkStateX n77'.
Definition x82' : StateX := mkStateX n109'.
Definition x83' : StateX := mkStateX n114'.
Definition x84' : StateX := mkStateX n95'.
Definition x85' : StateX := mkStateX n71'.
Definition x86' : StateX := mkStateX n116'.
Definition x87' : StateX := mkStateX n119'.
Definition x88' : StateX := mkStateX n123'.
Definition x89' : StateX := mkStateX n72'.
Definition x90' : StateX := mkStateX n125'.
Definition x91' : StateX := mkStateX n130'.
Definition x92' : StateX := mkStateX n133'.
Definition x93' : StateX := mkStateX n83'.
Definition x94' : StateX := mkStateX n118'.
Definition x95' : StateX := mkStateX n135'.
Definition x96' : StateX := mkStateX n89'.
Definition x97' : StateX := mkStateX n85'.
Definition x98' : StateX := mkStateX n98'.
Definition x99' : StateX := mkStateX n131'.
Definition x100' : StateX := mkStateX n138'.
Definition x101' : StateX := mkStateX n104'.
Definition x102' : StateX := mkStateX n139'.
Definition x103' : StateX := mkStateX n92'.
Definition x104' : StateX := mkStateX n141'.
Definition x105' : StateX := mkStateX n147'.
Definition x106' : StateX := mkStateX n120'.
Definition x107' : StateX := mkStateX n148'.
Definition x108' : StateX := mkStateX n64'.
Definition x109' : StateX := mkStateX n68'.
Definition x110' : StateX := mkStateX n110'.
Definition x111' : StateX := mkStateX n150'.
Definition x112' : StateX := mkStateX n79'.
Definition x113' : StateX := mkStateX n106'.
Definition x114' : StateX := mkStateX n151'.
Definition x115' : StateX := mkStateX n108'.
Definition x116' : StateX := mkStateX n152'.
Definition x117' : StateX := mkStateX n67'.
Definition x118' : StateX := mkStateX n145'.
Definition x119' : StateX := mkStateX n96'.
Definition x120' : StateX := mkStateX n65'.
Definition x121' : StateX := mkStateX n140'.
Definition x122' : StateX := mkStateX n113'.
Definition x123' : StateX := mkStateX n101'.
Definition x124' : StateX := mkStateX n132'.
Definition x125' : StateX := mkStateX n115'.
Definition x126' : StateX := mkStateX n153'.
Definition x127' : StateX := mkStateX n90'.
Definition x128' : StateX := mkStateX n155'.
Definition x129' : StateX := mkStateX n121'.
Definition x130' : StateX := mkStateX n111'.
Definition x131' : StateX := mkStateX n124'.
Definition x132' : StateX := mkStateX n154'.
Definition x133' : StateX := mkStateX n66'.
Definition x134' : StateX := mkStateX n157'.
Definition x135' : StateX := mkStateX n136'.
Definition x136' : StateX := mkStateX n137'.
Definition x137' : StateX := mkStateX n93'.
Definition x138' : StateX := mkStateX n158'.
Definition x139' : StateX := mkStateX n122'.
Definition x140' : StateX := mkStateX n128'.
Definition x141' : StateX := mkStateX n107'.
Definition x142' : StateX := mkStateX n100'.
Definition x143' : StateX := mkStateX n91'.
Definition x144' : StateX := mkStateX n126'.
Definition x145' : StateX := mkStateX n134'.
Definition x146' : StateX := mkStateX n87'.
Definition x147' : StateX := mkStateX n160'.
Definition x148' : StateX := mkStateX n103'.
Definition x149' : StateX := mkStateX n159'.
Definition x150' : StateX := mkStateX n146'.
Definition x151' : StateX := mkStateX n129'.
Definition x152' : StateX := mkStateX n143'.
Definition x153' : StateX := mkStateX n142'.
Definition x154' : StateX := mkStateX n156'.
Definition x155' : StateX := mkStateX n144'.
Definition x156' : StateX := mkStateX n112'.
Definition x157' : StateX := mkStateX n161'.
Definition x158' : StateX := mkStateX n117'.
Definition x159' : StateX := mkStateX n149'.
Definition x160' : StateX := mkStateX n127'.
Definition x161' : StateX := mkStateX n99'.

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
    mkStateX n3';
    mkStateX n10';
    mkStateX n11']);
  (x2', fun s' : StateX => [
    mkStateX (tableX s');
    mkStateX n0';
    mkStateX n12';
    mkStateX n13';
    mkStateX n14';
    mkStateX n15';
    mkStateX n16';
    mkStateX n17']);
  (x3', fun s' : StateX => [
    mkStateX n7';
    mkStateX (tableX s');
    mkStateX n1';
    mkStateX n18';
    mkStateX n9';
    mkStateX n19';
    mkStateX n20']);
  (x4', fun s' : StateX => [
    mkStateX n3';
    mkStateX n21';
    mkStateX (tableX s');
    mkStateX n14';
    mkStateX n22';
    mkStateX n23';
    mkStateX n24';
    mkStateX n25']);
  (x5', fun s' : StateX => [
    mkStateX n26';
    mkStateX (tableX s');
    mkStateX n2';
    mkStateX n7';
    mkStateX n12';
    mkStateX n27';
    mkStateX n23';
    mkStateX n28';
    mkStateX n29']);
  (x6', fun s' : StateX => [
    mkStateX (tableX s');
    mkStateX n0';
    mkStateX n12';
    mkStateX n21';
    mkStateX n14';
    mkStateX n30';
    mkStateX n16';
    mkStateX n31']);
  (x7', fun s' : StateX => [
    mkStateX (tableX s');
    mkStateX n26';
    mkStateX n6';
    mkStateX n7';
    mkStateX n32';
    mkStateX n29';
    mkStateX n33';
    mkStateX n34';
    mkStateX n16']);
  (x8', fun s' : StateX => [
    mkStateX n31';
    mkStateX (tableX s');
    mkStateX n12';
    mkStateX n29';
    mkStateX n35';
    mkStateX n36';
    mkStateX n37']);
  (x9', fun s' : StateX => [
    mkStateX n14';
    mkStateX n12';
    mkStateX (tableX s');
    mkStateX n27';
    mkStateX n38';
    mkStateX n39';
    mkStateX n40']);
  (x10', fun s' : StateX => [
    mkStateX n30';
    mkStateX n12';
    mkStateX (tableX s');
    mkStateX n23';
    mkStateX n41';
    mkStateX n42';
    mkStateX n36']);
  (x11', fun s' : StateX => [
    mkStateX n43';
    mkStateX n37';
    mkStateX n38';
    mkStateX (tableX s');
    mkStateX n44';
    mkStateX n45';
    mkStateX n36']);
  (x12', fun s' : StateX => [
    mkStateX (tableX s');
    mkStateX n16';
    mkStateX n30';
    mkStateX n42';
    mkStateX n44';
    mkStateX n46';
    mkStateX n34']);
  (x13', fun s' : StateX => [
    mkStateX n30';
    mkStateX n1';
    mkStateX (tableX s');
    mkStateX n23';
    mkStateX n22';
    mkStateX n47';
    mkStateX n48']);
  (x14', fun s' : StateX => [
    mkStateX n5';
    mkStateX (tableX s');
    mkStateX n21';
    mkStateX n16';
    mkStateX n49';
    mkStateX n24';
    mkStateX n50';
    mkStateX n29']);
  (x15', fun s' : StateX => [
    mkStateX n16';
    mkStateX (tableX s');
    mkStateX n12';
    mkStateX n28';
    mkStateX n39';
    mkStateX n47';
    mkStateX n32']);
  (x16', fun s' : StateX => [
    mkStateX n10';
    mkStateX n19';
    mkStateX n23';
    mkStateX n43';
    mkStateX n47';
    mkStateX (tableX s');
    mkStateX n24';
    mkStateX n51']);
  (x17', fun s' : StateX => [
    mkStateX n52';
    mkStateX n28';
    mkStateX n27';
    mkStateX n46';
    mkStateX n39';
    mkStateX (tableX s');
    mkStateX n44';
    mkStateX n53']);
  (x18', fun s' : StateX => [
    mkStateX (tableX s');
    mkStateX n16';
    mkStateX n14';
    mkStateX n39';
    mkStateX n24';
    mkStateX n43';
    mkStateX n33']);
  (x19', fun s' : StateX => [
    mkStateX n33';
    mkStateX n29';
    mkStateX n27';
    mkStateX n35';
    mkStateX (tableX s');
    mkStateX n51';
    mkStateX n54']);
  (x20', fun s' : StateX => [
    mkStateX n46';
    mkStateX n28';
    mkStateX n27';
    mkStateX n45';
    mkStateX (tableX s');
    mkStateX n44';
    mkStateX n53']);
  (x21', fun s' : StateX => [
    mkStateX (tableX s');
    mkStateX n26';
    mkStateX n41';
    mkStateX n27';
    mkStateX n30';
    mkStateX n46';
    mkStateX n33']);
  (x22', fun s' : StateX => [
    mkStateX (tableX s');
    mkStateX n7';
    mkStateX n6';
    mkStateX n32';
    mkStateX n55';
    mkStateX n33';
    mkStateX n56';
    mkStateX n16']);
  (x23', fun s' : StateX => [
    mkStateX n17';
    mkStateX (tableX s');
    mkStateX n13';
    mkStateX n20';
    mkStateX n32';
    mkStateX n53';
    mkStateX n57';
    mkStateX n28']);
  (x24', fun s' : StateX => [
    mkStateX n33';
    mkStateX n32';
    mkStateX n41';
    mkStateX (tableX s');
    mkStateX n53';
    mkStateX n36';
    mkStateX n45']);
  (x25', fun s' : StateX => [
    mkStateX n17';
    mkStateX (tableX s');
    mkStateX n13';
    mkStateX n58';
    mkStateX n25';
    mkStateX n59';
    mkStateX n19']);
  (x26', fun s' : StateX => [
    mkStateX n56';
    mkStateX n55';
    mkStateX n60';
    mkStateX (tableX s');
    mkStateX n48';
    mkStateX n25';
    mkStateX n50']);
  (x27', fun s' : StateX => [
    mkStateX n15';
    mkStateX n13';
    mkStateX (tableX s');
    mkStateX n9';
    mkStateX n38';
    mkStateX n27';
    mkStateX n44';
    mkStateX n57']);
  (x28', fun s' : StateX => [
    mkStateX n46';
    mkStateX n37';
    mkStateX n41';
    mkStateX (tableX s');
    mkStateX n54';
    mkStateX n42';
    mkStateX n35']);
  (x29', fun s' : StateX => [
    mkStateX n46';
    mkStateX n37';
    mkStateX n41';
    mkStateX (tableX s');
    mkStateX n54';
    mkStateX n42';
    mkStateX n35']);
  (x30', fun s' : StateX => [
    mkStateX n14';
    mkStateX n12';
    mkStateX (tableX s');
    mkStateX n27';
    mkStateX n38';
    mkStateX n45';
    mkStateX n35']);
  (x31', fun s' : StateX => [
    mkStateX n33';
    mkStateX n32';
    mkStateX n22';
    mkStateX (tableX s');
    mkStateX n53';
    mkStateX n36';
    mkStateX n39']);
  (x32', fun s' : StateX => [
    mkStateX n31';
    mkStateX (tableX s');
    mkStateX n21';
    mkStateX n20';
    mkStateX n17';
    mkStateX n32';
    mkStateX n53';
    mkStateX n51';
    mkStateX n28']);
  (x33', fun s' : StateX => [
    mkStateX n26';
    mkStateX (tableX s');
    mkStateX n21';
    mkStateX n22';
    mkStateX n8';
    mkStateX n49';
    mkStateX n58']);
  (x34', fun s' : StateX => [
    mkStateX n43';
    mkStateX n49';
    mkStateX n38';
    mkStateX (tableX s');
    mkStateX n44';
    mkStateX n39';
    mkStateX n36']);
  (x35', fun s' : StateX => [
    mkStateX (tableX s');
    mkStateX n31';
    mkStateX n30';
    mkStateX n11';
    mkStateX n17';
    mkStateX n36';
    mkStateX n51';
    mkStateX n33';
    mkStateX n43']);
  (x36', fun s' : StateX => [
    mkStateX (tableX s');
    mkStateX n31';
    mkStateX n14';
    mkStateX n35';
    mkStateX n53';
    mkStateX n34';
    mkStateX n46']);
  (x37', fun s' : StateX => [
    mkStateX (tableX s');
    mkStateX n26';
    mkStateX n4';
    mkStateX n7';
    mkStateX n38';
    mkStateX n23';
    mkStateX n14';
    mkStateX n43';
    mkStateX n34']);
  (x38', fun s' : StateX => [
    mkStateX n16';
    mkStateX (tableX s');
    mkStateX n21';
    mkStateX n37';
    mkStateX n54';
    mkStateX n44';
    mkStateX n29']);
  (x39', fun s' : StateX => [
    mkStateX n14';
    mkStateX n21';
    mkStateX (tableX s');
    mkStateX n41';
    mkStateX n23';
    mkStateX n54';
    mkStateX n53']);
  (x40', fun s' : StateX => [
    mkStateX n31';
    mkStateX (tableX s');
    mkStateX n1';
    mkStateX n29';
    mkStateX n40';
    mkStateX n48';
    mkStateX n49']);
  (x41', fun s' : StateX => [
    mkStateX n16';
    mkStateX (tableX s');
    mkStateX n12';
    mkStateX n28';
    mkStateX n45';
    mkStateX n42';
    mkStateX n32']);
  (x42', fun s' : StateX => [
    mkStateX n34';
    mkStateX n29';
    mkStateX n23';
    mkStateX n59';
    mkStateX n56';
    mkStateX n36';
    mkStateX (tableX s');
    mkStateX n53';
    mkStateX n44']);
  (x43', fun s' : StateX => [
    mkStateX n7';
    mkStateX (tableX s');
    mkStateX n2';
    mkStateX n12';
    mkStateX n27';
    mkStateX n60';
    mkStateX n28';
    mkStateX n55']);
  (x44', fun s' : StateX => [
    mkStateX n61';
    mkStateX n29';
    mkStateX n18';
    mkStateX n33';
    mkStateX n40';
    mkStateX (tableX s');
    mkStateX n51';
    mkStateX n24']);
  (x45', fun s' : StateX => [
    mkStateX (tableX s');
    mkStateX n31';
    mkStateX n3';
    mkStateX n40';
    mkStateX n25';
    mkStateX n34';
    mkStateX n52']);
  (x46', fun s' : StateX => [
    mkStateX (tableX s');
    mkStateX n17';
    mkStateX n15';
    mkStateX n11';
    mkStateX n36';
    mkStateX n57';
    mkStateX n33';
    mkStateX n43']);
  (x47', fun s' : StateX => [
    mkStateX n56';
    mkStateX n55';
    mkStateX n60';
    mkStateX n59';
    mkStateX n36';
    mkStateX (tableX s');
    mkStateX n53';
    mkStateX n44']);
  (x48', fun s' : StateX => [
    mkStateX (tableX s');
    mkStateX n26';
    mkStateX n37';
    mkStateX n28';
    mkStateX n46';
    mkStateX n43';
    mkStateX n31']);
  (x49', fun s' : StateX => [
    mkStateX n30';
    mkStateX n21';
    mkStateX (tableX s');
    mkStateX n9';
    mkStateX n15';
    mkStateX n38';
    mkStateX n27';
    mkStateX n44';
    mkStateX n51']);
  (x50', fun s' : StateX => [
    mkStateX (tableX s');
    mkStateX n16';
    mkStateX n14';
    mkStateX n45';
    mkStateX n54';
    mkStateX n43';
    mkStateX n33']);
  (x51', fun s' : StateX => [
    mkStateX (tableX s');
    mkStateX n7';
    mkStateX n58';
    mkStateX n20';
    mkStateX n61';
    mkStateX n11';
    mkStateX n5']);
  (x52', fun s' : StateX => [
    mkStateX n26';
    mkStateX (tableX s');
    mkStateX n21';
    mkStateX n41';
    mkStateX n38';
    mkStateX n37';
    mkStateX n32']);
  (x53', fun s' : StateX => [
    mkStateX (tableX s');
    mkStateX n17';
    mkStateX n15';
    mkStateX n48';
    mkStateX n59';
    mkStateX n61';
    mkStateX n10']);
  (x54', fun s' : StateX => [
    mkStateX n43';
    mkStateX n28';
    mkStateX n23';
    mkStateX n42';
    mkStateX (tableX s');
    mkStateX n54';
    mkStateX n51']);
  (x55', fun s' : StateX => [
    mkStateX n34';
    mkStateX n32';
    mkStateX n38';
    mkStateX (tableX s');
    mkStateX n51';
    mkStateX n35';
    mkStateX n42']);
  (x56', fun s' : StateX => [
    mkStateX n34';
    mkStateX n58';
    mkStateX n8';
    mkStateX (tableX s');
    mkStateX n51';
    mkStateX n40';
    mkStateX n47']);
  (x57', fun s' : StateX => [
    mkStateX (tableX s');
    mkStateX n26';
    mkStateX n49';
    mkStateX n19';
    mkStateX n52';
    mkStateX n10';
    mkStateX n31']);
  (x58', fun s' : StateX => [
    mkStateX (tableX s');
    mkStateX n26';
    mkStateX n22';
    mkStateX n18';
    mkStateX n30';
    mkStateX n52';
    mkStateX n61']);
  (x59', fun s' : StateX => [
    mkStateX (tableX s');
    mkStateX n5';
    mkStateX n30';
    mkStateX n16';
    mkStateX n47';
    mkStateX n50';
    mkStateX n52';
    mkStateX n34']);
  (x60', fun s' : StateX => [
    mkStateX (tableX s');
    mkStateX n7';
    mkStateX n4';
    mkStateX n38';
    mkStateX n60';
    mkStateX n14';
    mkStateX n43';
    mkStateX n56']);
  (x61', fun s' : StateX => [
    mkStateX n15';
    mkStateX n13';
    mkStateX (tableX s');
    mkStateX n8';
    mkStateX n18';
    mkStateX n50';
    mkStateX n59']);
  (x62', fun s' : StateX => [
    mkStateX n63';
    mkStateX n64';
    mkStateX (tableX s');
    mkStateX n65';
    mkStateX n22';
    mkStateX n66';
    mkStateX n67';
    mkStateX n39';
    mkStateX n68']);
  (x63', fun s' : StateX => [
    mkStateX (tableX s');
    mkStateX n0';
    mkStateX n58';
    mkStateX n20';
    mkStateX n61';
    mkStateX n11';
    mkStateX n5';
    mkStateX n6']);
  (x64', fun s' : StateX => [
    mkStateX (tableX s');
    mkStateX n71';
    mkStateX n26';
    mkStateX n58';
    mkStateX n72';
    mkStateX n61';
    mkStateX n73';
    mkStateX n5']);
  (x65', fun s' : StateX => [
    mkStateX n75';
    mkStateX (tableX s');
    mkStateX n2';
    mkStateX n7';
    mkStateX n12';
    mkStateX n13';
    mkStateX n27';
    mkStateX n60';
    mkStateX n28';
    mkStateX n55']);
  (x66', fun s' : StateX => [
    mkStateX (tableX s');
    mkStateX n0';
    mkStateX n12';
    mkStateX n13';
    mkStateX n14';
    mkStateX n15';
    mkStateX n16';
    mkStateX n17']);
  (x67', fun s' : StateX => [
    mkStateX (tableX s');
    mkStateX n77';
    mkStateX n7';
    mkStateX n49';
    mkStateX n78';
    mkStateX n52';
    mkStateX n79';
    mkStateX n5';
    mkStateX n6']);
  (x68', fun s' : StateX => [
    mkStateX (tableX s');
    mkStateX n69';
    mkStateX n81';
    mkStateX n48';
    mkStateX n59';
    mkStateX n61';
    mkStateX n11';
    mkStateX n10']);
  (x69', fun s' : StateX => [
    mkStateX n83';
    mkStateX n84';
    mkStateX (tableX s');
    mkStateX n30';
    mkStateX n8';
    mkStateX n18';
    mkStateX n50';
    mkStateX n85']);
  (x70', fun s' : StateX => [
    mkStateX (tableX s');
    mkStateX n17';
    mkStateX n65';
    mkStateX n31';
    mkStateX n35';
    mkStateX n87';
    mkStateX n33';
    mkStateX n56';
    mkStateX n46']);
  (x71', fun s' : StateX => [
    mkStateX n89';
    mkStateX n90';
    mkStateX n91';
    mkStateX (tableX s');
    mkStateX n40';
    mkStateX n92';
    mkStateX n93';
    mkStateX n39';
    mkStateX n68']);
  (x72', fun s' : StateX => [
    mkStateX n95';
    mkStateX n96';
    mkStateX (tableX s');
    mkStateX n22';
    mkStateX n66';
    mkStateX n18';
    mkStateX n9';
    mkStateX n24';
    mkStateX n92']);
  (x73', fun s' : StateX => [
    mkStateX n71';
    mkStateX (tableX s');
    mkStateX n26';
    mkStateX n1';
    mkStateX n18';
    mkStateX n82';
    mkStateX n19';
    mkStateX n72']);
  (x74', fun s' : StateX => [
    mkStateX n98';
    mkStateX n99';
    mkStateX n100';
    mkStateX n29';
    mkStateX n33';
    mkStateX n35';
    mkStateX n87';
    mkStateX n53';
    mkStateX n57';
    mkStateX n54']);
  (x75', fun s' : StateX => [
    mkStateX (tableX s');
    mkStateX n77';
    mkStateX n7';
    mkStateX n22';
    mkStateX n66';
    mkStateX n3';
    mkStateX n4';
    mkStateX n52';
    mkStateX n101']);
  (x76', fun s' : StateX => [
    mkStateX (tableX s');
    mkStateX n0';
    mkStateX n8';
    mkStateX n9';
    mkStateX n3';
    mkStateX n4';
    mkStateX n10';
    mkStateX n11']);
  (x77', fun s' : StateX => [
    mkStateX (tableX s');
    mkStateX n70';
    mkStateX n83';
    mkStateX n31';
    mkStateX n48';
    mkStateX n85';
    mkStateX n61';
    mkStateX n10']);
  (x78', fun s' : StateX => [
    mkStateX (tableX s');
    mkStateX n75';
    mkStateX n26';
    mkStateX n37';
    mkStateX n103';
    mkStateX n46';
    mkStateX n104';
    mkStateX n16';
    mkStateX n17']);
  (x79', fun s' : StateX => [
    mkStateX (tableX s');
    mkStateX n76';
    mkStateX n63';
    mkStateX n106';
    mkStateX n39';
    mkStateX n107';
    mkStateX n52';
    mkStateX n79';
    mkStateX n101']);
  (x80', fun s' : StateX => [
    mkStateX n106';
    mkStateX (tableX s');
    mkStateX n2';
    mkStateX n49';
    mkStateX n24';
    mkStateX n108';
    mkStateX n19';
    mkStateX n20']);
  (x81', fun s' : StateX => [
    mkStateX (tableX s');
    mkStateX n1';
    mkStateX n2';
    mkStateX n3';
    mkStateX n4';
    mkStateX n5';
    mkStateX n6']);
  (x82', fun s' : StateX => [
    mkStateX n65';
    mkStateX n110';
    mkStateX (tableX s');
    mkStateX n14';
    mkStateX n41';
    mkStateX n111';
    mkStateX n112';
    mkStateX n45';
    mkStateX n113']);
  (x83', fun s' : StateX => [
    mkStateX n80';
    mkStateX n90';
    mkStateX n115';
    mkStateX (tableX s');
    mkStateX n48';
    mkStateX n59';
    mkStateX n40';
    mkStateX n93';
    mkStateX n47']);
  (x84', fun s' : StateX => [
    mkStateX (tableX s');
    mkStateX n0';
    mkStateX n22';
    mkStateX n66';
    mkStateX n3';
    mkStateX n4';
    mkStateX n52';
    mkStateX n101']);
  (x85', fun s' : StateX => [
    mkStateX (tableX s');
    mkStateX n1';
    mkStateX n84';
    mkStateX n3';
    mkStateX n83';
    mkStateX n5';
    mkStateX n70']);
  (x86', fun s' : StateX => [
    mkStateX (tableX s');
    mkStateX n102';
    mkStateX n117';
    mkStateX n30';
    mkStateX n16';
    mkStateX n42';
    mkStateX n118';
    mkStateX n46';
    mkStateX n104';
    mkStateX n43';
    mkStateX n56']);
  (x87', fun s' : StateX => [
    mkStateX n120';
    mkStateX n121';
    mkStateX n115';
    mkStateX (tableX s');
    mkStateX n47';
    mkStateX n108';
    mkStateX n39';
    mkStateX n122';
    mkStateX n93']);
  (x88', fun s' : StateX => [
    mkStateX n124';
    mkStateX (tableX s');
    mkStateX n96';
    mkStateX n49';
    mkStateX n78';
    mkStateX n24';
    mkStateX n108';
    mkStateX n19';
    mkStateX n20']);
  (x89', fun s' : StateX => [
    mkStateX n70';
    mkStateX (tableX s');
    mkStateX n84';
    mkStateX n31';
    mkStateX n58';
    mkStateX n25';
    mkStateX n85';
    mkStateX n19']);
  (x90', fun s' : StateX => [
    mkStateX n126';
    mkStateX (tableX s');
    mkStateX n127';
    mkStateX n31';
    mkStateX n32';
    mkStateX n55';
    mkStateX n35';
    mkStateX n128';
    mkStateX n37';
    mkStateX n129']);
  (x91', fun s' : StateX => [
    mkStateX n105';
    mkStateX n131';
    mkStateX n62';
    mkStateX (tableX s');
    mkStateX n132';
    mkStateX n39';
    mkStateX n107';
    mkStateX n122';
    mkStateX n68']);
  (x92', fun s' : StateX => [
    mkStateX n0';
    mkStateX (tableX s');
    mkStateX n1';
    mkStateX n2';
    mkStateX n22';
    mkStateX n67';
    mkStateX n49';
    mkStateX n134']);
  (x93', fun s' : StateX => [
    mkStateX (tableX s');
    mkStateX n71';
    mkStateX n26';
    mkStateX n8';
    mkStateX n82';
    mkStateX n3';
    mkStateX n10';
    mkStateX n73']);
  (x94', fun s' : StateX => [
    mkStateX n104';
    mkStateX n103';
    mkStateX n60';
    mkStateX n23';
    mkStateX n43';
    mkStateX n42';
    mkStateX (tableX s');
    mkStateX n54';
    mkStateX n44';
    mkStateX n57']);
  (x95', fun s' : StateX => [
    mkStateX n120';
    mkStateX n123';
    mkStateX n136';
    mkStateX (tableX s');
    mkStateX n47';
    mkStateX n108';
    mkStateX n24';
    mkStateX n50';
    mkStateX n59']);
  (x96', fun s' : StateX => [
    mkStateX (tableX s');
    mkStateX n69';
    mkStateX n95';
    mkStateX n40';
    mkStateX n92';
    mkStateX n61';
    mkStateX n11';
    mkStateX n52';
    mkStateX n101']);
  (x97', fun s' : StateX => [
    mkStateX n73';
    mkStateX n72';
    mkStateX n82';
    mkStateX (tableX s');
    mkStateX n34';
    mkStateX n48';
    mkStateX n25';
    mkStateX n50']);
  (x98', fun s' : StateX => [
    mkStateX (tableX s');
    mkStateX n126';
    mkStateX n137';
    mkStateX n31';
    mkStateX n35';
    mkStateX n87';
    mkStateX n33';
    mkStateX n56';
    mkStateX n46';
    mkStateX n86']);
  (x99', fun s' : StateX => [
    mkStateX n76';
    mkStateX (tableX s');
    mkStateX n64';
    mkStateX n106';
    mkStateX n49';
    mkStateX n78';
    mkStateX n39';
    mkStateX n122';
    mkStateX n134'])].

(* List 2: the successors of a state under Next *)
Definition next2' : list (StateX * (StateX -> list StateX)) := [
  (x100', fun s' : StateX => [
    mkStateX (tableX s');
    mkStateX n124';
    mkStateX n95';
    mkStateX n39';
    mkStateX n107';
    mkStateX n52';
    mkStateX n79';
    mkStateX n101']);
  (x101', fun s' : StateX => [
    mkStateX (tableX s');
    mkStateX n106';
    mkStateX n15';
    mkStateX n30';
    mkStateX n16';
    mkStateX n42';
    mkStateX n118';
    mkStateX n46';
    mkStateX n43';
    mkStateX n56']);
  (x102', fun s' : StateX => [
    mkStateX n89';
    mkStateX n140';
    mkStateX n94';
    mkStateX (tableX s');
    mkStateX n40';
    mkStateX n92';
    mkStateX n25';
    mkStateX n59';
    mkStateX n24']);
  (x103', fun s' : StateX => [
    mkStateX n86';
    mkStateX n20';
    mkStateX n111';
    mkStateX (tableX s');
    mkStateX n40';
    mkStateX n25';
    mkStateX n59';
    mkStateX n24']);
  (x104', fun s' : StateX => [
    mkStateX n142';
    mkStateX n143';
    mkStateX n144';
    mkStateX n46';
    mkStateX n45';
    mkStateX n145';
    mkStateX n146';
    mkStateX n113']);
  (x105', fun s' : StateX => [
    mkStateX n138';
    mkStateX n121';
    mkStateX n91';
    mkStateX (tableX s');
    mkStateX n39';
    mkStateX n107';
    mkStateX n122';
    mkStateX n68']);
  (x106', fun s' : StateX => [
    mkStateX (tableX s');
    mkStateX n124';
    mkStateX n81';
    mkStateX n47';
    mkStateX n108';
    mkStateX n52';
    mkStateX n79';
    mkStateX n10';
    mkStateX n11']);
  (x107', fun s' : StateX => [
    mkStateX n142';
    mkStateX n149';
    mkStateX n100';
    mkStateX n28';
    mkStateX n46';
    mkStateX n45';
    mkStateX n145';
    mkStateX n54';
    mkStateX n118';
    mkStateX n87']);
  (x108', fun s' : StateX => [
    mkStateX n77';
    mkStateX (tableX s');
    mkStateX n7';
    mkStateX n1';
    mkStateX n2';
    mkStateX n22';
    mkStateX n67';
    mkStateX n49';
    mkStateX n134']);
  (x109', fun s' : StateX => [
    mkStateX n101';
    mkStateX n134';
    mkStateX n109';
    mkStateX (tableX s');
    mkStateX n86';
    mkStateX n40';
    mkStateX n92';
    mkStateX n93';
    mkStateX n39']);
  (x110', fun s' : StateX => [
    mkStateX n7';
    mkStateX (tableX s');
    mkStateX n26';
    mkStateX n12';
    mkStateX n13';
    mkStateX n41';
    mkStateX n112';
    mkStateX n37';
    mkStateX n129']);
  (x111', fun s' : StateX => [
    mkStateX n80';
    mkStateX n140';
    mkStateX n136';
    mkStateX (tableX s');
    mkStateX n48';
    mkStateX n59';
    mkStateX n25';
    mkStateX n50']);
  (x112', fun s' : StateX => [
    mkStateX (tableX s');
    mkStateX n106';
    mkStateX n4';
    mkStateX n47';
    mkStateX n108';
    mkStateX n52';
    mkStateX n10';
    mkStateX n11']);
  (x113', fun s' : StateX => [
    mkStateX (tableX s');
    mkStateX n7';
    mkStateX n26';
    mkStateX n37';
    mkStateX n103';
    mkStateX n46';
    mkStateX n104';
    mkStateX n16';
    mkStateX n17']);
  (x114', fun s' : StateX => [
    mkStateX n138';
    mkStateX n123';
    mkStateX n94';
    mkStateX (tableX s');
    mkStateX n39';
    mkStateX n107';
    mkStateX n24';
    mkStateX n108';
    mkStateX n92']);
  (x115', fun s' : StateX => [
    mkStateX n104';
    mkStateX n103';
    mkStateX n9';
    mkStateX (tableX s');
    mkStateX n47';
    mkStateX n24';
    mkStateX n50';
    mkStateX n59']);
  (x116', fun s' : StateX => [
    mkStateX (tableX s');
    mkStateX n126';
    mkStateX n117';
    mkStateX n11';
    mkStateX n17';
    mkStateX n36';
    mkStateX n57';
    mkStateX n33';
    mkStateX n56';
    mkStateX n43']);
  (x117', fun s' : StateX => [
    mkStateX n4';
    mkStateX n110';
    mkStateX (tableX s');
    mkStateX n15';
    mkStateX n8';
    mkStateX n9';
    mkStateX n22';
    mkStateX n47';
    mkStateX n93']);
  (x118', fun s' : StateX => [
    mkStateX n132';
    mkStateX n103';
    mkStateX n111';
    mkStateX n28';
    mkStateX n46';
    mkStateX n45';
    mkStateX (tableX s');
    mkStateX n54';
    mkStateX n118';
    mkStateX n87']);
  (x119', fun s' : StateX => [
    mkStateX n0';
    mkStateX (tableX s');
    mkStateX n1';
    mkStateX n2';
    mkStateX n18';
    mkStateX n9';
    mkStateX n19';
    mkStateX n20']);
  (x120', fun s' : StateX => [
    mkStateX (tableX s');
    mkStateX n7';
    mkStateX n26';
    mkStateX n41';
    mkStateX n111';
    mkStateX n14';
    mkStateX n15';
    mkStateX n46';
    mkStateX n86']);
  (x121', fun s' : StateX => [
    mkStateX n69';
    mkStateX (tableX s');
    mkStateX n96';
    mkStateX n58';
    mkStateX n20';
    mkStateX n25';
    mkStateX n59';
    mkStateX n19']);
  (x122', fun s' : StateX => [
    mkStateX n86';
    mkStateX n129';
    mkStateX n109';
    mkStateX n33';
    mkStateX n35';
    mkStateX n87';
    mkStateX n128';
    mkStateX n45';
    mkStateX (tableX s')]);
  (x123', fun s' : StateX => [
    mkStateX (tableX s');
    mkStateX n6';
    mkStateX n65';
    mkStateX n17';
    mkStateX n40';
    mkStateX n92';
    mkStateX n61';
    mkStateX n11';
    mkStateX n52']);
  (x124', fun s' : StateX => [
    mkStateX (tableX s');
    mkStateX n106';
    mkStateX n65';
    mkStateX n16';
    mkStateX n45';
    mkStateX n145';
    mkStateX n46';
    mkStateX n104';
    mkStateX n86']);
  (x125', fun s' : StateX => [
    mkStateX n81';
    mkStateX n133';
    mkStateX (tableX s');
    mkStateX n8';
    mkStateX n9';
    mkStateX n22';
    mkStateX n67';
    mkStateX n47';
    mkStateX n93']);
  (x126', fun s' : StateX => [
    mkStateX n116';
    mkStateX n149';
    mkStateX n154';
    mkStateX n23';
    mkStateX n43';
    mkStateX n42';
    mkStateX n118';
    mkStateX n54';
    mkStateX n44';
    mkStateX n57']);
  (x127', fun s' : StateX => [
    mkStateX n69';
    mkStateX (tableX s');
    mkStateX n133';
    mkStateX n58';
    mkStateX n20';
    mkStateX n40';
    mkStateX n93';
    mkStateX n49';
    mkStateX n134']);
  (x128', fun s' : StateX => [
    mkStateX n152';
    mkStateX n125';
    mkStateX n156';
    mkStateX n34';
    mkStateX n36';
    mkStateX n57';
    mkStateX n35';
    mkStateX n128';
    mkStateX n42']);
  (x129', fun s' : StateX => [
    mkStateX n124';
    mkStateX (tableX s');
    mkStateX n133';
    mkStateX n49';
    mkStateX n78';
    mkStateX n39';
    mkStateX n122';
    mkStateX n134']);
  (x130', fun s' : StateX => [
    mkStateX n65';
    mkStateX n13';
    mkStateX (tableX s');
    mkStateX n21';
    mkStateX n14';
    mkStateX n41';
    mkStateX n27';
    mkStateX n60';
    mkStateX n54';
    mkStateX n87']);
  (x131', fun s' : StateX => [
    mkStateX (tableX s');
    mkStateX n0';
    mkStateX n49';
    mkStateX n78';
    mkStateX n52';
    mkStateX n79';
    mkStateX n5';
    mkStateX n6']);
  (x132', fun s' : StateX => [
    mkStateX n117';
    mkStateX n74';
    mkStateX (tableX s');
    mkStateX n9';
    mkStateX n15';
    mkStateX n38';
    mkStateX n60';
    mkStateX n27';
    mkStateX n44';
    mkStateX n57']);
  (x133', fun s' : StateX => [
    mkStateX n65';
    mkStateX n2';
    mkStateX (tableX s');
    mkStateX n22';
    mkStateX n18';
    mkStateX n9';
    mkStateX n24';
    mkStateX n92']);
  (x134', fun s' : StateX => [
    mkStateX n98';
    mkStateX n125';
    mkStateX n144';
    mkStateX n33';
    mkStateX n35';
    mkStateX n87';
    mkStateX n128';
    mkStateX n45';
    mkStateX n113']);
  (x135', fun s' : StateX => [
    mkStateX n81';
    mkStateX n96';
    mkStateX (tableX s');
    mkStateX n8';
    mkStateX n9';
    mkStateX n18';
    mkStateX n50';
    mkStateX n59']);
  (x136', fun s' : StateX => [
    mkStateX (tableX s');
    mkStateX n75';
    mkStateX n26';
    mkStateX n41';
    mkStateX n111';
    mkStateX n14';
    mkStateX n15';
    mkStateX n46';
    mkStateX n86']);
  (x137', fun s' : StateX => [
    mkStateX n11';
    mkStateX n129';
    mkStateX n112';
    mkStateX (tableX s');
    mkStateX n56';
    mkStateX n48';
    mkStateX n59';
    mkStateX n40';
    mkStateX n47']);
  (x138', fun s' : StateX => [
    mkStateX n116';
    mkStateX n143';
    mkStateX n156';
    mkStateX n43';
    mkStateX n42';
    mkStateX n118';
    mkStateX n45';
    mkStateX n146';
    mkStateX n128']);
  (x139', fun s' : StateX => [
    mkStateX n79';
    mkStateX n159';
    mkStateX n67';
    mkStateX (tableX s');
    mkStateX n104';
    mkStateX n47';
    mkStateX n108';
    mkStateX n39';
    mkStateX n93']);
  (x140', fun s' : StateX => [
    mkStateX n56';
    mkStateX n129';
    mkStateX n112';
    mkStateX n34';
    mkStateX n36';
    mkStateX n57';
    mkStateX n35';
    mkStateX (tableX s');
    mkStateX n42']);
  (x141', fun s' : StateX => [
    mkStateX n132';
    mkStateX n78';
    mkStateX n66';
    mkStateX (tableX s');
    mkStateX n39';
    mkStateX n24';
    mkStateX n108';
    mkStateX n92']);
  (x142', fun s' : StateX => [
    mkStateX n137';
    mkStateX n74';
    mkStateX (tableX s');
    mkStateX n21';
    mkStateX n14';
    mkStateX n41';
    mkStateX n111';
    mkStateX n27';
    mkStateX n60';
    mkStateX n54';
    mkStateX n87']);
  (x143', fun s' : StateX => [
    mkStateX n95';
    mkStateX n133';
    mkStateX (tableX s');
    mkStateX n22';
    mkStateX n66';
    mkStateX n67';
    mkStateX n39';
    mkStateX n68']);
  (x144', fun s' : StateX => [
    mkStateX (tableX s');
    mkStateX n75';
    mkStateX n6';
    mkStateX n7';
    mkStateX n32';
    mkStateX n55';
    mkStateX n33';
    mkStateX n56';
    mkStateX n16';
    mkStateX n17']);
  (x145', fun s' : StateX => [
    mkStateX n6';
    mkStateX (tableX s');
    mkStateX n110';
    mkStateX n17';
    mkStateX n58';
    mkStateX n20';
    mkStateX n40';
    mkStateX n93';
    mkStateX n49']);
  (x146', fun s' : StateX => [
    mkStateX n86';
    mkStateX n55';
    mkStateX n111';
    mkStateX n29';
    mkStateX n33';
    mkStateX n35';
    mkStateX (tableX s');
    mkStateX n53';
    mkStateX n57';
    mkStateX n54']);
  (x147', fun s' : StateX => [
    mkStateX n152';
    mkStateX n99';
    mkStateX n154';
    mkStateX n59';
    mkStateX n56';
    mkStateX n36';
    mkStateX n57';
    mkStateX n53';
    mkStateX n44']);
  (x148', fun s' : StateX => [
    mkStateX n106';
    mkStateX (tableX s');
    mkStateX n13';
    mkStateX n21';
    mkStateX n16';
    mkStateX n37';
    mkStateX n54';
    mkStateX n118';
    mkStateX n28';
    mkStateX n55']);
  (x149', fun s' : StateX => [
    mkStateX n106';
    mkStateX (tableX s');
    mkStateX n110';
    mkStateX n16';
    mkStateX n37';
    mkStateX n103';
    mkStateX n45';
    mkStateX n146';
    mkStateX n129']);
  (x150', fun s' : StateX => [
    mkStateX n104';
    mkStateX n159';
    mkStateX n112';
    mkStateX n43';
    mkStateX n42';
    mkStateX n118';
    mkStateX n45';
    mkStateX (tableX s');
    mkStateX n128']);
  (x151', fun s' : StateX => [
    mkStateX n17';
    mkStateX (tableX s');
    mkStateX n110';
    mkStateX n31';
    mkStateX n32';
    mkStateX n55';
    mkStateX n35';
    mkStateX n128';
    mkStateX n37']);
  (x152', fun s' : StateX => [
    mkStateX n102';
    mkStateX (tableX s');
    mkStateX n127';
    mkStateX n16';
    mkStateX n37';
    mkStateX n103';
    mkStateX n45';
    mkStateX n146';
    mkStateX n129']);
  (x153', fun s' : StateX => [
    mkStateX (tableX s');
    mkStateX n102';
    mkStateX n137';
    mkStateX n16';
    mkStateX n45';
    mkStateX n145';
    mkStateX n46';
    mkStateX n104';
    mkStateX n86']);
  (x154', fun s' : StateX => [
    mkStateX n117';
    mkStateX n127';
    mkStateX (tableX s');
    mkStateX n30';
    mkStateX n38';
    mkStateX n60';
    mkStateX n41';
    mkStateX n112';
    mkStateX n42';
    mkStateX n128']);
  (x155', fun s' : StateX => [
    mkStateX n137';
    mkStateX n127';
    mkStateX (tableX s');
    mkStateX n14';
    mkStateX n41';
    mkStateX n111';
    mkStateX n112';
    mkStateX n45';
    mkStateX n113']);
  (x156', fun s' : StateX => [
    mkStateX n15';
    mkStateX n110';
    mkStateX (tableX s');
    mkStateX n30';
    mkStateX n38';
    mkStateX n60';
    mkStateX n41';
    mkStateX n42';
    mkStateX n128']);
  (x157', fun s' : StateX => [
    mkStateX n132';
    mkStateX n159';
    mkStateX n109';
    mkStateX n46';
    mkStateX n45';
    mkStateX n145';
    mkStateX n146';
    mkStateX n113']);
  (x158', fun s' : StateX => [
    mkStateX (tableX s');
    mkStateX n75';
    mkStateX n4';
    mkStateX n7';
    mkStateX n38';
    mkStateX n60';
    mkStateX n14';
    mkStateX n15';
    mkStateX n43';
    mkStateX n56']);
  (x159', fun s' : StateX => [
    mkStateX n102';
    mkStateX (tableX s');
    mkStateX n74';
    mkStateX n21';
    mkStateX n16';
    mkStateX n37';
    mkStateX n103';
    mkStateX n54';
    mkStateX n118';
    mkStateX n28';
    mkStateX n55']);
  (x160', fun s' : StateX => [
    mkStateX n75';
    mkStateX (tableX s');
    mkStateX n26';
    mkStateX n12';
    mkStateX n13';
    mkStateX n41';
    mkStateX n112';
    mkStateX n37';
    mkStateX n129']);
  (x161', fun s' : StateX => [
    mkStateX n126';
    mkStateX (tableX s');
    mkStateX n74';
    mkStateX n20';
    mkStateX n17';
    mkStateX n32';
    mkStateX n55';
    mkStateX n53';
    mkStateX n57';
    mkStateX n28'])].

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
  (x45', [true; true]);
  (x46', [true; true]);
  (x47', [true; true]);
  (x48', [true; true]);
  (x49', [true; true]);
  (x50', [true; true]);
  (x51', [true; true]);
  (x52', [true; true]);
  (x53', [true; true]);
  (x54', [true; true]);
  (x55', [true; true]);
  (x56', [true; true]);
  (x57', [true; true]);
  (x58', [true; true]);
  (x59', [true; true]);
  (x60', [true; true]);
  (x61', [true; true]);
  (x62', [false; false]);
  (x63', [false; false]);
  (x64', [false; true]);
  (x65', [true; false]);
  (x66', [true; true]);
  (x67', [false; false]);
  (x68', [false; false]);
  (x69', [false; true]);
  (x70', [true; false]);
  (x71', [false; false]);
  (x72', [false; false]);
  (x73', [false; true]);
  (x74', [true; false]);
  (x75', [false; false]);
  (x76', [false; false]);
  (x77', [false; true]);
  (x78', [true; false]);
  (x79', [false; false]);
  (x80', [false; false]);
  (x81', [false; true]);
  (x82', [true; false]);
  (x83', [false; false]);
  (x84', [false; false]);
  (x85', [false; true]);
  (x86', [true; false]);
  (x87', [false; false]);
  (x88', [false; false]);
  (x89', [false; true]);
  (x90', [true; false]);
  (x91', [false; false]);
  (x92', [false; false]);
  (x93', [false; true]);
  (x94', [true; false]);
  (x95', [false; false]);
  (x96', [false; false]);
  (x97', [false; true]);
  (x98', [true; false]);
  (x99', [false; false])].

(* List 4: the truth of the properties in a state *)
Definition truths2' : list (StateX * list bool) := [
  (x100', [false; false]);
  (x101', [true; false]);
  (x102', [false; false]);
  (x103', [false; false]);
  (x104', [true; false]);
  (x105', [false; false]);
  (x106', [false; false]);
  (x107', [true; false]);
  (x108', [false; false]);
  (x109', [false; false]);
  (x110', [true; false]);
  (x111', [false; false]);
  (x112', [false; false]);
  (x113', [true; false]);
  (x114', [false; false]);
  (x115', [false; false]);
  (x116', [true; false]);
  (x117', [false; false]);
  (x118', [true; false]);
  (x119', [false; false]);
  (x120', [true; false]);
  (x121', [false; false]);
  (x122', [true; false]);
  (x123', [false; false]);
  (x124', [true; false]);
  (x125', [false; false]);
  (x126', [true; false]);
  (x127', [false; false]);
  (x128', [true; false]);
  (x129', [false; false]);
  (x130', [true; false]);
  (x131', [false; false]);
  (x132', [true; false]);
  (x133', [false; false]);
  (x134', [true; false]);
  (x135', [false; false]);
  (x136', [true; false]);
  (x137', [false; false]);
  (x138', [true; false]);
  (x139', [false; false]);
  (x140', [true; false]);
  (x141', [false; false]);
  (x142', [true; false]);
  (x143', [false; false]);
  (x144', [true; false]);
  (x145', [false; false]);
  (x146', [true; false]);
  (x147', [true; false]);
  (x148', [true; false]);
  (x149', [true; false]);
  (x150', [true; false]);
  (x151', [true; false]);
  (x152', [true; false]);
  (x153', [true; false]);
  (x154', [true; false]);
  (x155', [true; false]);
  (x156', [true; false]);
  (x157', [true; false]);
  (x158', [true; false]);
  (x159', [true; false]);
  (x160', [true; false]);
  (x161', [true; false])].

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
