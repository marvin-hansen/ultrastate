(* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
 *
 * Licensed under the Apache License, Version 2.0 (the "License").
 * SPDX-License-Identifier: Apache-2.0
 *)
From Stdlib Require Import ZArith Lia List Bool.
From UltraState Require Import Ranges Majority Update Finite Cluster.
From Proof Require Import Spec.
Import ListNotations.
Open Scope Z_scope.

Section Exec.
Context {C : Constants}.

Definition Node_eqb (a b : Node) : bool :=
  (me a =? me b) &&
  (forallb (fun x => outcome a x =? outcome b x) (zr 0 MaxNumber) &&
    ((lastTried a =? lastTried b) &&
      ((nextBal a =? nextBal b) &&
        (forallb (fun x => prevBal a x =? prevBal b x) (zr 0 MaxNumber) &&
          (forallb (fun x => prevDec a x =? prevDec b x) (zr 0 MaxNumber) &&
            (Status_eqb (status a) (status b) &&
              (forallb (fun x => Bool.eqb (senders a x) (senders b x)) (members N) &&
                (forallb (fun x => Vote_eqb (maxVote a x) (maxVote b x)) (zr 0 MaxNumber) &&
                  (forallb (fun x => Bool.eqb (quorum a x) (quorum b x)) (members N) &&
                    (forallb (fun x => decree a x =? decree b x) (zr 0 MaxNumber) &&
                      forallb (fun x => forallb (fun x0 => Bool.eqb (voters a x x0) (voters b x x0)) (members N))
                        (zr 0 MaxNumber))))))))))).
Definition Message_eqb (a b : Message) : bool :=
  match a, b with
  | NextBallot a1 a2 a3, NextBallot b1 b2 b3 => (a1 =? b1) && ((a2 =? b2) && (a3 =? b3))
  | LastVote a1 a2 a3 a4 a5, LastVote b1 b2 b3 b4 b5 =>
    (a1 =? b1) && ((a2 =? b2) && ((a3 =? b3) && (list_eqb Vote_eqb a4 b4 && list_eqb Z.eqb a5 b5)))
  | BeginBallot a1 a2 a3 a4 a5, BeginBallot b1 b2 b3 b4 b5 =>
    (a1 =? b1) && ((a2 =? b2) && (list_eqb Bool.eqb a3 b3 && ((a4 =? b4) && (a5 =? b5))))
  | Voted a1 a2 a3 a4, Voted b1 b2 b3 b4 => (a1 =? b1) && ((a2 =? b2) && ((a3 =? b3) && (a4 =? b4)))
  | Success a1 a2 a3, Success b1 b2 b3 => (a1 =? b1) && ((a2 =? b2) && (a3 =? b3))
  | _, _ => false
  end.

Lemma Status_eqb_ok : forall a b, decides (a = b) (Status_eqb a b).
Proof. decide_constructors. Qed.
Lemma Vote_eqb_ok : forall a b, decides (a = b) (Vote_eqb a b).
Proof. unfold Vote_eqb. decide_fields ltac:(first [ apply Status_eqb_ok | apply d_pair | apply d_list ]). Qed.
Lemma NodeEq_ok : forall a b, decides (NodeEq a b) (Node_eqb a b).
Proof. intros. unfold NodeEq, Node_eqb. decide_by ltac:(first [ apply Status_eqb_ok | apply Vote_eqb_ok | apply d_pair | apply d_list ]). Qed.
Lemma Message_eqb_ok : forall a b, decides (a = b) (Message_eqb a b).
Proof. decide_fields ltac:(first [ apply Status_eqb_ok | apply Vote_eqb_ok | apply d_pair | apply d_list ]). Qed.
Ltac equal := first [ apply Status_eqb_ok | apply Vote_eqb_ok | apply Message_eqb_ok | apply d_pair | apply d_list ].

(* A state whose sets are lists, and the state of the specification it stands for. *)
Record StateX := mkStateX { nodesX : Z -> Node; netX : list Message; votesX : Z -> Z -> list (Z * Z) }.
Definition den (sx : StateX) : State :=
  mkState (nodesX sx) (fun y => In y (netX sx)) (fun q q0 y => In y (votesX sx q q0)).
(* The same state: the same values and the same elements in each set. *)
Definition Same (a b : State) : Prop :=
  (forall q, Legislator q -> nodes a q = nodes b q) /\
  (forall y, net a y <-> net b y) /\
  (forall q, Legislator q -> forall q0, 0 <= q0 <= MaxNumber -> forall y, votes a q q0 y <-> votes b q q0 y).

