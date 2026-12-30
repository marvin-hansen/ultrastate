(* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
 *
 * Licensed under the Apache License, Version 2.0 (the "License").
 * SPDX-License-Identifier: Apache-2.0
 *)
From Stdlib Require Import ZArith List Bool.
From UltraState Require Import Ranges Majority Update Finite Cluster.
Import ListNotations.
Open Scope Z_scope.
From UltraState Require Export Sequences.

Class Constants := mkConstants {
  N : Z; MaxView : Z; MaxLog : Z; MaxOp : Z; MaxNonce : Z; FirstFaulty : Z; LastFaulty : Z; DiskView : bool;
  Buggy : bool }.
Abbreviation Replica := (Member N).

Inductive Status := Normal | ViewChange | Recovering.
Definition Status_eqb (a b : Status) : bool :=
  match a, b with Normal, Normal | ViewChange, ViewChange | Recovering, Recovering => true | _, _ => false end.

Record Node := mkNode {
  me : Z; nonce : Z; view : Z; status : Status; log : list Z; commit : Z; lastNormal : Z; acked : Z -> Z;
  svcFrom : Z -> bool; dvcFrom : Z -> bool; dvcLog : list Z; dvcNormal : Z; dvcCommit : Z; recFrom : Z -> bool;
  recView : Z; recLog : list Z; recCommit : Z }.

Record Commitment := mkCommitment { op : Z; Commitment_view : Z }.
Definition Commitment_eqb (a b : Commitment) : bool := (op a =? op b) && (Commitment_view a =? Commitment_view b).

Inductive Message :=
| Prepare (to : Z) (v : Z) (op : Z) (n : Z) (k : Z)
| PrepareOk (to : Z) (v : Z) (n : Z) (i : Z)
| Commit (to : Z) (v : Z) (k : Z)
| StartViewChange (to : Z) (v : Z) (i : Z)
| DoViewChange (to : Z) (v : Z) (l : list Z) (vn : Z) (k : Z) (i : Z)
| StartView (to : Z) (v : Z) (l : list Z) (k : Z)
| Recovery (to : Z) (i : Z) (x : Z)
| RecoveryResponse (to : Z) (v : Z) (x : Z) (l : list Z) (k : Z) (j : Z).

Inductive Event :=
| ClientRequest (op : Z)
| Timeout
| SendCommit
| SendDoViewChange
| Crash
| EvPrepare (to : Z) (v : Z) (op : Z) (n : Z) (k : Z)
| EvPrepareOk (to : Z) (v : Z) (n : Z) (i : Z)
| EvCommit (to : Z) (v : Z) (k : Z)
| EvStartViewChange (to : Z) (v : Z) (i : Z)
| EvDoViewChange (to : Z) (v : Z) (l : list Z) (vn : Z) (k : Z) (i : Z)
| EvStartView (to : Z) (v : Z) (l : list Z) (k : Z)
| EvRecovery (to : Z) (i : Z) (x : Z)
| EvRecoveryResponse (to : Z) (v : Z) (x : Z) (l : list Z) (k : Z) (j : Z).

(* The event that a message arrives as, and the node it is addressed to. *)
Definition of_message (m : Message) : Event :=
  match m with
  | Prepare a1 a2 a3 a4 a5 => EvPrepare a1 a2 a3 a4 a5
  | PrepareOk a1 a2 a3 a4 => EvPrepareOk a1 a2 a3 a4
  | Commit a1 a2 a3 => EvCommit a1 a2 a3
  | StartViewChange a1 a2 a3 => EvStartViewChange a1 a2 a3
  | DoViewChange a1 a2 a3 a4 a5 a6 => EvDoViewChange a1 a2 a3 a4 a5 a6
  | StartView a1 a2 a3 a4 => EvStartView a1 a2 a3 a4
  | Recovery a1 a2 a3 => EvRecovery a1 a2 a3
  | RecoveryResponse a1 a2 a3 a4 a5 a6 => EvRecoveryResponse a1 a2 a3 a4 a5 a6
  end.
