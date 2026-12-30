(* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
 *
 * Licensed under the Apache License, Version 2.0 (the "License").
 * SPDX-License-Identifier: Apache-2.0
 *)
From Stdlib Require Import ZArith List Bool.
From UltraState Require Import Ranges Majority Update Finite Cluster.
Import ListNotations.
Open Scope Z_scope.
From UltraState Require Export Tables.

Class Constants := mkConstants { N : Z; MaxBallot : Z; MaxDecree : Z; MaxNumber : Z; Buggy : bool }.
Abbreviation Legislator := (Member N).

Inductive Status := Idle | Trying | Polling.
Definition Status_eqb (a b : Status) : bool :=
  match a, b with Idle, Idle | Trying, Trying | Polling, Polling => true | _, _ => false end.

Record Vote := mkVote { bal : Z; dec : Z }.
Definition Vote_eqb (a b : Vote) : bool := (bal a =? bal b) && (dec a =? dec b).

Record Node := mkNode {
  me : Z; outcome : Z -> Z; lastTried : Z; nextBal : Z; prevBal : Z -> Z; prevDec : Z -> Z; status : Status;
  senders : Z -> bool; maxVote : Z -> Vote; quorum : Z -> bool; decree : Z -> Z; voters : Z -> Z -> bool }.

Inductive Message :=
| NextBallot (to : Z) (b : Z) (n : Z)
| LastVote (to : Z) (b : Z) (pst : Z) (vote : list Vote) (known : list Z)
| BeginBallot (to : Z) (b : Z) (q : list bool) (num : Z) (d : Z)
| Voted (to : Z) (b : Z) (num : Z) (pst : Z)
| Success (to : Z) (num : Z) (d : Z).

Inductive Event :=
| TryNewBallot (b : Z)
| Propose (num : Z) (d : Z)
| Forget
| EvNextBallot (to : Z) (b : Z) (n : Z)
| EvLastVote (to : Z) (b : Z) (pst : Z) (vote : list Vote) (known : list Z)
| EvBeginBallot (to : Z) (b : Z) (q : list bool) (num : Z) (d : Z)
| EvVoted (to : Z) (b : Z) (num : Z) (pst : Z)
| EvSuccess (to : Z) (num : Z) (d : Z).

(* The event that a message arrives as, and the node it is addressed to. *)
Definition of_message (m : Message) : Event :=
  match m with
  | NextBallot a1 a2 a3 => EvNextBallot a1 a2 a3
  | LastVote a1 a2 a3 a4 a5 => EvLastVote a1 a2 a3 a4 a5
  | BeginBallot a1 a2 a3 a4 a5 => EvBeginBallot a1 a2 a3 a4 a5
  | Voted a1 a2 a3 a4 => EvVoted a1 a2 a3 a4
  | Success a1 a2 a3 => EvSuccess a1 a2 a3
  end.
Definition to_of (m : Message) : Z :=
  match m with
  | NextBallot a _ _ => a
  | LastVote a _ _ _ _ => a
  | BeginBallot a _ _ _ _ => a
  | Voted a _ _ _ => a
  | Success a _ _ => a
  end.

Record NodeOut := mkOut { node : Node; out : list Message }.

Section Machine.
Context {C : Constants}.

(* ParliamentLegislator *)
Definition NoDecree : Z := -1.
Definition NoBallot : Z := -1.
Definition NoNumber : Z := -1.
Definition Owner (b : Z) : Z := b mod N.
Definition NoVote : Vote := mkVote NoBallot NoDecree.
Definition Blank (s : Node) : Node :=
  mkNode (me s) (outcome s) (lastTried s) (nextBal s) (prevBal s) (prevDec s) Idle (fun _ => false)
    (fun _ => NoVote) (fun _ => false) (fun _ => NoDecree) (fun _ => fun _ => false).
Definition Prefix (s : Node) : Z :=
  if forallb (fun k => negb (outcome s k =? NoDecree)) (zr 0 MaxNumber)
  then MaxNumber
  else choose (zr 0 MaxNumber)
    (fun k0 => (outcome s k0 =? NoDecree) && forallb (fun j => negb (outcome s j =? NoDecree)) (members k0)) -
  1.