Definition local_events : list Event :=
  flat_map (fun a1 => [TryNewBallot a1]) (zr 0 MaxBallot) ++
  flat_map (fun a1 => flat_map (fun a2 => [Propose a1 a2]) (zr 0 MaxDecree)) (zr 0 MaxNumber) ++
  [Forget].

Definition initX : StateX := mkStateX (fun q => InitNode q) [] (fun q q0 => []).
Definition takeX (p : Z) (e : Event) (sx : StateX) : list StateX :=
  let r := Step (nodesX sx p) e in
  if negb (Node_eqb (node r) (nodesX sx p)) ||
     negb (forallb (fun m => existsb (Message_eqb m) (netX sx)) (out r))
  then [mkStateX (upd (nodesX sx) p (node r)) (netX sx ++ out r)
          (fun q q0 =>
              if forallb (fun x => prevBal (node r) x =? prevBal (nodesX sx p) x) (zr 0 MaxNumber) &&
                forallb (fun x => prevDec (node r) x =? prevDec (nodesX sx p) x) (zr 0 MaxNumber)
              then votesX sx q q0
              else if q =? p
              then if negb (prevBal (node r) q0 =? prevBal (nodesX sx p) q0) ||
                  negb (prevDec (node r) q0 =? prevDec (nodesX sx p) q0)
                then votesX sx p q0 ++ [(prevBal (node r) q0, prevDec (node r) q0)]
                else votesX sx p q0
              else votesX sx q q0)]
  else [].
Definition nextX (sx : StateX) : list StateX :=
  successors N local_events of_message to_of netX takeX sx.

(* The domain of each variable of StateX, unfolded in State order. *)
Definition StateXOK (sx : StateX) : Prop :=
  (forall q, Legislator q -> NodeOK (nodesX sx q)) /\
  (forall x, In x (netX sx) -> MessageOK x) /\
  (forall q,
      Legislator q ->
      forall q0,
        0 <= q0 <= MaxNumber ->
        forall a b, In (a, b) (votesX sx q q0) -> 0 <= a <= MaxBallot /\ 0 <= b <= MaxDecree).

(* The two forms agree. *)
Lemma local_events_ok : forall e, LocalEventOK e <-> In e local_events.
Proof.
  intros e. unfold local_events. split.
  - destruct e; simpl LocalEventOK; intros H; try contradiction; in_union.
  - intros H. from_union; simpl; in_domains.
Qed.
Lemma guard_ok : forall p e sx, let r := Step (nodesX sx p) e in
  decides (~ NodeEq (node r) (nodesX sx p) \/ ~ (forall m, In m (out r) -> In m (netX sx)))
    (negb (Node_eqb (node r) (nodesX sx p)) ||
     negb (forallb (fun m => existsb (Message_eqb m) (netX sx)) (out r))).
Proof.
  intros. apply d_or; apply d_not; [apply NodeEq_ok|]. apply d_all_in. intros. apply d_in, Message_eqb_ok.
Qed.

Theorem init_ok : Init (den initX) /\ forall st, Init st -> Same st (den initX).
Proof.
  split; [unfold Init; simpl; conjuncts; auto|]. unfold Init, Same. simpl. intros st H.
  repeat match goal with H : _ /\ _ |- _ => destruct H end. conjuncts; initial.
Qed.
(* Every listed successor is one. *)
Lemma take_sound : forall p e sx y, In y (takeX p e sx) -> Take p e (den sx) (den y).
Proof.
  intros p e sx y H. unfold takeX in H.
  destruct (_ || _) eqn:G in H; [|destruct H]. apply (guard_ok p e sx) in G. destruct H as [<-|[]].
  unfold Take. split; [exact G|]. simpl. conjuncts; intros; [reflexivity | ..]; same_elements e.
Qed.
(* No other is one. *)
Lemma take_complete : forall p e sx st, Take p e (den sx) st -> exists y, In y (takeX p e sx) /\ Same st (den y).
Proof.
  intros p e sx st [G E]. unfold takeX. apply (guard_ok p e sx) in G. simpl in G. rewrite G.
  eexists. split; [left; reflexivity|]. unfold Same. simpl in *.
  repeat match goal with H : _ /\ _ |- _ => destruct H end.
  conjuncts; intros; rewrite_next; [reflexivity | ..]; same_elements e.