Definition to_of (m : Message) : Z :=
  match m with
  | Prepare a _ _ _ _ => a
  | PrepareOk a _ _ _ => a
  | Commit a _ _ => a
  | StartViewChange a _ _ => a
  | DoViewChange a _ _ _ _ _ => a
  | StartView a _ _ _ => a
  | Recovery a _ _ => a
  | RecoveryResponse a _ _ _ _ _ => a
  end.

Record NodeOut := mkOut { node : Node; out : list Message }.

Section Machine.
Context {C : Constants}.

(* VsrReplica *)
Definition NoNonce : Z := 0.
Definition NoView : Z := -1.
Definition NoCommit : Z := -1.
Definition Primary (v : Z) : Z := v mod N.
Definition IsPrimary (s : Node) : bool := Primary (view s) =? me s.
Definition Peer (me0 : Z) (t : Z) : Z := (me0 + t) mod N.
Definition Quiet (s : Node) : NodeOut := mkOut s [].
Definition Min (a : Z) (b : Z) : Z := if a <=? b then a else b.
Definition Max (a : Z) (b : Z) : Z := if b <=? a then a else b.
Definition Send (s : Node) (m : Message) : NodeOut := mkOut s [m].
Definition F : Z := (N - 1) / 2.
Definition Acked (me0 : Z) (a : Z -> Z) (len0 : Z) (n : Z) : bool :=
  (n <=? len0) && (F <=? card N (fun x => ((0 <=? x) && (x <=? N - 1)) && negb (x =? me0) && (n <=? a x))).
Definition CommitPoint (me0 : Z) (a : Z -> Z) (len0 : Z) : Z :=
  choose (zr 0 MaxLog)
    (fun n => Acked me0 a len0 n && forallb (fun x => negb (Acked me0 a len0 x)) (zr (n + 1) MaxLog)).
Definition Active (s : Node) : bool := negb (Status_eqb (status s) Recovering) || Buggy.
Definition NoAcks : Z -> Z := fun _ => 0.
Definition Settled (s : Node) : Node :=
  mkNode (me s) (nonce s) (view s) (status s) (log s) (commit s) (lastNormal s) NoAcks (fun _ => false)
    (fun _ => false) [] NoView 0 (fun _ => false) NoView [] NoCommit.
Definition SVCs (me0 : Z) (v : Z) : list Message :=
  map (fun t => StartViewChange (Peer me0 t) v me0) (zr 1 (N - 1)).
Definition DVC (s : Node) : Message :=
  DoViewChange (Primary (view s)) (view s) (log s) (lastNormal s) (commit s) (me s).
Definition StartViews (me0 : Z) (v : Z) (l : list Z) (k : Z) : list Message :=
  map (fun t => StartView (Peer me0 t) v l k) (zr 1 (N - 1)).