Definition Quiet (s : Node) : NodeOut := mkOut s [].
Definition Reported (s : Node) (n : Z) (k : Z) : Vote :=
  if (k <=? n) || negb (outcome s k =? NoDecree) then NoVote else mkVote (prevBal s k) (prevDec s k).
Definition Known (s : Node) (n : Z) (k : Z) : Z := if Buggy || (k <=? n) then NoDecree else outcome s k.
Definition Send (s : Node) (m : Message) : NodeOut := mkOut s [m].
Definition Taken (s : Node) (k : Z) : bool :=
  negb (dec (maxVote s k) =? NoDecree) || negb (outcome s k =? NoDecree) || negb (decree s k =? NoDecree).
Definition OliveDay : Z := 0.
Definition Step (s : Node) (e : Event) : NodeOut :=
  match e with
  | TryNewBallot e_b =>
    if (lastTried s <? e_b) && (Owner e_b =? me s)
    then mkOut
        (let t := Blank s in
          mkNode (me t) (outcome t) e_b (nextBal t) (prevBal t) (prevDec t) Trying (senders t) (maxVote t)
            (quorum t) (decree t) (voters t)) (map (fun k => NextBallot (k - 1) e_b (Prefix s)) (zr 1 N))
    else Quiet s
  | EvNextBallot _ e_b e_n =>
    if nextBal s <? e_b
    then Send
        (mkNode (me s) (outcome s) (lastTried s) e_b (prevBal s) (prevDec s) (status s) (senders s) (maxVote s)
            (quorum s) (decree s) (voters s))
        (LastVote (Owner e_b) e_b (me s) (tabulate 0 MaxNumber (fun k => Reported s e_n k))
            (tabulate 0 MaxNumber (fun k0 => Known s e_n k0)))
    else Quiet s
  | EvLastVote _ e_b e_pst e_vote e_known =>
    if Status_eqb (status s) Trying && (e_b =? lastTried s)
    then if majb N
          (senders
              (mkNode (me s) (fun k0 => if outcome s k0 =? NoDecree then look 0 0 e_known k0 else outcome s k0)
                  (lastTried s) (nextBal s) (prevBal s) (prevDec s) (status s)
                  (fun x => senders s x || (x =? e_pst))
                  (fun k =>
                      if bal (maxVote s k) <? bal (look (mkVote 0 0) 0 e_vote k)
                      then look (mkVote 0 0) 0 e_vote k
                      else maxVote s k) (quorum s) (decree s) (voters s)))
      then Quiet
          (let t0 :=
              mkNode (me s) (fun k2 => if outcome s k2 =? NoDecree then look 0 0 e_known k2 else outcome s k2)
                (lastTried s) (nextBal s) (prevBal s) (prevDec s) (status s) (fun x => senders s x || (x =? e_pst))
                (fun k1 =>
                    if bal (maxVote s k1) <? bal (look (mkVote 0 0) 0 e_vote k1)
                    then look (mkVote 0 0) 0 e_vote k1
                    else maxVote s k1) (quorum s) (decree s) (voters s)
            in
            mkNode (me t0) (outcome t0) (lastTried t0) (nextBal t0) (prevBal t0) (prevDec t0) Polling (senders t0)
              (maxVote t0)
              (senders
                  (mkNode (me s) (fun k4 => if outcome s k4 =? NoDecree then look 0 0 e_known k4 else outcome s k4)
                      (lastTried s) (nextBal s) (prevBal s) (prevDec s) (status s)
                      (fun x => senders s x || (x =? e_pst))
                      (fun k3 =>
                          if bal (maxVote s k3) <? bal (look (mkVote 0 0) 0 e_vote k3)
                          then look (mkVote 0 0) 0 e_vote k3
                          else maxVote s k3) (quorum s) (decree s) (voters s))) (decree t0) (voters t0))
      else Quiet
        (mkNode (me s) (fun k6 => if outcome s k6 =? NoDecree then look 0 0 e_known k6 else outcome s k6)
            (lastTried s) (nextBal s) (prevBal s) (prevDec s) (status s) (fun x => senders s x || (x =? e_pst))
            (fun k5 =>
                if bal (maxVote s k5) <? bal (look (mkVote 0 0) 0 e_vote k5)
                then look (mkVote 0 0) 0 e_vote k5
                else maxVote s k5) (quorum s) (decree s) (voters s))
    else Quiet s
  | Propose e_num e_d =>
    if Status_eqb (status s) Polling &&
      negb (lastTried s =? NoBallot) &&
      (decree s e_num =? NoDecree) &&
      (outcome s e_num =? NoDecree) &&
      negb
        ((if negb (dec (maxVote s e_num) =? NoDecree)
            then dec (maxVote s e_num)
            else if existsb (fun k => (e_num <? k) && Taken s k) (zr 0 MaxNumber)
            then OliveDay
            else if negb (e_d =? OliveDay) && forallb (fun k0 => negb (k0 <? e_num) || Taken s k0) (zr 0 MaxNumber)
            then e_d
            else NoDecree) =?
          NoDecree)
    then mkOut
        (mkNode (me s) (outcome s) (lastTried s) (nextBal s) (prevBal s) (prevDec s) (status s) (senders s)
            (maxVote s) (quorum s)
            (upd (decree s) e_num
                (if negb (dec (maxVote s e_num) =? NoDecree)
                  then dec (maxVote s e_num)
                  else if existsb (fun k1 => (e_num <? k1) && Taken s k1) (zr 0 MaxNumber)
                  then OliveDay
                  else if negb (e_d =? OliveDay) &&
                    forallb (fun k2 => negb (k2 <? e_num) || Taken s k2) (zr 0 MaxNumber)
                  then e_d
                  else NoDecree)) (voters s))
        (map
            (fun k3 =>
                BeginBallot (k3 - 1) (lastTried s) (tabulate 0 (N - 1) (quorum s)) e_num
                  (if negb (dec (maxVote s e_num) =? NoDecree)
                    then dec (maxVote s e_num)
                    else if existsb (fun k4 => (e_num <? k4) && Taken s k4) (zr 0 MaxNumber)
                    then OliveDay
                    else if negb (e_d =? OliveDay) &&
                      forallb (fun k5 => negb (k5 <? e_num) || Taken s k5) (zr 0 MaxNumber)
                    then e_d
                    else NoDecree)) (zr 1 N))
    else Quiet s
  | EvBeginBallot _ e_b e_q e_num e_d =>
    if look false 0 e_q (me s) && (e_b =? nextBal s) && (prevBal s e_num <? e_b)
    then Send
        (mkNode (me s) (outcome s) (lastTried s) (nextBal s) (upd (prevBal s) e_num e_b) (upd (prevDec s) e_num e_d)
            (status s) (senders s) (maxVote s) (quorum s) (decree s) (voters s))
        (Voted (Owner e_b) e_b e_num (me s))
    else Quiet s
  | EvVoted _ e_b e_num e_pst =>
    if Status_eqb (status s) Polling && (e_b =? lastTried s)
    then let t :=
        mkNode (me s) (outcome s) (lastTried s) (nextBal s) (prevBal s) (prevDec s) (status s) (senders s)
          (maxVote s) (quorum s) (decree s) (upd (voters s) e_num (fun x => voters s e_num x || (x =? e_pst)))
      in
      if (outcome t e_num =? NoDecree) && negb (decree t e_num =? NoDecree) && subsetb N (quorum t) (voters t e_num)
      then mkOut
          (mkNode (me t) (upd (outcome t) e_num (decree t e_num)) (lastTried t) (nextBal t) (prevBal t) (prevDec t)
              (status t) (senders t) (maxVote t) (quorum t) (decree t) (voters t))
          (map (fun k => Success (k - 1) e_num (decree t e_num)) (zr 1 N))
      else Quiet t
    else Quiet s
  | EvSuccess _ e_num e_d =>
    if outcome s e_num =? NoDecree
    then Quiet
        (mkNode (me s) (upd (outcome s) e_num e_d) (lastTried s) (nextBal s) (prevBal s) (prevDec s) (status s)
            (senders s) (maxVote s) (quorum s) (decree s) (voters s))
    else Quiet s
  | Forget => Quiet (Blank s)
  end.
