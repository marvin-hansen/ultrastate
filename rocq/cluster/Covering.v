(* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
 *
 * Licensed under the Apache License, Version 2.0 (the "License").
 * SPDX-License-Identifier: Apache-2.0
 *)
(* What the lemmas of a covering search are proved with: that one state covers another is an order,
   a state that covers another can do what it does, and a property of the covering state holds in
   the covered one. Nothing here names a specification. *)
From Stdlib Require Import ZArith Lia List Bool.
From UltraState Require Import Ranges Majority Update Finite Sequences Tables Cluster Tactic.
From UltraStep Require Import Step.
From UltraCluster Require Import Equal.
Import ListNotations.
Open Scope Z_scope.

(* Covers_refl, after the intros and the unfolding of Covers. NErefl is NodeEq_refl at the constants. *)
Ltac covers_refl_script NErefl :=
  conjuncts; intros; first [ apply NErefl | assumption | reflexivity ].

(* Covers_trans, after the intros of the states and the unfolding of Covers: the nodes by NEtrans,
   which is NodeEq_trans at the constants, a message by the two inclusions, a history that is a set by its two
   equivalences and one that is a sequence by its two equations. *)
Ltac covers_trans_script NEtrans :=
  let H := fresh "H" in let K := fresh "K" in
  intros H K; apart H; apart K; conjuncts; intros;
  first [ match goal with
          | A : _, B : _ |- _ => solve [ eapply NEtrans; [ apply A | apply B ]; assumption ]
          end
        | solve [ auto ]
        | match goal with
          | A : _, B : _ |- _ <-> _ => solve [ eapply iff_trans; [ apply A | apply B ]; assumption ]
          end
        | congruence ].

(* Rewrites by each equation between a field of two nodes, to the right node and to the left. *)
Ltac fields_same :=
  repeat match goal with H : ?f ?a = ?f ?b |- _ => progress rewrite H in * end.
Ltac fields_back :=
  repeat match goal with H : ?f ?a = ?f ?b |- _ => progress rewrite <- H in * end.

(* The same for a field that is a function, at each point of the goal that is in its domain. *)
Ltac points_same :=
  repeat match goal with
  | H : forall x, _ -> ?f ?a x = ?f ?b x |- context [?f ?a ?i] => rewrite (H i) by dom_tac
  | H : forall x, _ -> forall y, _ -> ?f ?a x y = ?f ?b x y |- context [?f ?a ?i ?j] =>
      rewrite (H i ltac:(dom_tac) j) by dom_tac
  end.
Ltac points_back :=
  repeat match goal with
  | H : forall x, _ -> ?f ?a x = ?f ?b x |- context [?f ?b ?i] => rewrite <- (H i) by dom_tac
  | H : forall x, _ -> ?f ?a x = ?f ?b x, K : context [?f ?b ?i] |- _ => rewrite <- (H i) in K by dom_tac
  | H : forall x, _ -> forall y, _ -> ?f ?a x y = ?f ?b x y |- context [?f ?b ?i ?j] =>
      rewrite <- (H i ltac:(dom_tac) j) by dom_tac
  end.

(* Each condition of the goal that names the node n2 or the node s2 is rewritten to the same
   condition of n and s, on which the functions it reads agree. *)