Definition Step (s : Node) (e : Event) : NodeOut :=
  match e with
  | ClientRequest e_op =>
    if Status_eqb (status s) Normal && IsPrimary s && (len (log s) <? MaxLog)
    then mkOut
        (mkNode (me s) (nonce s) (view s) (status s) (log s ++ [e_op]) (commit s) (lastNormal s) (acked s)
            (svcFrom s) (dvcFrom s) (dvcLog s) (dvcNormal s) (dvcCommit s) (recFrom s) (recView s) (recLog s)
            (recCommit s))
        (map (fun t => Prepare (Peer (me s) t) (view s) e_op (len (log s) + 1) (commit s)) (zr 1 (N - 1)))
    else Quiet s
  | EvPrepare _ e_v e_op e_n e_k =>
    if Status_eqb (status s) Normal && (e_v =? view s) && negb (IsPrimary s) && (e_n =? len (log s) + 1)
    then Send
        (mkNode (me s) (nonce s) (view s) (status s) (log s ++ [e_op]) (Max (commit s) (Min e_k e_n)) (lastNormal s)
            (acked s) (svcFrom s) (dvcFrom s) (dvcLog s) (dvcNormal s) (dvcCommit s) (recFrom s) (recView s)
            (recLog s) (recCommit s)) (PrepareOk (Primary (view s)) (view s) e_n (me s))
    else Quiet s
  | EvPrepareOk _ e_v e_n e_i =>
    if Status_eqb (status s) Normal && (e_v =? view s) && IsPrimary s && (e_n <=? len (log s))
    then Quiet
        (let a := upd (acked s) e_i (Max (acked s e_i) e_n) in
          mkNode (me s) (nonce s) (view s) (status s) (log s) (Max (commit s) (CommitPoint (me s) a (len (log s))))
            (lastNormal s) a (svcFrom s) (dvcFrom s) (dvcLog s) (dvcNormal s) (dvcCommit s) (recFrom s) (recView s)
            (recLog s) (recCommit s))
    else Quiet s
  | SendCommit =>
    if Status_eqb (status s) Normal && IsPrimary s && (commit s =? len (log s))
    then mkOut s (map (fun t => Commit (Peer (me s) t) (view s) (commit s)) (zr 1 (N - 1)))
    else Quiet s
  | EvCommit _ e_v e_k =>
    if Status_eqb (status s) Normal && (e_v =? view s) && negb (IsPrimary s)
    then Quiet
        (mkNode (me s) (nonce s) (view s) (status s) (log s) (Max (commit s) (Min e_k (len (log s)))) (lastNormal s)
            (acked s) (svcFrom s) (dvcFrom s) (dvcLog s) (dvcNormal s) (dvcCommit s) (recFrom s) (recView s)
            (recLog s) (recCommit s))
    else Quiet s
  | Timeout =>
    if Active s && (view s <? MaxView) && (Status_eqb (status s) ViewChange || negb (IsPrimary s))
    then mkOut
        (let t := Settled s in
          mkNode (me t) (nonce t) (view s + 1) ViewChange (log t) (commit t) (lastNormal t) (acked t)
            (fun _ => false) (dvcFrom t) (dvcLog t) (dvcNormal t) (dvcCommit t) (recFrom t) (recView t) (recLog t)
            (recCommit t)) (SVCs (me s) (view s + 1))
    else Quiet s
  | EvStartViewChange _ e_v e_i =>
    if negb (Active s) || (e_v <? view s)
    then Quiet s
    else if view s <? e_v
    then mkOut
        (let t := Settled s in
          mkNode (me t) (nonce t) e_v ViewChange (log t) (commit t) (lastNormal t) (acked t) (fun x => x =? e_i)
            (dvcFrom t) (dvcLog t) (dvcNormal t) (dvcCommit t) (recFrom t) (recView t) (recLog t) (recCommit t))
        (SVCs (me s) e_v)
    else if Status_eqb (status s) ViewChange
    then Quiet
        (mkNode (me s) (nonce s) (view s) (status s) (log s) (commit s) (lastNormal s) (acked s)
            (fun x => svcFrom s x || (x =? e_i)) (dvcFrom s) (dvcLog s) (dvcNormal s) (dvcCommit s) (recFrom s)
            (recView s) (recLog s) (recCommit s))
    else Quiet s
  | SendDoViewChange =>
    if Status_eqb (status s) ViewChange && (F <=? card N (svcFrom s)) then Send s (DVC s) else Quiet s
  | EvDoViewChange _ e_v e_l e_vn e_k e_i =>
    if negb (Active s) ||
      negb (Primary e_v =? me s) ||
      (e_v <? view s) ||
      (e_v =? view s) && (negb (Status_eqb (status s) ViewChange) || dvcFrom s e_i)
    then Quiet s
    else let t := Settled s in
    if view s <? e_v
    then mkOut
        (mkNode (me t) (nonce t) e_v ViewChange (log t) (commit t) (lastNormal t) (acked t) (svcFrom t)
            (fun x => x =? e_i) e_l e_vn e_k (recFrom t) (recView t) (recLog t) (recCommit t)) (SVCs (me s) e_v)
    else let k := Max (dvcCommit s) e_k in
    let newer := (dvcNormal s <? e_vn) || (e_vn =? dvcNormal s) && (len (dvcLog s) <? len e_l) in
    let l := if newer then e_l else dvcLog s in
    let from := fun x => dvcFrom s x || (x =? e_i) in
    if (F + 1 <=? card N from) && from (me s)
    then mkOut
        (mkNode (me t) (nonce t) (view t) Normal l k (view s) (acked t) (svcFrom t) (dvcFrom t) (dvcLog t)
            (dvcNormal t) (dvcCommit t) (recFrom t) (recView t) (recLog t) (recCommit t))
        (StartViews (me s) (view s) l k)
    else Quiet
      (mkNode (me s) (nonce s) (view s) (status s) (log s) (commit s) (lastNormal s) (acked s) (svcFrom s) from l
          (if newer then e_vn else dvcNormal s) k (recFrom s) (recView s) (recLog s) (recCommit s))
  | EvStartView _ e_v e_l e_k =>
    if Active s && ((view s <? e_v) || (e_v =? view s) && Status_eqb (status s) ViewChange)
    then let k := Max (commit s) e_k in
      let b :=
        let t := Settled s in
        mkNode (me t) (nonce t) e_v Normal e_l k e_v (acked t) (svcFrom t) (dvcFrom t) (dvcLog t) (dvcNormal t)
          (dvcCommit t) (recFrom t) (recView t) (recLog t) (recCommit t)
      in
      if k <? len e_l then Send b (PrepareOk (Primary e_v) e_v (len e_l) (me s)) else Quiet b
    else Quiet s
  | Crash =>
    if (nonce s <? MaxNonce) && (FirstFaulty <=? me s) && (me s <=? LastFaulty)
    then mkOut
        (let t := Settled s in
          mkNode (me t) (nonce t + 1) (if DiskView then view t else 0) Recovering [] 0 0 (acked t) (svcFrom t)
            (dvcFrom t) (dvcLog t) (dvcNormal t) (dvcCommit t) (recFrom t) (recView t) (recLog t) (recCommit t))
        (map (fun t0 => Recovery (Peer (me s) t0) (me s) (nonce s + 1)) (zr 1 (N - 1)))
    else Quiet s
  | EvRecovery _ e_i e_x =>
    if Status_eqb (status s) Normal
    then Send s
        (RecoveryResponse e_i (view s) e_x (if IsPrimary s then log s else [])
            (if IsPrimary s then commit s else NoCommit) (me s))
    else Quiet s
  | EvRecoveryResponse _ e_v e_x e_l e_k e_j =>
    if Status_eqb (status s) Recovering && (e_x =? nonce s) && (view s <=? e_v)
    then let fromPrimary := (recView s <=? e_v) && negb (e_k =? NoCommit) in
      let later := recView s <? e_v in
      let l := if fromPrimary then e_l else if later then [] else recLog s in
      let k := if fromPrimary then e_k else if later then NoCommit else recCommit s in
      let w := if later then e_v else recView s in
      let from := fun x => recFrom s x || (x =? e_j) in
      if (F + 1 <=? card N from) && negb (w =? NoView) && negb (k =? NoCommit)
      then Quiet
          (let t := Settled s in
            mkNode (me t) (nonce t) w Normal l k w (acked t) (svcFrom t) (dvcFrom t) (dvcLog t) (dvcNormal t)
              (dvcCommit t) (recFrom t) (recView t) (recLog t) (recCommit t))
      else Quiet
        (mkNode (me s) (nonce s) (view s) (status s) (log s) (commit s) (lastNormal s) (acked s) (svcFrom s)
            (dvcFrom s) (dvcLog s) (dvcNormal s) (dvcCommit s) from w l k)
    else Quiet s
  end.