Definition InitNode (p : Z) : Node :=
  mkNode p (fun _ => NoDecree) NoBallot NoBallot (fun _ => NoBallot) (fun _ => NoDecree) Idle (fun _ => false)
    (fun _ => NoVote) (fun _ => false) (fun _ => NoDecree) (fun _ => fun _ => false).
(* ParliamentCluster *)
Definition IsImportant (d : Z) : bool := negb (d =? NoDecree) && negb (d =? OliveDay).

(* The domains of the fields. *)
Definition VoteOK (a : Vote) : Prop :=
  (0 <= bal a <= MaxBallot \/ bal a = NoBallot) /\ (0 <= dec a <= MaxDecree \/ dec a = NoDecree).
Definition NodeOK (a : Node) : Prop :=
  Legislator (me a) /\
  (forall x, 0 <= x <= MaxNumber -> 0 <= outcome a x <= MaxDecree \/ outcome a x = NoDecree) /\
  (0 <= lastTried a <= MaxBallot \/ lastTried a = NoBallot) /\
  (0 <= nextBal a <= MaxBallot \/ nextBal a = NoBallot) /\
  (forall x, 0 <= x <= MaxNumber -> 0 <= prevBal a x <= MaxBallot \/ prevBal a x = NoBallot) /\
  (forall x, 0 <= x <= MaxNumber -> 0 <= prevDec a x <= MaxDecree \/ prevDec a x = NoDecree) /\
  (forall x, senders a x = true -> Legislator x) /\
  (forall x, 0 <= x <= MaxNumber -> VoteOK (maxVote a x)) /\
  (forall x, quorum a x = true -> Legislator x) /\
  (forall x, 0 <= x <= MaxNumber -> 0 <= decree a x <= MaxDecree \/ decree a x = NoDecree) /\
  (forall x, 0 <= x <= MaxNumber -> forall x0, voters a x x0 = true -> Legislator x0).