Ltac conditions_same n2 n s2 s :=
  repeat match goal with
  | |- context [if ?c then _ else _] =>
      match eval pattern n2, s2 in c with
      | ?F _ _ => let c' := eval cbv beta in (F n s) in
          assert_fails (constr_eq c c');
          let E := fresh "E" in assert (E : c = c') by (ext_eq dom_tac); rewrite E; clear E
      end
  end.

(* Rewrites by the conjunct of H that applies: one history of several. *)
Ltac rewrite_conj H := first [ rewrite H by assumption | rewrite (proj1 H) by assumption | rewrite_conj (proj2 H) ].
Ltac rewrite_back_conj H :=
  first [ rewrite <- H by assumption | rewrite <- (proj1 H) by assumption | rewrite_back_conj (proj2 H) ].

(* A history of the next state as the covering state's node gives it, and as the covered one's does:
   Eh gives the histories of the next state, Hh those of the two states, e is the event, Sn and Hnp
   say that the nodes after and before the step are equal. *)
Ltac hist_same Eh Hh e Sn Hnp unfold_eq :=
  intros; rewrite_conj Eh;
  lazymatch type of Sn with
  | _ ?n2 ?n =>
      lazymatch type of Hnp with
      | _ ?s2 ?s =>
          unfold_eq; apart Sn; apart Hnp; fields_same;
          match goal with |- context [match e with _ => _ end] => destruct e | _ => idtac end;
          conditions_same n2 n s2 s
      end
  end;
  split_cases; points_same; repeat rewrite_conj Hh; first [ reflexivity | tauto ].

(* The nodes and the network of Covers, where the covering state took the step. *)
Ltac covers_step Hn Em En Sn So p :=
  [ > let q := fresh "q" in let Hq := fresh "Hq" in
      intros q Hq; rewrite En; unfold upd; destruct (q =? p); [ exact Sn | apply Hn, Hq ]
    | let m := fresh "m" in let H := fresh "H" in
      intros m H; apply Em in H; rewrite So; destruct H; auto
    | .. ].

(* Take_covers, after the intro of the constants: one node's event in the covered state, taken in
   the covering one. The covering state stands still where its node stays and it holds every message
   sent, and takes the step otherwise. SNE is Step_NodeEq and NEdec, NEsym and NEtrans are the lemmas
   of NodeEq, each at the constants; unfold_state unfolds Take and Covers in the goal and reduces the
   fields of a state that is built, unfold_eq unfolds NodeEq and what a history's term names, and
   witness gives the state built from a value for each variable. *)
Ltac take_covers_script SNE NEdec NEsym NEtrans unfold_state unfold_eq witness :=
  let st := fresh "st" in let st2 := fresh "st2" in let st' := fresh "st'" in
  let p := fresh "p" in let e := fresh "e" in let A := fresh "A" in
  let Hdec := fresh "Hdec" in let Hok := fresh "Hok" in let Hmok := fresh "Hmok" in
  let Hstill := fresh "Hstill" in let Hn := fresh "Hn" in let Hm := fresh "Hm" in
  let Hh := fresh "Hh" in let Hp := fresh "Hp" in let Ho := fresh "Ho" in
  let G := fresh "G" in let En := fresh "En" in let Em := fresh "Em" in let Eh := fresh "Eh" in
  let HS := fresh "HS" in let Sn := fresh "Sn" in let So := fresh "So" in let Hnp := fresh "Hnp" in
  let r := fresh "r" in let r2 := fresh "r2" in let Kn := fresh "Kn" in let Km := fresh "Km" in
  let Hs := fresh "Hs" in
  intros st st2 st' p e A Hdec [Hok Hmok] Hstill [Hn [Hm Hh]] Hp Ho [G [En [Em Eh]]];
  lazymatch type of (Hn p Hp) with
  | _ ?a ?b => pose proof (fun D => SNE a b e A (Hok p Hp) D (Hn p Hp)) as HS
  end;
  lazymatch type of HS with
  | _ -> ?Concl =>
      assert (Sn : Concl) by
        (apply HS; let m := fresh "m" in let Hi := fresh "Hi" in
         destruct Ho as [Ho|[m [Hi [_ ->]]]];
         [ destruct e; first [ exact Ho | solve [ destruct Ho ] ]
         | destruct m; exact (Hmok _ Hi) ])
  end;
  clear HS; destruct Sn as [Sn So];
  pose proof (Hn p Hp) as Hnp; specialize (Hstill p e Hp Ho); cbv zeta in Hstill;
  lazymatch type of So with
  | ?O ?R2 = _ ?R =>
      set (r := R) in *; set (r2 := R2) in *;
      lazymatch type of Sn with
      | _ ?n2 _ =>
          lazymatch type of Hnp with
          | _ ?s2 _ =>
              destruct (NEdec n2 s2) as [Kn|Kn];
              [ destruct (all_in_dec _ Hdec (O r2)) as [Km|Km] | ]
          end
      end
  end;
  [ (* the covering state stands still *)
    right; pose proof (Hstill Kn Km) as Hs; unfold_state; conjuncts;
    [ > let q := fresh "q" in let Hq := fresh "Hq" in let E := fresh "E" in
        intros q Hq; rewrite En; unfold upd; destruct (q =? p) eqn:E; [ | apply Hn, Hq ];
        apply Z.eqb_eq in E; subst q; eapply NEtrans; [ apply NEsym, Kn | exact Sn ]
      | let m := fresh "m" in let H := fresh "H" in
        intros m H; apply Em in H; destruct H as [H|H]; [ auto | apply Km; rewrite So; exact H ]
      | intros; rewrite_back_conj Hs; hist_same Eh Hh e Sn Hnp unfold_eq .. ]
  | (* the covering state takes the step: a message is new *)
    left; witness; split;
    [ unfold_state; fold r2; conjuncts; [ > right; exact Km | intros; first [ reflexivity | apply iff_refl ] .. ]
    | unfold_state; conjuncts; covers_step Hn Em En Sn So p; hist_same Eh Hh e Sn Hnp unfold_eq ]
  | (* the covering state takes the step: the node changes *)
    left; witness; split;
    [ unfold_state; fold r2; conjuncts; [ > left; exact Kn | intros; first [ reflexivity | apply iff_refl ] .. ]
    | unfold_state; conjuncts; covers_step Hn Em En Sn So p; hist_same Eh Hh e Sn Hnp unfold_eq ] ].

(* Next_covers, after the intro of the constants, from Take_covers at the constants, which is TC:
   an event that Next offers a node in the covered state is offered it in the covering one, which
   holds every message of the covered state. *)
Ltac next_covers_script TC :=
  let st := fresh "st" in let st2 := fresh "st2" in let st' := fresh "st'" in
  let A := fresh "A" in let Hdec := fresh "Hdec" in let Hok := fresh "Hok" in
  let Hstill := fresh "Hstill" in let Hc := fresh "Hc" in let p := fresh "p" in
  let Hp := fresh "Hp" in let e := fresh "e" in let He := fresh "He" in let HT := fresh "HT" in
  let m := fresh "m" in let Hm := fresh "Hm" in let Ht := fresh "Ht" in
  let st2' := fresh "st2'" in let H1 := fresh "H1" in let H2 := fresh "H2" in let H := fresh "H" in
  intros st st2 st' A Hdec Hok Hstill Hc [p [Hp [[e [He HT]]|[m [Hm [Ht HT]]]]]];
  [ destruct (TC st st2 st' p e A Hdec Hok Hstill Hc Hp (or_introl He) HT) as [[st2' [H1 H2]]|H];
    [ left; exists st2'; split; [ | exact H2 ]; exists p; split; [ exact Hp | ];
      left; exists e; split; assumption
    | right; exact H ]
  | apply (proj1 (proj2 Hc)) in Hm;
    lazymatch type of HT with
    | _ _ ?e _ _ =>
        destruct (TC st st2 st' p e A Hdec Hok Hstill Hc Hp
                    (or_intror (ex_intro _ m (conj Hm (conj Ht eq_refl)))) HT) as [[st2' [H1 H2]]|H]
    end;
    [ left; exists st2'; split; [ | exact H2 ]; exists p; split; [ exact Hp | ];
      right; exists m; split; [ exact Hm | ]; split; assumption
    | right; exact H ] ].

(* Still_all, after the intros of the constants, the state and its domains, for a specification in
   which a history changes only with a field of the node: the node stays, so each history does.
   unfold_eq unfolds NodeEq and what a history's term names. *)
Ltac still_script unfold_eq :=
  let Kn := fresh "Kn" in
  intros ? ? ? ? ? Kn ?;
  lazymatch type of Kn with
  | _ ?n ?s => unfold_eq; apart Kn; fields_same; conditions_same n s n s
  end;
  rewrite ?all_eqb_refl, ?Z.eqb_refl; cbn; conjuncts; intros; first [ reflexivity | tauto ].

(* Rewrites a history of the covered state to that of the covering one, in the goal and in the
   context: a set by its equivalence, a sequence by its equation. *)
Ltac histories_back :=
  repeat match goal with
  | H : forall y, ?h ?a y <-> ?h ?b y |- context [?h ?b _] => rewrite <- H
  | H : forall y, ?h ?a y <-> ?h ?b y, K : context [?h ?b _] |- _ =>
      assert_fails (constr_eq K H); rewrite <- H in K
  | H : forall q, _ -> forall y, ?h ?a q y <-> ?h ?b q y |- context [?h ?b _ _] => rewrite <- H by assumption
  | H : forall q, _ -> forall y, ?h ?a q y <-> ?h ?b q y, K : context [?h ?b _ _] |- _ =>
      assert_fails (constr_eq K H); rewrite <- H in K by assumption
  | H : ?h ?a = ?h ?b |- _ => progress rewrite <- H in *
  end.

(* <Property>_covered, after `intros C st st2 [Hn [Hm Hh]] H` and the unfolding of the property and
   of what it names: the nodes of the two states are equal at each member of the context and the
   histories hold the same, so the goal is the property of the covering state. unfold_eq unfolds
   NodeEq. *)
Ltac covered_script Hn unfold_eq :=
  intros;
  repeat match goal with Hq : Member _ ?q |- _ => add_once (Hn q Hq) end;
  unfold_eq; repeat match goal with H : _ /\ _ |- _ => destruct H end;
  fields_back; points_back; histories_back; solve [ eauto ].