Definition InitNode (i : Z) : Node :=
  mkNode i NoNonce 0 Normal [] 0 0 NoAcks (fun _ => false) (fun _ => false) [] NoView 0 (fun _ => false) NoView []
    NoCommit.
(* VsrCluster *)
Definition NewlyCommitted (s : Node) (hist : list Commitment) : list Commitment :=
  let h := len hist in
  map (fun t => mkCommitment (elt 0 (log s) (h + t)) (view s))
    (zr 1 (let c := Min (commit s) (len (log s)) in if h <? c then c - h else 0)).

(* The domains of the fields. *)
Definition NodeOK (a : Node) : Prop :=
  Replica (me a) /\
  (1 <= nonce a <= MaxNonce \/ nonce a = NoNonce) /\
  0 <= view a <= MaxView /\
  (len (log a) <= MaxLog /\ (forall x, In x (log a) -> 0 <= x <= MaxOp)) /\
  0 <= commit a <= MaxLog /\
  0 <= lastNormal a <= MaxView /\
  (forall x, Replica x -> 0 <= acked a x <= MaxLog) /\
  (forall x, svcFrom a x = true -> Replica x) /\
  (forall x, dvcFrom a x = true -> Replica x) /\
  (len (dvcLog a) <= MaxLog /\ (forall x, In x (dvcLog a) -> 0 <= x <= MaxOp)) /\
  (0 <= dvcNormal a <= MaxView \/ dvcNormal a = NoView) /\
  0 <= dvcCommit a <= MaxLog /\
  (forall x, recFrom a x = true -> Replica x) /\
  (0 <= recView a <= MaxView \/ recView a = NoView) /\
  (len (recLog a) <= MaxLog /\ (forall x, In x (recLog a) -> 0 <= x <= MaxOp)) /\
  (0 <= recCommit a <= MaxLog \/ recCommit a = NoCommit).
