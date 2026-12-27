(* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
 *
 * Licensed under the Apache License, Version 2.0 (the "License").
 * SPDX-License-Identifier: Apache-2.0
 *)
From Stdlib Require Import ZArith List Bool.
From UltraState Require Import Ranges Majority Update Finite Cluster.
Import ListNotations.
Open Scope Z_scope.

Class Constants := mkConstants { N : Z; MaxTerm : Z; Buggy : bool }.
Abbreviation Server := (Member N).

Record Node := mkNode { me : Z; term : Z; leads : bool; target : Z; stand : bool }.
Definition Node_eqb (a b : Node) : bool :=
  (me a =? me b) &&
  ((term a =? term b) && (Bool.eqb (leads a) (leads b) && ((target a =? target b) && Bool.eqb (stand a) (stand b)))).

Inductive Message :=
| TimeoutNow (to : Z) (term : Z).

Inductive Event :=
| Raft (term : Z) (leads : bool)
| Transfer (server : Z)
| Holds (server : Z)
| Abort
| Restart
| EvTimeoutNow (to : Z) (term : Z).

(* The event that a message arrives as, and the node it is addressed to. *)
Definition of_message (m : Message) : Event :=
  match m with
  | TimeoutNow a1 a2 => EvTimeoutNow a1 a2
  end.
Definition to_of (m : Message) : Z :=
  match m with
  | TimeoutNow a _ => a
  end.

Record NodeOut := mkOut { node : Node; out : list Message }.

Section Machine.
Context {C : Constants}.

(* RaftTransfer *)
Definition Nil : Z := -1.
Definition Quiet (s : Node) : NodeOut := mkOut s [].
Definition Send (s : Node) (m : Message) : NodeOut := mkOut s [m].
Definition InitNode (p : Z) : Node := mkNode p 0 false Nil false.
Definition Step (s : Node) (e : Event) : NodeOut :=
  match e with
  | Raft e_term e_leads =>
    if (e_term =? term s) && Bool.eqb e_leads (leads s)
    then Quiet s
    else Quiet (mkNode (me s) e_term e_leads (if Buggy then target s else Nil) false)
  | Transfer e_server =>
    if leads s && (target s =? Nil) && negb (e_server =? me s)
    then Quiet (mkNode (me s) (term s) (leads s) e_server (stand s))
    else Quiet s
  | Holds e_server => if leads s && (target s =? e_server) then Send s (TimeoutNow e_server (term s)) else Quiet s
  | Abort => Quiet (mkNode (me s) (term s) (leads s) Nil (stand s))
  | EvTimeoutNow _ e_term =>
    if (e_term =? term s) && negb (leads s)
    then Quiet (mkNode (me s) (term s) (leads s) (target s) true)
    else Quiet s
  | Restart => Quiet (InitNode (me s))
  end.

(* The domains of the fields. *)
Definition NodeOK (a : Node) : Prop :=
  Server (me a) /\ 0 <= term a <= MaxTerm /\ (Server (target a) \/ target a = Nil).
Definition MessageOK (m : Message) : Prop :=
  match m with
  | TimeoutNow a1 a2 => Server a1 /\ 0 <= a2 <= MaxTerm
  end.
Definition LocalEventOK (e : Event) : Prop :=
  match e with
  | Raft a1 _ => 0 <= a1 <= MaxTerm
  | Transfer a1 => Server a1
  | Holds a1 => Server a1
  | Abort => True
  | Restart => True
  | _ => False
  end.
(* Equality of nodes: field by field, a function's values on its domain. *)
Definition NodeEq (a b : Node) : Prop :=
  me a = me b /\ term a = term b /\ leads a = leads b /\ target a = target b /\ stand a = stand b.

(* The cluster *)
Record State := mkState {
  nodes : Z -> Node; net : Message -> Prop; begun : Z * Z * Z -> Prop; held : Z * Z -> Prop }.

Definition Init (st : State) : Prop :=
  (forall q, Server q -> nodes st q = InitNode q) /\
  (forall m, ~ net st m) /\
  (forall x, ~ begun st x) /\
  (forall x, ~ held st x).

Definition Take (p : Z) (e : Event) (st st' : State) : Prop :=
  let r := Step (nodes st p) e in
  (~ NodeEq (node r) (nodes st p) \/ ~ (forall m, In m (out r) -> net st m)) /\
  (forall q, nodes st' q = upd (nodes st) p (node r) q) /\
  (forall m, net st' m <-> net st m \/ In m (out r)) /\
  (forall x,
      begun st' x <->
        match e with
        | Transfer _ =>
          if negb (target (node r) =? target (nodes st p))
          then begun st x \/ x = (term (node r), p, target (node r))
          else begun st x
        | _ => begun st x
        end) /\
  (forall x,
      held st' x <->
        match e with
        | Holds e_server =>
          if e_server =? target (nodes st p) then held st x \/ x = (term (nodes st p), e_server) else held st x
        | _ => held st x
        end).

Definition Next (st st' : State) : Prop :=
  exists p, Server p /\
    ((exists e, LocalEventOK e /\ Take p e st st') \/
     (exists m, net st m /\ to_of m = p /\ Take p (of_message m) st st')).

(* RaftTransferCluster *)
Definition EndsWithItsTerm (st : State) : Prop :=
  forall p,
    Server p ->
    target (nodes st p) <> Nil -> leads (nodes st p) = true /\ begun st (term (nodes st p), p, target (nodes st p)).
Definition StandsWhenReady (st : State) : Prop :=
  forall p, Server p -> stand (nodes st p) = true -> held st (term (nodes st p), p).

Definition Assumptions : Prop := (0 <= N /\ N <> 0) /\ 0 <= MaxTerm /\ Buggy = false.

End Machine.
