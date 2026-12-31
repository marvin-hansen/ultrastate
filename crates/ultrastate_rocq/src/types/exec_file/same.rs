// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! `Same` equivalence lemmas, `Next_same`, `ReachableX`, and `reachable_exec`.

use super::same_properties;
use crate::RocqError;
use crate::types::doc::Doc;
use crate::types::ir::{Term, Ty};
use crate::types::printer::{Piece, Printer, applied, level};
use crate::types::reader::Value;
use crate::types::spec_file::fill;
use crate::types::translation::{Cluster, Translation, Variable};

/// Emits the `Same`-preservation lemmas, `Next_same`, `ReachableX`, `reachable_exec`, and
/// `<Property>_same` / `<Property>_explored` for every property whose state-function lookups
/// index only by bound variables.
pub(super) fn text(translation: &Translation) -> Result<String, RocqError> {
    let mut out = "(* Same states behave alike, and exploration covers Reachable. *)\n".to_owned();
    out.push_str(&same_equiv(translation));
    if translation.cluster.is_some() {
        out.push_str(&same_transfer_ltac(translation));
    }
    out.push_str(&match &translation.cluster {
        Some(cluster) => next_same_cluster(translation, cluster)?,
        None => SINGLE_NEXT_SAME.to_owned(),
    });
    out.push_str(REACHABLE_EXEC);
    out.push_str(&same_properties::text(translation));
    Ok(out)
}