Definition CommitmentOK (a : Commitment) : Prop := 0 <= op a <= MaxOp /\ 0 <= Commitment_view a <= MaxView.
Definition MessageOK (m : Message) : Prop :=
  match m with
  | Prepare a1 a2 a3 a4 a5 =>
    Replica a1 /\ 0 <= a2 <= MaxView /\ 0 <= a3 <= MaxOp /\ 1 <= a4 <= MaxLog /\ 0 <= a5 <= MaxLog
  | PrepareOk a1 a2 a3 a4 => Replica a1 /\ 0 <= a2 <= MaxView /\ 1 <= a3 <= MaxLog /\ Replica a4
  | Commit a1 a2 a3 => Replica a1 /\ 0 <= a2 <= MaxView /\ 0 <= a3 <= MaxLog
  | StartViewChange a1 a2 a3 => Replica a1 /\ 0 <= a2 <= MaxView /\ Replica a3
  | DoViewChange a1 a2 a3 a4 a5 a6 =>
    Replica a1 /\
    0 <= a2 <= MaxView /\
    (len a3 <= MaxLog /\ (forall x, In x a3 -> 0 <= x <= MaxOp)) /\
    0 <= a4 <= MaxView /\
    0 <= a5 <= MaxLog /\
    Replica a6
  | StartView a1 a2 a3 a4 =>
    Replica a1 /\
    0 <= a2 <= MaxView /\
    (len a3 <= MaxLog /\ (forall x, In x a3 -> 0 <= x <= MaxOp)) /\
    0 <= a4 <= MaxLog
  | Recovery a1 a2 a3 => Replica a1 /\ Replica a2 /\ 1 <= a3 <= MaxNonce
  | RecoveryResponse a1 a2 a3 a4 a5 a6 =>
    Replica a1 /\
    0 <= a2 <= MaxView /\
    1 <= a3 <= MaxNonce /\
    (len a4 <= MaxLog /\ (forall x, In x a4 -> 0 <= x <= MaxOp)) /\
    (0 <= a5 <= MaxLog \/ a5 = NoCommit) /\
    Replica a6
  end.
