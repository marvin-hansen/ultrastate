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
  ((nonce a =? nonce b) &&
    ((view a =? view b) &&
      (Status_eqb (status a) (status b) &&
        (list_eqb Z.eqb (log a) (log b) &&
          ((commit a =? commit b) &&
            ((lastNormal a =? lastNormal b) &&
              (forallb (fun x => acked a x =? acked b x) (members N) &&
                (forallb (fun x => Bool.eqb (svcFrom a x) (svcFrom b x)) (members N) &&
                  (forallb (fun x => Bool.eqb (dvcFrom a x) (dvcFrom b x)) (members N) &&
                    (list_eqb Z.eqb (dvcLog a) (dvcLog b) &&
                      ((dvcNormal a =? dvcNormal b) &&
                        ((dvcCommit a =? dvcCommit b) &&
                          (forallb (fun x => Bool.eqb (recFrom a x) (recFrom b x)) (members N) &&
                            ((recView a =? recView b) &&
                              (list_eqb Z.eqb (recLog a) (recLog b) && (recCommit a =? recCommit b)))))))))))))))).
Definition Message_eqb (a b : Message) : bool :=
  match a, b with
  | Prepare a1 a2 a3 a4 a5, Prepare b1 b2 b3 b4 b5 =>
    (a1 =? b1) && ((a2 =? b2) && ((a3 =? b3) && ((a4 =? b4) && (a5 =? b5))))
  | PrepareOk a1 a2 a3 a4, PrepareOk b1 b2 b3 b4 => (a1 =? b1) && ((a2 =? b2) && ((a3 =? b3) && (a4 =? b4)))
  | Commit a1 a2 a3, Commit b1 b2 b3 => (a1 =? b1) && ((a2 =? b2) && (a3 =? b3))
  | StartViewChange a1 a2 a3, StartViewChange b1 b2 b3 => (a1 =? b1) && ((a2 =? b2) && (a3 =? b3))
  | DoViewChange a1 a2 a3 a4 a5 a6, DoViewChange b1 b2 b3 b4 b5 b6 =>
    (a1 =? b1) && ((a2 =? b2) && (list_eqb Z.eqb a3 b3 && ((a4 =? b4) && ((a5 =? b5) && (a6 =? b6)))))
  | StartView a1 a2 a3 a4, StartView b1 b2 b3 b4 =>
    (a1 =? b1) && ((a2 =? b2) && (list_eqb Z.eqb a3 b3 && (a4 =? b4)))
  | Recovery a1 a2 a3, Recovery b1 b2 b3 => (a1 =? b1) && ((a2 =? b2) && (a3 =? b3))
  | RecoveryResponse a1 a2 a3 a4 a5 a6, RecoveryResponse b1 b2 b3 b4 b5 b6 =>
    (a1 =? b1) && ((a2 =? b2) && ((a3 =? b3) && (list_eqb Z.eqb a4 b4 && ((a5 =? b5) && (a6 =? b6)))))
  | _, _ => false
  end.

Lemma Status_eqb_ok : forall a b, decides (a = b) (Status_eqb a b).
Proof. decide_constructors. Qed.
Lemma Commitment_eqb_ok : forall a b, decides (a = b) (Commitment_eqb a b).
Proof. unfold Commitment_eqb. decide_fields ltac:(first [ apply Status_eqb_ok | apply d_pair | apply d_list ]). Qed.
Lemma NodeEq_ok : forall a b, decides (NodeEq a b) (Node_eqb a b).
Proof. intros. unfold NodeEq, Node_eqb. decide_by ltac:(first [ apply Status_eqb_ok | apply Commitment_eqb_ok | apply d_pair | apply d_list ]). Qed.
Lemma Message_eqb_ok : forall a b, decides (a = b) (Message_eqb a b).
Proof. decide_fields ltac:(first [ apply Status_eqb_ok | apply Commitment_eqb_ok | apply d_pair | apply d_list ]). Qed.
Ltac equal := first [ apply Status_eqb_ok | apply Commitment_eqb_ok | apply Message_eqb_ok | apply d_pair | apply d_list ].

(* A state whose sets are lists, and the state of the specification it stands for. *)
Record StateX := mkStateX { nodesX : Z -> Node; netX : list Message; committedX : list Commitment }.
Definition den (sx : StateX) : State :=
  mkState (nodesX sx) (fun y => In y (netX sx)) (committedX sx).
(* The same state: the same values and the same elements in each set. *)
Definition Same (a b : State) : Prop :=
  (forall q, Replica q -> nodes a q = nodes b q) /\
  (forall y, net a y <-> net b y) /\
  (committed a = committed b).

Definition local_events : list Event :=
  flat_map (fun a1 => [ClientRequest a1]) (zr 0 MaxOp) ++
  [Timeout] ++
  [SendCommit] ++
  [SendDoViewChange] ++
  [Crash].

