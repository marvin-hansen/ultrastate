// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Optional `stillX` and `stillX_ok` when `rocq/core.txt` declares `still computed`.

use crate::RocqError;
use crate::types::ir::{Set, Term, Ty};
use crate::types::printer::{Printer, level};
use crate::types::reader::Value;
use crate::types::spec_file::fill;
use crate::types::translation::{Translation, Variable};

/// Emits `still_at`, `stillX`, and `stillX_ok` when `translation.still_computed` is true.
///
/// # Errors
/// Returns a [`RocqError`] for a single machine or a history variable whose update cannot be
/// decided.
pub(super) fn text(translation: &Translation, printer: &Printer<'_>) -> Result<String, RocqError> {
    if !translation.still_computed {
        return Ok(String::new());
    }
    let Some(cluster) = &translation.cluster else {
        return Err(RocqError::new(
            "`still computed` is refused on a single machine",
            None,
        ));
    };
    let mut checks = Vec::new();
    let mut conjuncts = Vec::new();
    for variable in translation.history() {
        let Some(update) = &variable.update else {
            continue;
        };
        let (check, prop) = history_check(translation, variable, update, printer)?;
        checks.push(check);
        conjuncts.push(prop);
    }
    let checks_text = if checks.is_empty() {
        "true".to_owned()
    } else {
        checks.join(" && ")
    };
    let props_text = if conjuncts.is_empty() {
        "True".to_owned()
    } else {
        conjuncts.join(" /\\ ")
    };
    let count = node_count(cluster, printer)?;
    let text = fill(
        TEMPLATE,
        &[
            ("NODES", &translation.nodes),
            ("NET", &cluster.net),
            ("COUNT", &count),
            ("CHECKS", &checks_text),
            ("PROPS", &props_text),
        ],
    );
    Ok(text)
}

fn node_count(
    cluster: &crate::types::translation::Cluster,
    printer: &Printer<'_>,
) -> Result<String, RocqError> {
    match &cluster.node_ids {
        Set::Members(_, k) => Ok(printer.program(k).at(level::ARGUMENT).render(0, 0)),
        Set::Range(..)
        | Set::Nat
        | Set::Int
        | Set::Booleans
        | Set::Enum(_)
        | Set::Values(..)
        | Set::Union(..)
        | Set::Intersection(..)
        | Set::Minus(..)
        | Set::Filter(..)
        | Set::Image(..)
        | Set::Data(..)
        | Set::State(..)
        | Set::Subsets(_)
        | Set::Product(_)
        | Set::Record(_)
        | Set::Cases(..)
        | Set::Functions(..)
        | Set::Sequences(..)
        | Set::Elements(..)
        | Set::If(..)
        | Set::Match(..)
        | Set::Defined(..) => Err(RocqError::new(
            "`still computed` requires nodes whose identities are 0..(k - 1)",
            None,
        )),
    }
}

/// Returns `(bool_expr, domain_bounded_take_prop)` for one history variable.
fn history_check(
    translation: &Translation,
    variable: &Variable,
    update: &Value,
    printer: &Printer<'_>,
) -> Result<(String, String), RocqError> {
    if printer.schema.has_function(&variable.held) {
        let what = format!(
            "the history variable {}, whose update `still computed` cannot decide",
            variable.name
        );
        return Err(RocqError::new(&what, None));
    }
    let prop_printer = Printer::for_state(&translation.schema, &translation.types(), "(den sx)");
    let idx_args: String = variable.indices.iter().map(|i| format!(" {i}")).collect();
    let old_expr = format!("{}X sx{idx_args}", variable.name);
    let (mut check, mut prop) = match (update, &variable.held) {
        (Value::Set(set), Ty::SetOf(elem)) => {
            let new_x = printer.elements(set).at(level::OPEN).render(0, 0);
            let eq = printer.equality(elem).at(level::ARGUMENT).render(0, 0);
            let bool_eq = format!(
                "(let new_ := {new_x} in \
                 forallb (fun y => existsb ({eq} y) ({old_expr})) new_ && \
                 forallb (fun y => existsb ({eq} y) new_) ({old_expr}))"
            );
            let rhs = prop_printer
                .member(&Term::name("x"), set)
                .at(level::OPEN)
                .render(0, 0);
            let prop_eq = format!(
                "forall x, {} (den sx){idx_args} x <-> ({rhs})",
                variable.name
            );
            (bool_eq, prop_eq)
        }
        (Value::Set(_), _) | (Value::Term(..), Ty::SetOf(_)) => {
            let what = format!(
                "the history variable {}, whose update `still computed` cannot decide",
                variable.name
            );
            return Err(RocqError::new(&what, None));
        }
        (Value::Term(term, _), ty) => {
            let new_x = printer.program(term).at(level::OPEN).render(0, 0);
            let new_p = prop_printer.program(term).at(level::OPEN).render(0, 0);
            let eq = printer.equality(ty).at(level::ARGUMENT).render(0, 0);
            let bool_eq = format!("{eq} ({old_expr}) ({new_x})");
            let prop_eq = format!("{} (den sx){idx_args} = {new_p}", variable.name);
            (bool_eq, prop_eq)
        }
    };
    for (index, domain) in variable.indices.iter().zip(&variable.domains).rev() {
        let listed = printer.listed(domain, index);
        if !listed.conditions.is_empty() {
            let what = format!(
                "the history variable {}, whose index domain `still computed` cannot decide",
                variable.name
            );
            return Err(RocqError::new(&what, None));
        }
        let list = listed.list.at(level::ARGUMENT).render(0, 0);
        check = format!("forallb (fun {index} => {check}) {list}");
        let dom = prop_printer
            .member(&Term::name(index), domain)
            .at(level::IMPLIES - 1)
            .render(0, 0);
        prop = format!("forall {index}, {dom} -> {prop}");
    }
    prop_printer.finish()?;
    Ok((check, prop))
}