Qed.
Theorem next_sound : forall sx y, In y (nextX sx) -> Next (den sx) (den y).
Proof.
  intros sx y H. apply successors_in in H.
  destruct H as [p [Hp [[e [He H]]|[m [Hm [Ht H]]]]]]; exists p; (split; [exact Hp|]).
  - left. exists e. split; [apply local_events_ok, He | apply take_sound, H].
  - right. exists m. split; [exact Hm|]. split; [exact Ht | apply take_sound, H].
Qed.
Theorem next_complete : forall sx st, Next (den sx) st -> exists y, In y (nextX sx) /\ Same st (den y).
Proof.
  intros sx st [p [Hp [[e [He H]]|[m [Hm [Ht H]]]]]]; apply take_complete in H; destruct H as [y [Hy HS]]; exists y;
    (split; [apply successors_in; exists p; split; [exact Hp|] | exact HS]).
  - left. exists e. split; [apply local_events_ok, He | exact Hy].
  - right. exists m. auto.
Qed.

(* The properties, decided. *)
Definition ConsistentX (sx : StateX) : bool :=
  forallb
    (fun p =>
        forallb
          (fun q =>
              forallb
                (fun i =>
                    negb (negb (outcome (nodesX sx p) i =? NoDecree) && negb (outcome (nodesX sx q) i =? NoDecree)) ||
                    (outcome (nodesX sx p) i =? outcome (nodesX sx q) i)) (zr 0 MaxNumber)) (members N)) (members N).
Theorem Consistent_ok : forall sx, decides (Consistent (den sx)) (ConsistentX sx).
Proof. intros. unfold Consistent, ConsistentX. cbn [nodes net votes den]. decide_by ltac:(first [ equal ]). Qed.
Definition ChosenInX (sx : StateX) (i : Z) (b : Z) (d : Z) : bool :=
  existsb
    (fun Q0 =>
        majb N (mem Q0) &&
        forallb (fun p => negb (mem Q0 p) || existsb ((pair_eqb Z.eqb Z.eqb) (b, d)) (votesX sx p i)) (members N))
    (subsets (members N)).
Theorem ChosenIn_ok : forall sx i b d, decides (ChosenIn (den sx) i b d) (ChosenInX sx i b d).
Proof. intros. unfold ChosenIn, ChosenInX. cbn [nodes net votes den]. decide_by ltac:(first [ apply Consistent_ok | equal ]). Qed.
Definition ChosenX (sx : StateX) (i : Z) (x : Z) : bool :=
  ((0 <=? x) && (x <=? MaxDecree)) && existsb (fun b => ChosenInX sx i b x) (zr 0 MaxBallot).
Theorem Chosen_ok : forall sx i x, decides (Chosen (den sx) i x) (ChosenX sx i x).
Proof. intros. unfold Chosen, ChosenX. cbn [nodes net votes den]. decide_by ltac:(first [ apply Consistent_ok | apply ChosenIn_ok | equal ]). Qed.
Definition OutcomeChosenX (sx : StateX) : bool :=
  forallb
    (fun p =>
        forallb
          (fun i => negb (negb (outcome (nodesX sx p) i =? NoDecree)) || ChosenX sx i (outcome (nodesX sx p) i))
          (zr 0 MaxNumber)) (members N).
Theorem OutcomeChosen_ok : forall sx, decides (OutcomeChosen (den sx)) (OutcomeChosenX sx).
Proof. intros. unfold OutcomeChosen, OutcomeChosenX. cbn [nodes net votes den]. decide_by ltac:(first [ apply Consistent_ok | apply ChosenIn_ok | apply Chosen_ok | equal ]). Qed.
Definition OrderingX (sx : StateX) : bool :=
  forallb
    (fun x =>
        forallb
          (fun k =>
              negb
                (Status_eqb (status (nodesX sx x)) Polling &&
                  (IsImportant (decree (nodesX sx x) k) && (dec (maxVote (nodesX sx x) k) =? NoDecree))) ||
              forallb
                (fun i =>
                    forallb
                      (fun c =>
                          forallb
                            (fun d =>
                                negb ((k <=? i) && ((c <? lastTried (nodesX sx x)) && IsImportant d)) ||
                                negb (ChosenInX sx i c d)) (zr 0 MaxDecree)) (zr 0 MaxBallot)) (zr 0 MaxNumber))
          (zr 0 MaxNumber)) (members N).