Definition initX : StateX := mkStateX (fun q => InitNode q) [] [].
Definition takeX (p : Z) (e : Event) (sx : StateX) : list StateX :=
  let r := Step (nodesX sx p) e in
  if negb (Node_eqb (node r) (nodesX sx p)) ||
     negb (forallb (fun m => existsb (Message_eqb m) (netX sx)) (out r))
  then [mkStateX (upd (nodesX sx) p (node r)) (netX sx ++ out r)
          (committedX sx ++ NewlyCommitted (node r) (committedX sx))]
  else [].
Definition nextX (sx : StateX) : list StateX :=
  successors N local_events of_message to_of netX takeX sx.

(* The domain of each variable of StateX, unfolded in State order. *)
Definition StateXOK (sx : StateX) : Prop :=
  (forall q, Replica q -> NodeOK (nodesX sx q)) /\
  (forall x, In x (netX sx) -> MessageOK x) /\
  (len (committedX sx) <= MaxLog /\ (forall x, In x (committedX sx) -> CommitmentOK x)).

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
Definition CommitInLogX (sx : StateX) : bool :=
  forallb (fun i => commit (nodesX sx i) <=? len (log (nodesX sx i))) (members N).
Theorem CommitInLog_ok : forall sx, decides (CommitInLog (den sx)) (CommitInLogX sx).
Proof. intros. unfold CommitInLog, CommitInLogX. cbn [nodes net committed den]. decide_by ltac:(first [ equal ]). Qed.
Definition CommittedAgreeX (sx : StateX) : bool :=
  forallb
    (fun i =>
        forallb
          (fun j =>
              forallb
                (fun n =>
                    negb
                      ((n <=? Min (commit (nodesX sx i)) (len (log (nodesX sx i)))) &&
                        (n <=? Min (commit (nodesX sx j)) (len (log (nodesX sx j))))) ||
                    (elt 0 (log (nodesX sx i)) n =? elt 0 (log (nodesX sx j)) n)) (zr 1 MaxLog)) (members N))
    (members N).
Theorem CommittedAgree_ok : forall sx, decides (CommittedAgree (den sx)) (CommittedAgreeX sx).
Proof. intros. unfold CommittedAgree, CommittedAgreeX. cbn [nodes net committed den]. decide_by ltac:(first [ apply CommitInLog_ok | equal ]). Qed.
Definition CommittedKeptX (sx : StateX) : bool :=
  forallb
    (fun i =>
        forallb
          (fun n =>
              negb (n <=? Min (commit (nodesX sx i)) (len (log (nodesX sx i)))) ||
              (elt 0 (log (nodesX sx i)) n =? op (elt (mkCommitment 0 0) (committedX sx) n)))
          (zr 1 (len (committedX sx)))) (members N).
Theorem CommittedKept_ok : forall sx, decides (CommittedKept (den sx)) (CommittedKeptX sx).
Proof. intros. unfold CommittedKept, CommittedKeptX. cbn [nodes net committed den]. decide_by ltac:(first [ apply CommitInLog_ok | apply CommittedAgree_ok | equal ]). Qed.
Definition CommittedSurvivesX (sx : StateX) : bool :=
  forallb
    (fun i =>
        forallb
          (fun n =>
              negb
                (Status_eqb (status (nodesX sx i)) Normal &&
                  (Commitment_view (elt (mkCommitment 0 0) (committedX sx) n) <? view (nodesX sx i))) ||
              (n <=? len (log (nodesX sx i))) &&
              (elt 0 (log (nodesX sx i)) n =? op (elt (mkCommitment 0 0) (committedX sx) n)))
          (zr 1 (len (committedX sx)))) (members N).
Theorem CommittedSurvives_ok : forall sx, decides (CommittedSurvives (den sx)) (CommittedSurvivesX sx).
Proof. intros. unfold CommittedSurvives, CommittedSurvivesX. cbn [nodes net committed den]. decide_by ltac:(first [ apply CommitInLog_ok | apply CommittedAgree_ok | apply CommittedKept_ok | equal ]). Qed.
Definition AssumptionsX : bool :=
  (0 <=? N) &&
  ((N mod 2 =? 1) &&
    ((0 <=? MaxView) &&
      ((0 <=? MaxLog) && ((0 <=? MaxOp) && ((0 <=? MaxNonce) && (Bool.eqb DiskView true && Bool.eqb Buggy false)))))).
Theorem Assumptions_ok : decides Assumptions AssumptionsX.
Proof. unfold Assumptions, AssumptionsX. decide_by equal. Qed.

(* Same states behave alike, and exploration covers Reachable. *)
Lemma Same_refl : forall a, Same a a.
Proof. intros a. unfold Same. conjuncts; intros; first [ reflexivity | tauto ]. Qed.
Lemma Same_sym : forall a b, Same a b -> Same b a.
Proof. intros a b H. unfold Same in *. destruct H as [H0 [H1 H2]]. conjuncts; intros; first [ symmetry; solve [ auto ] | match goal with K : _ |- _ => symmetry; eapply K; eassumption end | match goal with K : _ |- _ => apply iff_sym; eapply K; eassumption end ]. Qed.
Lemma Same_trans : forall a b c, Same a b -> Same b c -> Same a c.
Proof. intros a b c H1 H2. unfold Same in *. destruct H1 as [A0 [A1 A2]]. destruct H2 as [B0 [B1 B2]]. conjuncts; intros; first [ reflexivity | first [ etransitivity; [ eapply A0; eauto | eapply B0; eauto ] | etransitivity; [ apply A1 | apply B1 ] | etransitivity; [ exact A2 | exact B2 ] ] ]. Qed.