const SINGLE_NEXT_SAME: &str = r"Theorem Next_same : forall a b a', Same a b -> Next a a' -> exists b', Next b b' /\ Same a' b'.
Proof.
  intros a b a' HS [e [He HT]]. exists a'. split; [exists e; split; [exact He|] | exact (Same_refl a')].
  unfold Take in *. unfold Same in HS. rewrite <- HS. exact HT.
Qed.
";

const REACHABLE_EXEC: &str = r"Definition ReachableX (sx : StateX) : Prop :=
  Reachable (fun x => x = initX) (fun x y => In y (nextX x)) sx.

Lemma reachable_exec : forall st, Reachable Init Next st -> exists sx, ReachableX sx /\ Same st (den sx).
Proof.
  intros st H. induction H as [st HI | st st' _ [sx [HR HS]] HN].
  - exists initX. split; [apply RInit; reflexivity | exact (proj2 init_ok st HI)].
  - destruct (Next_same st (den sx) st' HS HN) as [b' [HN' HS']].
    destruct (next_complete sx b' HN') as [y [Hy HSy]].
    exists y. split; [exact (RNext _ _ sx y HR Hy) | exact (Same_trans st' b' (den y) HS' HSy)].
Qed.
";

/// `Same_refl`, `Same_sym`, and `Same_trans`.
fn same_equiv(translation: &Translation) -> String {
    if translation.cluster.is_none() {
        return "Lemma Same_refl : forall a, Same a a.\n\
                Proof. intros a. unfold Same. reflexivity. Qed.\n\
                Lemma Same_sym : forall a b, Same a b -> Same b a.\n\
                Proof. intros a b H. unfold Same in *. symmetry. exact H. Qed.\n\
                Lemma Same_trans : forall a b c, Same a b -> Same b c -> Same a c.\n\
                Proof. intros a b c H1 H2. unfold Same in *. etransitivity; eassumption. Qed.\n\n"
            .to_owned();
    }
    let count = translation.variables.len();
    let names: Vec<String> = (0..count).map(|n| format!("H{n}")).collect();
    let left_names: Vec<String> = (0..count).map(|n| format!("A{n}")).collect();
    let right_names: Vec<String> = (0..count).map(|n| format!("B{n}")).collect();
    format!(
        "Lemma Same_refl : forall a, Same a a.\n\
         Proof. intros a. unfold Same. conjuncts; intros; first [ reflexivity | tauto ]. Qed.\n\
         Lemma Same_sym : forall a b, Same a b -> Same b a.\n\
         Proof. intros a b H. unfold Same in *. {} conjuncts; intros; \
         first [ symmetry; solve [ auto ] | \
           match goal with K : _ |- _ => symmetry; eapply K; eassumption end | \
           match goal with K : _ |- _ => apply iff_sym; eapply K; eassumption end ]. Qed.\n\
         Lemma Same_trans : forall a b c, Same a b -> Same b c -> Same a c.\n\
         Proof. intros a b c H1 H2. unfold Same in *. {} {} conjuncts; intros; \
         first [ reflexivity | {} ]. Qed.\n\n",
        split_named("H", &names),
        split_named("H1", &left_names),
        split_named("H2", &right_names),
        trans_arms(&translation.variables, &left_names, &right_names),
    )
}

pub(super) fn split_named(hyp: &str, names: &[String]) -> String {
    if names.len() <= 1 {
        return String::new();
    }
    let last = names.len() - 1;
    let mut pat = String::new();
    for (at, name) in names.iter().enumerate() {
        if at == last {
            pat.push_str(name);
        } else {
            pat.push('[');
            pat.push_str(name);
            pat.push(' ');
        }
    }
    for _ in 0..last {
        pat.push(']');
    }
    format!("destruct {hyp} as {pat}.")
}

fn same_transfer_ltac(translation: &Translation) -> String {
    let hs: Vec<String> = (0..translation.variables.len())
        .map(|n| format!("HS{n}"))
        .collect();
    let params = hs.join(" ");
    let skip_checks: String = hs
        .iter()
        .map(|h| format!("constr_eq H {h}"))
        .collect::<Vec<_>>()
        .join(" | ");
    let mut arms = String::new();
    for (variable, h) in translation.variables.iter().zip(&hs) {
        let var = &variable.name;
        let (pat_args, call_args) = index_patterns(variable.indices.len());
        if matches!(variable.held, Ty::SetOf(_)) {
            arms.push_str(&format!(
                "  | |- context [{var} b{pat_args} ?y] => rewrite <- ({h}{call_args} y)\n\
                 \x20 | H : context [{var} b{pat_args} ?y] |- _ => \
                 tryif (first [ {skip_checks} ]) then fail else rewrite <- ({h}{call_args} y) in H\n"
            ));
        } else if variable.indices.is_empty() {
            arms.push_str(&format!(
                "  | |- context [{var} b] => rewrite <- {h}\n\
                 \x20 | H : context [{var} b] |- _ => \
                 tryif (first [ {skip_checks} ]) then fail else rewrite <- {h} in H\n"
            ));
        } else {
            arms.push_str(&format!(
                "  | |- context [{var} b{pat_args}] => rewrite <- ({h}{call_args})\n\
                 \x20 | H : context [{var} b{pat_args}] |- _ => \
                 tryif (first [ {skip_checks} ]) then fail else rewrite <- ({h}{call_args}) in H\n"
            ));
        }
    }
    format!(
        "Local Ltac same_rewrite_b b {params} :=\n  repeat match goal with\n{arms}  end.\n\n\
         Local Ltac same_transfer_prop b {params} Ha :=\n  \
         lazymatch goal with\n  \
         | |- ~ _ =>\n    \
           let h := fresh in intro h; apply Ha; same_transfer_prop b {params} h\n  \
         | |- ?A -> ?B =>\n    \
           let h := fresh in intro h;\n    \
           lazymatch type of Ha with\n    \
           | ?A' -> _ =>\n      \
             let ha := fresh in\n      \
             assert (ha : A') by (same_transfer_prop b {params} h);\n      \
             specialize (Ha ha); clear ha;\n      \
             same_transfer_prop b {params} Ha\n    \
           | _ => same_rewrite_b b {params}; first [ exact Ha | tauto | congruence ]\n    \
           end\n  \
         | |- forall _, _ =>\n    \
           let x := fresh in intro x;\n    \
           specialize (Ha x);\n    \
           same_transfer_prop b {params} Ha\n  \
         | |- _ /\\ _ =>\n    \
           let h1 := fresh in let h2 := fresh in\n    \
           destruct Ha as [h1 h2];\n    \
           split; [ same_transfer_prop b {params} h1 | same_transfer_prop b {params} h2 ]\n  \
         | |- _ \\/ _ =>\n    \
           let h1 := fresh in\n    \
           destruct Ha as [h1 | h1]; \
           [ left; same_transfer_prop b {params} h1 | right; same_transfer_prop b {params} h1 ]\n  \
         | |- exists _, _ =>\n    \
           let x := fresh in let h1 := fresh in\n    \
           destruct Ha as [x h1];\n    \
           exists x;\n    \
           same_transfer_prop b {params} h1\n  \
         | _ =>\n    \
           same_rewrite_b b {params}; first [ exact Ha | tauto | congruence ]\n  \
         end.\n\n"
    )
}

fn index_patterns(len: usize) -> (String, String) {
    let mut pat_args = String::new();
    let mut call_args = String::new();
    for n in 0..len {
        pat_args.push_str(&format!(" ?i{n}"));
        call_args.push_str(&format!(" i{n} ltac:(assumption)"));
    }
    (pat_args, call_args)
}

fn trans_arms(variables: &[Variable], left: &[String], right: &[String]) -> String {
    let arms: Vec<String> = variables
        .iter()
        .zip(left)
        .zip(right)
        .map(|((variable, a), b)| {
            if variable.indices.is_empty() && !matches!(variable.held, Ty::SetOf(_)) {
                format!("etransitivity; [ exact {a} | exact {b} ]")
            } else if variable.indices.is_empty() {
                format!("etransitivity; [ apply {a} | apply {b} ]")
            } else {
                format!("etransitivity; [ eapply {a}; eauto | eapply {b}; eauto ]")
            }
        })
        .collect();
    format!("first [ {} ]", arms.join(" | "))
}

/// `Next_same` for a cluster, constructing `b'` explicitly on `b`.
fn next_same_cluster(translation: &Translation, cluster: &Cluster) -> Result<String, RocqError> {
    let prop_printer = Printer::for_state(&translation.schema, &translation.types(), "b");
    let (nodes, net) = (&translation.nodes, &cluster.net);
    let fields: Vec<Piece> = translation
        .variables
        .iter()
        .map(|variable| {
            if variable.name == *nodes {
                Piece {
                    doc: Doc::text(&format!("upd ({nodes} b) p (node rb)")),
                    level: level::APPLICATION,
                }
            } else if variable.name == *net {
                Piece {
                    doc: Doc::text(&format!("(fun m => {net} b m \\/ In m (out rb))")),
                    level: level::ATOM,
                }
            } else if let Some(value) = &variable.update {
                history_on_b(variable, value, &prop_printer)
            } else {
                Piece::atom("REFUSED")
            }
        })
        .collect();
    let state = applied(Doc::text("mkState"), fields).doc.render(0, 0);
    let count = translation.variables.len();
    let names_ab: Vec<String> = (0..count).map(|n| format!("HS{n}")).collect();
    let h_nodes = translation
        .variables
        .iter()
        .position(|v| v.name == *nodes)
        .map_or("HS0".to_owned(), |i| names_ab[i].clone());
    let h_net = translation
        .variables
        .iter()
        .position(|v| v.name == *net)
        .map_or("HS1".to_owned(), |i| names_ab[i].clone());
    let take_vars: Vec<String> = (0..=count).map(|n| format!("HT{n}")).collect();
    let hist = history_same_script(translation, &names_ab, &take_vars);
    let text = fill(
        CLUSTER_NEXT_SAME,
        &[
            ("NODES", nodes),
            ("NET", net),
            ("STATE_B", &state),
            ("SPLIT_HS", &split_named("HS", &names_ab)),
            ("SPLIT_HT", &split_named("HT", &take_vars)),
            ("HNODES_AB", &h_nodes),
            ("HNET_AB", &h_net),
            ("HIST_SAME", &hist),
        ],
    );
    prop_printer.finish()?;
    Ok(text)
}

fn history_on_b(variable: &Variable, value: &Value, printer: &Printer<'_>) -> Piece {
    let renamed = match value {
        Value::Term(term, ty) => Value::Term(rename_r(term), ty.clone()),
        Value::Set(set) => Value::Set(set.map(&mut rename_r)),
    };
    let piece = match renamed {
        Value::Term(term, _) => printer.program(&term),
        Value::Set(set) => {
            let x = "x";
            let body = printer.member(&Term::name(x), &set).at(level::OPEN);
            let mut binders = variable.indices.clone();
            binders.push(x.to_owned());
            return Piece::new(
                level::OPEN,
                vec![
                    Doc::text(&format!("fun {} =>", binders.join(" "))),
                    Doc::indent(vec![Doc::Break, body]),
                ],
            );
        }
    };
    if variable.indices.is_empty() {
        return piece;
    }
    Piece::new(
        level::OPEN,
        vec![
            Doc::text(&format!("fun {} =>", variable.indices.join(" "))),
            Doc::indent(vec![Doc::Break, piece.at(level::OPEN)]),
        ],
    )
}

fn rename_r(term: &Term) -> Term {
    if matches!(term, Term::Name(name) if name == "r") {
        return Term::name("rb");
    }
    term.map(&mut rename_r)
}

const CLUSTER_NEXT_SAME: &str = r"Theorem Next_same : forall a b a', Same a b -> Next a a' -> exists b', Next b b' /\ Same a' b'.
Proof.
  intros a b a' HS [p [Hp [[e [He HT]]|[m [Hm [Hto HT]]]]]].
  - set (rb := Step (NODES b p) e).
    exists (STATE_B).
    unfold Same in HS. SPLIT_HS
    unfold Take in HT. cbn zeta in HT. SPLIT_HT
    assert (Heq : NODES a p = NODES b p) by (apply HNODES_AB; exact Hp).
    assert (Hrb : Step (NODES a p) e = rb) by (unfold rb; rewrite Heq; reflexivity).
    split.
    + exists p. split; [exact Hp|]. left. exists e. split; [exact He|].
      unfold Take. cbn zeta. change (Step (NODES b p) e) with rb. rewrite <- Hrb.
      split.
      * destruct HT0 as [HG|HG]; [left; rewrite <- Heq; exact HG | right; intro H; apply HG; intros x Hx; apply HNET_AB; apply H; exact Hx].
      * conjuncts; intros; first [ reflexivity | tauto ].
    + unfold Same. cbn zeta. simpl. conjuncts; intros.
      * rewrite HT1. unfold upd. destruct (q =? p); [rewrite Hrb; reflexivity | apply HNODES_AB; assumption].
      * rewrite HT2. rewrite Hrb. split; intros [Hx|Hx]; [left; apply HNET_AB, Hx | right; exact Hx | left; apply HNET_AB, Hx | right; exact Hx].
      HIST_SAME
  - set (e := of_message m). set (rb := Step (NODES b p) e).
    exists (STATE_B).
    unfold Same in HS. SPLIT_HS
    unfold Take in HT. cbn zeta in HT. fold e in HT. SPLIT_HT
    assert (Heq : NODES a p = NODES b p) by (apply HNODES_AB; exact Hp).
    assert (Hrb : Step (NODES a p) e = rb) by (unfold rb; rewrite Heq; reflexivity).
    split.
    + exists p. split; [exact Hp|]. right. exists m. split; [apply HNET_AB, Hm|]. split; [exact Hto|].
      unfold Take. cbn zeta. fold e. change (Step (NODES b p) e) with rb. rewrite <- Hrb.
      split.
      * destruct HT0 as [HG|HG]; [left; rewrite <- Heq; exact HG | right; intro H; apply HG; intros x Hx; apply HNET_AB; apply H; exact Hx].
      * conjuncts; intros; first [ reflexivity | tauto ].
    + unfold Same. cbn zeta. simpl. conjuncts; intros.
      * rewrite HT1. unfold upd. destruct (q =? p); [rewrite Hrb; reflexivity | apply HNODES_AB; assumption].
      * rewrite HT2. rewrite Hrb. split; intros [Hx|Hx]; [left; apply HNET_AB, Hx | right; exact Hx | left; apply HNET_AB, Hx | right; exact Hx].
      HIST_SAME
Qed.
";

fn history_same_script(
    translation: &Translation,
    names_ab: &[String],
    take_vars: &[String],
) -> String {
    let mut lines = String::new();
    // `Take` emits `[guard, nodes, net, ...history]` regardless of `State` field order.
    let mut take_pos = 3;
    for (idx, variable) in translation.variables.iter().enumerate() {
        if variable.update.is_none() {
            continue;
        }
        let h_ab = &names_ab[idx];
        let h_t = &take_vars[take_pos];
        take_pos += 1;
        if matches!(variable.held, Ty::SetOf(_)) {
            lines.push_str(&format!(
                "      * rewrite {h_t}. rewrite ?Hrb, ?Heq. destruct e; split_cases; simpl; \
                 first [ apply {h_ab}; assumption | \
                   split; intros [HA|HA]; \
                   [ left; apply {h_ab}; try assumption; exact HA | right; exact HA | \
                     left; apply {h_ab}; try assumption; exact HA | right; exact HA ] | \
                   intuition (try (apply {h_ab}; assumption)) ].\n"
            ));
        } else {
            lines.push_str(&format!(
                "      * rewrite {h_t}. rewrite ?Hrb, {h_ab}. reflexivity.\n"
            ));
        }
    }
    lines
}