Theorem Ordering_ok : forall sx, decides (Ordering (den sx)) (OrderingX sx).
Proof. intros. unfold Ordering, OrderingX. cbn [nodes net votes den]. decide_by ltac:(first [ apply Consistent_ok | apply ChosenIn_ok | apply Chosen_ok | apply OutcomeChosen_ok | equal ]). Qed.
Definition AssumptionsX : bool :=
  ((0 <=? N) && negb (N =? 0)) &&
  ((0 <=? MaxBallot) && ((0 <=? MaxDecree) && ((0 <=? MaxNumber) && Bool.eqb Buggy false))).
Theorem Assumptions_ok : decides Assumptions AssumptionsX.
Proof. unfold Assumptions, AssumptionsX. decide_by equal. Qed.

(* Same states behave alike, and exploration covers Reachable. *)
Lemma Same_refl : forall a, Same a a.
Proof. intros a. unfold Same. conjuncts; intros; first [ reflexivity | tauto ]. Qed.
Lemma Same_sym : forall a b, Same a b -> Same b a.
Proof. intros a b H. unfold Same in *. destruct H as [H0 [H1 H2]]. conjuncts; intros; first [ symmetry; solve [ auto ] | match goal with K : _ |- _ => symmetry; eapply K; eassumption end | match goal with K : _ |- _ => apply iff_sym; eapply K; eassumption end ]. Qed.
Lemma Same_trans : forall a b c, Same a b -> Same b c -> Same a c.
Proof. intros a b c H1 H2. unfold Same in *. destruct H1 as [A0 [A1 A2]]. destruct H2 as [B0 [B1 B2]]. conjuncts; intros; first [ reflexivity | first [ etransitivity; [ eapply A0; eauto | eapply B0; eauto ] | etransitivity; [ apply A1 | apply B1 ] | etransitivity; [ eapply A2; eauto | eapply B2; eauto ] ] ]. Qed.

Local Ltac same_rewrite_b b HS0 HS1 HS2 :=
  repeat match goal with
  | |- context [nodes b ?i0] => rewrite <- (HS0 i0 ltac:(assumption))
  | H : context [nodes b ?i0] |- _ => tryif (first [ constr_eq H HS0 | constr_eq H HS1 | constr_eq H HS2 ]) then fail else rewrite <- (HS0 i0 ltac:(assumption)) in H
  | |- context [net b ?y] => rewrite <- (HS1 y)
  | H : context [net b ?y] |- _ => tryif (first [ constr_eq H HS0 | constr_eq H HS1 | constr_eq H HS2 ]) then fail else rewrite <- (HS1 y) in H
  | |- context [votes b ?i0 ?i1 ?y] => rewrite <- (HS2 i0 ltac:(assumption) i1 ltac:(assumption) y)
  | H : context [votes b ?i0 ?i1 ?y] |- _ => tryif (first [ constr_eq H HS0 | constr_eq H HS1 | constr_eq H HS2 ]) then fail else rewrite <- (HS2 i0 ltac:(assumption) i1 ltac:(assumption) y) in H
  end.