Local Ltac same_rewrite_b b HS0 HS1 HS2 :=
  repeat match goal with
  | |- context [nodes b ?i0] => rewrite <- (HS0 i0 ltac:(assumption))
  | H : context [nodes b ?i0] |- _ => tryif (first [ constr_eq H HS0 | constr_eq H HS1 | constr_eq H HS2 ]) then fail else rewrite <- (HS0 i0 ltac:(assumption)) in H
  | |- context [net b ?y] => rewrite <- (HS1 y)
  | H : context [net b ?y] |- _ => tryif (first [ constr_eq H HS0 | constr_eq H HS1 | constr_eq H HS2 ]) then fail else rewrite <- (HS1 y) in H
  | |- context [committed b] => rewrite <- HS2
  | H : context [committed b] |- _ => tryif (first [ constr_eq H HS0 | constr_eq H HS1 | constr_eq H HS2 ]) then fail else rewrite <- HS2 in H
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
  (committed b ++ NewlyCommitted (node rb) (committed b))).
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
            * rewrite HT3. rewrite ?Hrb, HS2. reflexivity.

  - set (e := of_message m). set (rb := Step (nodes b p) e).
    exists (mkState (upd (nodes b) p (node rb)) (fun m => net b m \/ In m (out rb))
  (committed b ++ NewlyCommitted (node rb) (committed b))).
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
            * rewrite HT3. rewrite ?Hrb, HS2. reflexivity.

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
Theorem CommitInLog_same : forall a b, Same a b -> CommitInLog a -> CommitInLog b.
Proof.
  intros a b HS Ha. unfold Same in HS. destruct HS as [HS0 [HS1 HS2]]. unfold CommitInLog in *.
  same_transfer_prop b HS0 HS1 HS2 Ha.
Qed.
Theorem CommitInLog_explored : (forall sx, ReachableX sx -> CommitInLogX sx = true) -> forall st, Reachable Init Next st -> CommitInLog st.
Proof.
  intros Hall st HR. destruct (reachable_exec st HR) as [sx [HX HS]].
  eapply CommitInLog_same; [exact (Same_sym st (den sx) HS)|].
  apply CommitInLog_ok. apply Hall. exact HX.
Qed.
Theorem CommittedAgree_same : forall a b, Same a b -> CommittedAgree a -> CommittedAgree b.
Proof.
  intros a b HS Ha. unfold Same in HS. destruct HS as [HS0 [HS1 HS2]]. unfold CommittedAgree in *.
  same_transfer_prop b HS0 HS1 HS2 Ha.
Qed.
Theorem CommittedAgree_explored : (forall sx, ReachableX sx -> CommittedAgreeX sx = true) -> forall st, Reachable Init Next st -> CommittedAgree st.
Proof.
  intros Hall st HR. destruct (reachable_exec st HR) as [sx [HX HS]].
  eapply CommittedAgree_same; [exact (Same_sym st (den sx) HS)|].
  apply CommittedAgree_ok. apply Hall. exact HX.
Qed.
Theorem CommittedKept_same : forall a b, Same a b -> CommittedKept a -> CommittedKept b.
Proof.
  intros a b HS Ha. unfold Same in HS. destruct HS as [HS0 [HS1 HS2]]. unfold CommittedKept in *.
  same_transfer_prop b HS0 HS1 HS2 Ha.
Qed.
Theorem CommittedKept_explored : (forall sx, ReachableX sx -> CommittedKeptX sx = true) -> forall st, Reachable Init Next st -> CommittedKept st.
Proof.
  intros Hall st HR. destruct (reachable_exec st HR) as [sx [HX HS]].
  eapply CommittedKept_same; [exact (Same_sym st (den sx) HS)|].
  apply CommittedKept_ok. apply Hall. exact HX.
Qed.
Theorem CommittedSurvives_same : forall a b, Same a b -> CommittedSurvives a -> CommittedSurvives b.
Proof.
  intros a b HS Ha. unfold Same in HS. destruct HS as [HS0 [HS1 HS2]]. unfold CommittedSurvives in *.
  same_transfer_prop b HS0 HS1 HS2 Ha.
Qed.
Theorem CommittedSurvives_explored : (forall sx, ReachableX sx -> CommittedSurvivesX sx = true) -> forall st, Reachable Init Next st -> CommittedSurvives st.
Proof.
  intros Hall st HR. destruct (reachable_exec st HR) as [sx [HX HS]].
  eapply CommittedSurvives_same; [exact (Same_sym st (den sx) HS)|].
  apply CommittedSurvives_ok. apply Hall. exact HX.
Qed.

End Exec.