Definition LocalEventOK (e : Event) : Prop :=
  match e with
  | ClientRequest a1 => 0 <= a1 <= MaxOp
  | Timeout => True
  | SendCommit => True
  | SendDoViewChange => True
  | Crash => True
  | _ => False
  end.
(* Equality of nodes: field by field, a function's values on its domain. *)
Definition NodeEq (a b : Node) : Prop :=
  me a = me b /\
  nonce a = nonce b /\
  view a = view b /\
  status a = status b /\
  log a = log b /\
  commit a = commit b /\
  lastNormal a = lastNormal b /\
  (forall x, Replica x -> acked a x = acked b x) /\
  (forall x, Replica x -> svcFrom a x = svcFrom b x) /\
  (forall x, Replica x -> dvcFrom a x = dvcFrom b x) /\
  dvcLog a = dvcLog b /\
  dvcNormal a = dvcNormal b /\
  dvcCommit a = dvcCommit b /\
  (forall x, Replica x -> recFrom a x = recFrom b x) /\
  recView a = recView b /\
  recLog a = recLog b /\
  recCommit a = recCommit b.

(* The cluster *)
Record State := mkState { nodes : Z -> Node; net : Message -> Prop; committed : list Commitment }.

Definition Init (st : State) : Prop :=
  (forall q, Replica q -> nodes st q = InitNode q) /\ (forall m, ~ net st m) /\ committed st = [].

Definition Take (p : Z) (e : Event) (st st' : State) : Prop :=
  let r := Step (nodes st p) e in
  (~ NodeEq (node r) (nodes st p) \/ ~ (forall m, In m (out r) -> net st m)) /\
  (forall q, nodes st' q = upd (nodes st) p (node r) q) /\
  (forall m, net st' m <-> net st m \/ In m (out r)) /\
  committed st' = committed st ++ NewlyCommitted (node r) (committed st).

Definition Next (st st' : State) : Prop :=
  exists p, Replica p /\
    ((exists e, LocalEventOK e /\ Take p e st st') \/
     (exists m, net st m /\ to_of m = p /\ Take p (of_message m) st st')).

(* VsrCluster *)
Definition CommitInLog (st : State) : Prop := forall i, Replica i -> commit (nodes st i) <= len (log (nodes st i)).
Definition CommittedAgree (st : State) : Prop :=
  forall i,
    Replica i ->
    forall j,
      Replica j ->
      forall n,
        1 <= n <= MaxLog ->
        n <= Min (commit (nodes st i)) (len (log (nodes st i))) /\
        n <= Min (commit (nodes st j)) (len (log (nodes st j))) ->
        elt 0 (log (nodes st i)) n = elt 0 (log (nodes st j)) n.
Definition CommittedKept (st : State) : Prop :=
  forall i,
    Replica i ->
    forall n,
      1 <= n <= len (committed st) ->
      n <= Min (commit (nodes st i)) (len (log (nodes st i))) ->
      elt 0 (log (nodes st i)) n = op (elt (mkCommitment 0 0) (committed st) n).
Definition CommittedSurvives (st : State) : Prop :=
  forall i,
    Replica i ->
    forall n,
      1 <= n <= len (committed st) ->
      status (nodes st i) = Normal /\ Commitment_view (elt (mkCommitment 0 0) (committed st) n) < view (nodes st i) ->
      n <= len (log (nodes st i)) /\ elt 0 (log (nodes st i)) n = op (elt (mkCommitment 0 0) (committed st) n).

Definition Assumptions : Prop :=
  0 <= N /\
  N mod 2 = 1 /\
  0 <= MaxView /\
  0 <= MaxLog /\
  0 <= MaxOp /\
  0 <= MaxNonce /\
  DiskView = true /\
  Buggy = false.

End Machine.

Arguments Primary : simpl never.
Arguments Peer : simpl never.
Arguments F : simpl never.
Arguments Acked : simpl never.
Arguments CommitPoint : simpl never.
Arguments Step : simpl never.