Local Ltac same_transfer_prop b HS0 HS1 HS2 Ha :=
  lazymatch goal with
  | |- ~ _ =>
    let h := fresh in intro h; apply Ha; same_transfer_prop b HS0 HS1 HS2 h
  | |- ?A -> ?B =>
    let h := fresh in intro h;
    lazymatch type of Ha with
    | ?A' -> _ =>
      let ha := fresh in
      assert (ha : A') by (same_transfer_prop b HS0 HS1 HS2 h);
      specialize (Ha ha); clear ha;
      same_transfer_prop b HS0 HS1 HS2 Ha
    | _ => same_rewrite_b b HS0 HS1 HS2; first [ exact Ha | tauto | congruence ]
    end
  | |- forall _, _ =>
    let x := fresh in intro x;
    specialize (Ha x);
    same_transfer_prop b HS0 HS1 HS2 Ha
  | |- _ /\ _ =>
    let h1 := fresh in let h2 := fresh in
    destruct Ha as [h1 h2];
    split; [ same_transfer_prop b HS0 HS1 HS2 h1 | same_transfer_prop b HS0 HS1 HS2 h2 ]
  | |- _ \/ _ =>
    let h1 := fresh in
    destruct Ha as [h1 | h1]; [ left; same_transfer_prop b HS0 HS1 HS2 h1 | right; same_transfer_prop b HS0 HS1 HS2 h1 ]
  | |- exists _, _ =>
    let x := fresh in let h1 := fresh in
    destruct Ha as [x h1];
    exists x;
    same_transfer_prop b HS0 HS1 HS2 h1
  | _ =>
    same_rewrite_b b HS0 HS1 HS2; first [ exact Ha | tauto | congruence ]
  end.

Theorem Next_same : forall a b a', Same a b -> Next a a' -> exists b', Next b b' /\ Same a' b'.
Proof.
  intros a b a' HS [p [Hp [[e [He HT]]|[m [Hm [Hto HT]]]]]].
  - set (rb := Step (nodes b p) e).
    exists (mkState (upd (nodes b) p (node rb)) (fun m => net b m \/ In m (out rb))
  (fun q q0 x =>
      if forallb (fun x => prevBal (node rb) x =? prevBal (nodes b p) x) (zr 0 MaxNumber) &&
        forallb (fun x => prevDec (node rb) x =? prevDec (nodes b p) x) (zr 0 MaxNumber)
      then votes b q q0 x
      else if q =? p
      then if negb (prevBal (node rb) q0 =? prevBal (nodes b p) q0) ||
          negb (prevDec (node rb) q0 =? prevDec (nodes b p) q0)
        then votes b p q0 x \/ x = (prevBal (node rb) q0, prevDec (node rb) q0)
        else votes b p q0 x
      else votes b q q0 x)).
    unfold Same in HS. destruct HS as [HS0 [HS1 HS2]].
    unfold Take in HT. cbn zeta in HT. destruct HT as [HT0 [HT1 [HT2 HT3]]].
    assert (Heq : nodes a p = nodes b p) by (apply HS0; exact Hp).
    assert (Hrb : Step (nodes a p) e = rb) by (unfold rb; rewrite Heq; reflexivity).
    split.
    + exists p. split; [exact Hp|]. left. exists e. split; [exact He|].
      unfold Take. cbn zeta. change (Step (nodes b p) e) with rb. rewrite <- Hrb.
      split.
      * destruct HT0 as [HG|HG]; [left; rewrite <- Heq; exact HG | right; intro H; apply HG; intros x Hx; apply HS1; apply H; exact Hx].
      * conjuncts; intros; first [ reflexivity | tauto ].
    + unfold Same. cbn zeta. simpl. conjuncts; intros.
      * rewrite HT1. unfold upd. destruct (q =? p); [rewrite Hrb; reflexivity | apply HS0; assumption].
      * rewrite HT2. rewrite Hrb. split; intros [Hx|Hx]; [left; apply HS1, Hx | right; exact Hx | left; apply HS1, Hx | right; exact Hx].
            * rewrite HT3. rewrite ?Hrb, ?Heq. destruct e; split_cases; simpl; first [ apply HS2; assumption | split; intros [HA|HA]; [ left; apply HS2; try assumption; exact HA | right; exact HA | left; apply HS2; try assumption; exact HA | right; exact HA ] | intuition (try (apply HS2; assumption)) ].

  - set (e := of_message m). set (rb := Step (nodes b p) e).
    exists (mkState (upd (nodes b) p (node rb)) (fun m => net b m \/ In m (out rb))
  (fun q q0 x =>
      if forallb (fun x => prevBal (node rb) x =? prevBal (nodes b p) x) (zr 0 MaxNumber) &&
        forallb (fun x => prevDec (node rb) x =? prevDec (nodes b p) x) (zr 0 MaxNumber)
      then votes b q q0 x
      else if q =? p
      then if negb (prevBal (node rb) q0 =? prevBal (nodes b p) q0) ||
          negb (prevDec (node rb) q0 =? prevDec (nodes b p) q0)
        then votes b p q0 x \/ x = (prevBal (node rb) q0, prevDec (node rb) q0)
        else votes b p q0 x
      else votes b q q0 x)).
    unfold Same in HS. destruct HS as [HS0 [HS1 HS2]].
    unfold Take in HT. cbn zeta in HT. fold e in HT. destruct HT as [HT0 [HT1 [HT2 HT3]]].
    assert (Heq : nodes a p = nodes b p) by (apply HS0; exact Hp).
    assert (Hrb : Step (nodes a p) e = rb) by (unfold rb; rewrite Heq; reflexivity).
    split.
    + exists p. split; [exact Hp|]. right. exists m. split; [apply HS1, Hm|]. split; [exact Hto|].
      unfold Take. cbn zeta. fold e. change (Step (nodes b p) e) with rb. rewrite <- Hrb.
      split.
      * destruct HT0 as [HG|HG]; [left; rewrite <- Heq; exact HG | right; intro H; apply HG; intros x Hx; apply HS1; apply H; exact Hx].
      * conjuncts; intros; first [ reflexivity | tauto ].
    + unfold Same. cbn zeta. simpl. conjuncts; intros.
      * rewrite HT1. unfold upd. destruct (q =? p); [rewrite Hrb; reflexivity | apply HS0; assumption].
      * rewrite HT2. rewrite Hrb. split; intros [Hx|Hx]; [left; apply HS1, Hx | right; exact Hx | left; apply HS1, Hx | right; exact Hx].
            * rewrite HT3. rewrite ?Hrb, ?Heq. destruct e; split_cases; simpl; first [ apply HS2; assumption | split; intros [HA|HA]; [ left; apply HS2; try assumption; exact HA | right; exact HA | left; apply HS2; try assumption; exact HA | right; exact HA ] | intuition (try (apply HS2; assumption)) ].

Qed.
Definition ReachableX (sx : StateX) : Prop :=
  Reachable (fun x => x = initX) (fun x y => In y (nextX x)) sx.

Lemma reachable_exec : forall st, Reachable Init Next st -> exists sx, ReachableX sx /\ Same st (den sx).
Proof.
  intros st H. induction H as [st HI | st st' _ [sx [HR HS]] HN].
  - exists initX. split; [apply RInit; reflexivity | exact (proj2 init_ok st HI)].
  - destruct (Next_same st (den sx) st' HS HN) as [b' [HN' HS']].
    destruct (next_complete sx b' HN') as [y [Hy HSy]].
    exists y. split; [exact (RNext _ _ sx y HR Hy) | exact (Same_trans st' b' (den y) HS' HSy)].
Qed.
Theorem Consistent_same : forall a b, Same a b -> Consistent a -> Consistent b.
Proof.
  intros a b HS Ha. unfold Same in HS. destruct HS as [HS0 [HS1 HS2]]. unfold Consistent in *.
  same_transfer_prop b HS0 HS1 HS2 Ha.
Qed.
Theorem Consistent_explored : (forall sx, ReachableX sx -> ConsistentX sx = true) -> forall st, Reachable Init Next st -> Consistent st.
Proof.
  intros Hall st HR. destruct (reachable_exec st HR) as [sx [HX HS]].
  eapply Consistent_same; [exact (Same_sym st (den sx) HS)|].
  apply Consistent_ok. apply Hall. exact HX.
Qed.
Theorem OutcomeChosen_same : forall a b, Same a b -> OutcomeChosen a -> OutcomeChosen b.
Proof.
  intros a b HS Ha. unfold Same in HS. destruct HS as [HS0 [HS1 HS2]]. unfold OutcomeChosen, Chosen, ChosenIn in *.
  same_transfer_prop b HS0 HS1 HS2 Ha.
Qed.
Theorem OutcomeChosen_explored : (forall sx, ReachableX sx -> OutcomeChosenX sx = true) -> forall st, Reachable Init Next st -> OutcomeChosen st.
Proof.
  intros Hall st HR. destruct (reachable_exec st HR) as [sx [HX HS]].
  eapply OutcomeChosen_same; [exact (Same_sym st (den sx) HS)|].
  apply OutcomeChosen_ok. apply Hall. exact HX.
Qed.
Theorem Ordering_same : forall a b, Same a b -> Ordering a -> Ordering b.
Proof.
  intros a b HS Ha. unfold Same in HS. destruct HS as [HS0 [HS1 HS2]]. unfold Ordering, ChosenIn in *.
  same_transfer_prop b HS0 HS1 HS2 Ha.
Qed.
Theorem Ordering_explored : (forall sx, ReachableX sx -> OrderingX sx = true) -> forall st, Reachable Init Next st -> Ordering st.
Proof.
  intros Hall st HR. destruct (reachable_exec st HR) as [sx [HX HS]].
  eapply Ordering_same; [exact (Same_sym st (den sx) HS)|].
  apply Ordering_ok. apply Hall. exact HX.
Qed.

End Exec.