const TEMPLATE: &str = r"(* Decides whether every offered event that leaves the node and network unchanged keeps every history. *)
Definition still_at (p : Z) (e : Event) (sx : StateX) : bool :=
  let r := Step (NODESX sx p) e in
  negb (Node_eqb (node r) (NODESX sx p) &&
        forallb (fun m => existsb (Message_eqb m) (NETX sx)) (out r)) ||
  (CHECKS).

Definition stillX (sx : StateX) : bool :=
  forallb (fun p =>
    forallb (fun e => still_at p e sx) local_events &&
    forallb (fun m => if to_of m =? p then still_at p (of_message m) sx else true) (NETX sx))
    (members COUNT).

Theorem stillX_ok : forall sx, stillX sx = true ->
  forall p e, Member COUNT p ->
    (LocalEventOK e \/ exists m, In m (NETX sx) /\ to_of m = p /\ e = of_message m) ->
    let r := Step (NODESX sx p) e in
    NodeEq (node r) (NODESX sx p) ->
    (forall m, In m (out r) -> In m (NETX sx)) ->
    PROPS.
Proof.
  intros sx Hstill p e Hp He r Hnode Hnet.
  unfold stillX in Hstill. rewrite forallb_forall in Hstill.
  specialize (Hstill p (proj2 (members_in COUNT p) Hp)).
  apply andb_true_iff in Hstill. destruct Hstill as [Hloc Hmsg].
  assert (Hat : still_at p e sx = true).
  { destruct He as [He|[m [Hm [Hto ->]]]].
    - rewrite forallb_forall in Hloc. apply Hloc. apply local_events_ok, He.
    - rewrite forallb_forall in Hmsg. specialize (Hmsg m Hm).
      rewrite (proj2 (Z.eqb_eq _ _) Hto) in Hmsg. exact Hmsg. }
  unfold still_at in Hat. fold r in Hat.
  assert (Hquiet : Node_eqb (node r) (NODESX sx p) &&
                   forallb (fun m => existsb (Message_eqb m) (NETX sx)) (out r) = true).
  { apply andb_true_iff. split.
    - apply NodeEq_ok. exact Hnode.
    - rewrite forallb_forall. intros m Hm. apply existsb_exists.
      exists m. split; [apply Hnet, Hm | apply Message_eqb_ok; reflexivity]. }
  rewrite Hquiet in Hat. simpl in Hat.
  repeat match goal with H : _ && _ = true |- _ => apply andb_true_iff in H; destruct H end.
  conjuncts; intros;
    repeat match goal with
    | H : forallb _ _ = true |- _ => rewrite forallb_forall in H
    end;
    repeat match goal with
    | H : forall _, In _ _ -> _ |- _ =>
        specialize (H _ ltac:(first [ apply members_in; assumption | apply zr_in; lia ]))
    end;
    first
      [ reflexivity
      | match goal with
        | H : ?f ?a ?b = true |- ?a' = ?b' =>
            first
              [ apply Z.eqb_eq in H; exact H
              | apply Bool.eqb_prop in H; exact H
              | let D := fresh in
                assert (D : decides (a = b) (f a b)) by
                  (repeat first [ equal | exact (iff_sym (Z.eqb_eq _ _)) | apply d_list | apply d_pair ]);
                apply D in H; exact H ]
        end
      | match goal with
        | HL : forall _, In _ ?new_ -> existsb _ ?old_ = true,
          HR : forall _, In _ ?old_ -> existsb _ ?new_ = true |- _ =>
            assert (Hsame : forall y, In y new_ <-> In y old_);
            [ intro y; split; intro Hy;
              [ specialize (HL y Hy); apply existsb_exists in HL;
                destruct HL as [? [? Heq]];
                first
                  [ apply Z.eqb_eq in Heq; subst
                  | apply Bool.eqb_prop in Heq; subst
                  | match type of Heq with ?f ?a ?b = true =>
                      let D := fresh in
                      assert (D : decides (a = b) (f a b)) by
                        (repeat first [ equal | exact (iff_sym (Z.eqb_eq _ _)) | apply d_list | apply d_pair ]);
                      apply D in Heq; subst
                    end ]; assumption
              | specialize (HR y Hy); apply existsb_exists in HR;
                destruct HR as [? [? Heq]];
                first
                  [ apply Z.eqb_eq in Heq; subst
                  | apply Bool.eqb_prop in Heq; subst
                  | match type of Heq with ?f ?a ?b = true =>
                      let D := fresh in
                      assert (D : decides (a = b) (f a b)) by
                        (repeat first [ equal | exact (iff_sym (Z.eqb_eq _ _)) | apply d_list | apply d_pair ]);
                      apply D in Heq; subst
                    end ]; assumption ]
            | specialize (Hsame x); destruct e; simpl in *; split_cases;
              repeat rewrite in_app_iff in Hsame; simpl in Hsame;
              (split; intro Hx; [ apply Hsame in Hx; intuition congruence | apply Hsame; intuition congruence ]) ]
        end ].
Qed.
";