Definition MessageOK (m : Message) : Prop :=
  match m with
  | NextBallot a1 a2 a3 => Legislator a1 /\ 0 <= a2 <= MaxBallot /\ (0 <= a3 <= MaxNumber \/ a3 = NoNumber)
  | LastVote a1 a2 a3 a4 a5 =>
    Legislator a1 /\
    0 <= a2 <= MaxBallot /\
    Legislator a3 /\
    is_table 0 MaxNumber a4 /\
    (forall x, In x a4 -> VoteOK x) /\
    is_table 0 MaxNumber a5 /\
    (forall x, In x a5 -> 0 <= x <= MaxDecree \/ x = NoDecree)
  | BeginBallot a1 a2 a3 a4 a5 =>
    Legislator a1 /\ 0 <= a2 <= MaxBallot /\ is_table 0 (N - 1) a3 /\ 0 <= a4 <= MaxNumber /\ 0 <= a5 <= MaxDecree
  | Voted a1 a2 a3 a4 => Legislator a1 /\ 0 <= a2 <= MaxBallot /\ 0 <= a3 <= MaxNumber /\ Legislator a4
  | Success a1 a2 a3 => Legislator a1 /\ 0 <= a2 <= MaxNumber /\ 0 <= a3 <= MaxDecree
  end.
Definition LocalEventOK (e : Event) : Prop :=
  match e with
  | TryNewBallot a1 => 0 <= a1 <= MaxBallot
  | Propose a1 a2 => 0 <= a1 <= MaxNumber /\ 0 <= a2 <= MaxDecree
  | Forget => True
  | _ => False
  end.
(* Equality of nodes: field by field, a function's values on its domain. *)
Definition NodeEq (a b : Node) : Prop :=
  me a = me b /\
  (forall x, 0 <= x <= MaxNumber -> outcome a x = outcome b x) /\
  lastTried a = lastTried b /\
  nextBal a = nextBal b /\
  (forall x, 0 <= x <= MaxNumber -> prevBal a x = prevBal b x) /\
  (forall x, 0 <= x <= MaxNumber -> prevDec a x = prevDec b x) /\
  status a = status b /\
  (forall x, Legislator x -> senders a x = senders b x) /\
  (forall x, 0 <= x <= MaxNumber -> maxVote a x = maxVote b x) /\
  (forall x, Legislator x -> quorum a x = quorum b x) /\
  (forall x, 0 <= x <= MaxNumber -> decree a x = decree b x) /\
  (forall x, 0 <= x <= MaxNumber -> forall x0, Legislator x0 -> voters a x x0 = voters b x x0).

(* The cluster *)
Record State := mkState { nodes : Z -> Node; net : Message -> Prop; votes : Z -> Z -> Z * Z -> Prop }.

Definition Init (st : State) : Prop :=
  (forall q, Legislator q -> nodes st q = InitNode q) /\
  (forall m, ~ net st m) /\
  (forall q q0 x, Legislator q -> 0 <= q0 <= MaxNumber -> ~ votes st q q0 x).

Definition Take (p : Z) (e : Event) (st st' : State) : Prop :=
  let r := Step (nodes st p) e in
  (~ NodeEq (node r) (nodes st p) \/ ~ (forall m, In m (out r) -> net st m)) /\
  (forall q, nodes st' q = upd (nodes st) p (node r) q) /\
  (forall m, net st' m <-> net st m \/ In m (out r)) /\
  (forall q q0 x,
      votes st' q q0 x <->
        (if forallb (fun x => prevBal (node r) x =? prevBal (nodes st p) x) (zr 0 MaxNumber) &&
            forallb (fun x => prevDec (node r) x =? prevDec (nodes st p) x) (zr 0 MaxNumber)
          then votes st q q0 x
          else if q =? p
          then if negb (prevBal (node r) q0 =? prevBal (nodes st p) q0) ||
              negb (prevDec (node r) q0 =? prevDec (nodes st p) q0)
            then votes st p q0 x \/ x = (prevBal (node r) q0, prevDec (node r) q0)
            else votes st p q0 x
          else votes st q q0 x)).

Definition Next (st st' : State) : Prop :=
  exists p, Legislator p /\
    ((exists e, LocalEventOK e /\ Take p e st st') \/
     (exists m, net st m /\ to_of m = p /\ Take p (of_message m) st st')).

(* ParliamentCluster *)
Definition Consistent (st : State) : Prop :=
  forall p,
    Legislator p ->
    forall q,
      Legislator q ->
      forall i,
        0 <= i <= MaxNumber ->
        outcome (nodes st p) i <> NoDecree /\ outcome (nodes st q) i <> NoDecree ->
        outcome (nodes st p) i = outcome (nodes st q) i.
Definition ChosenIn (st : State) (i : Z) (b : Z) (d : Z) : Prop :=
  exists Q0,
    SubsetOf (members N) Q0 /\
    majb N Q0 = true /\ (forall p, Legislator p -> Q0 p = true -> votes st p i (b, d)).
Definition Chosen (st : State) (i : Z) (x : Z) : Prop :=
  0 <= x <= MaxDecree /\ (exists b, 0 <= b <= MaxBallot /\ ChosenIn st i b x).
Definition OutcomeChosen (st : State) : Prop :=
  forall p,
    Legislator p ->
    forall i, 0 <= i <= MaxNumber -> outcome (nodes st p) i <> NoDecree -> Chosen st i (outcome (nodes st p) i).
Definition Ordering (st : State) : Prop :=
  forall x,
    Legislator x ->
    forall k,
      0 <= k <= MaxNumber ->
      status (nodes st x) = Polling /\
      IsImportant (decree (nodes st x) k) = true /\
      dec (maxVote (nodes st x) k) = NoDecree ->
      forall i,
        0 <= i <= MaxNumber ->
        forall c,
          0 <= c <= MaxBallot ->
          forall d,
            0 <= d <= MaxDecree ->
            k <= i /\ c < lastTried (nodes st x) /\ IsImportant d = true -> ~ ChosenIn st i c d.

Definition Assumptions : Prop :=
  (0 <= N /\ N <> 0) /\ 0 <= MaxBallot /\ 0 <= MaxDecree /\ 0 <= MaxNumber /\ Buggy = false.

End Machine.

Arguments Owner : simpl never.
Arguments Prefix : simpl never.
Arguments Step : simpl never.
