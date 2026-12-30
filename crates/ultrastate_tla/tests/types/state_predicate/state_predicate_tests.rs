// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::collections::VecDeque;
use std::sync::Arc;

use ultrastate_tla::{Oracle, OracleError, StatePredicate, Value};

use crate::utils_tests::process::in_own_process;
use crate::utils_tests::synod_rocq_models;

fn texts(predicate: &StatePredicate) -> Vec<&str> {
    predicate
        .conjuncts()
        .iter()
        .map(StatePredicate::text)
        .collect()
}

#[test]
fn a_predicate_splits_through_conjunctions_quantifiers_implications_and_calls() {
    let name = "a_predicate_splits_through_conjunctions_quantifiers_implications_and_calls";
    let _mb = in_own_process(module_path!(), name, || {
        let models = synod_rocq_models();
        let ledger = StatePredicate::new(&models[0], "LedgerInv").unwrap();
        assert_eq!(ledger.text(), "LedgerInv");
        assert_eq!(
            texts(&ledger),
            [
                "nodes[p].me = p",
                "<<nodes[p].prevBal, nodes[p].prevDec>> \\in votes[p]",
                "vt[1] <= nodes[p].prevBal",
                "Owner(nodes[p].lastTried) = p",
            ]
        );
        let consistent = StatePredicate::new(&models[0], "Consistent").unwrap();
        assert!(consistent.conjuncts().is_empty());
        let inv = StatePredicate::new(&models[0], "SynodInv").unwrap();
        let inv = texts(&inv);
        assert!(inv.len() > 10, "{inv:?}");
        assert_eq!(inv[0], "nodes \\in [Priest -> Node]");
        // A call of one part stays whole.
        assert!(inv.contains(&"OutcomeChosen"), "{inv:?}");
    });
}

#[test]
fn a_predicate_holds_where_each_of_its_conjuncts_holds() {
    let name = "a_predicate_holds_where_each_of_its_conjuncts_holds";
    let _mb = in_own_process(module_path!(), name, || {
        let models = synod_rocq_models();
        let model = &models[0];
        let oracle = Oracle::new(model).unwrap();
        let init = StatePredicate::new(model, "Init").unwrap();
        assert!(init.conjuncts().len() > 1);
        let mut open: VecDeque<Arc<[Value]>> = oracle.init_states().unwrap().into();
        let (mut seen, mut held, mut broken) = (0, 0, 0);
        while let Some(state) = open.pop_front() {
            seen += 1;
            if seen > 200 {
                break;
            }
            let holds = init.holds(&state).unwrap();
            let parts: Vec<bool> = (init.conjuncts().iter())
                .map(|part| part.holds(&state).unwrap())
                .collect();
            assert_eq!(holds, parts.iter().all(|part| *part), "{parts:?}");
            if holds {
                held += 1;
            } else {
                broken += 1;
            }
            open.extend(oracle.successors(&state).unwrap());
        }
        assert!(held > 0 && broken > 0, "held={held}, broken={broken}");
    });
}

#[test]
fn a_missing_definition_or_one_with_parameters_is_refused() {
    let name = "a_missing_definition_or_one_with_parameters_is_refused";
    let _mb = in_own_process(module_path!(), name, || {
        let models = synod_rocq_models();
        let Err(OracleError::Missing(missing)) = StatePredicate::new(&models[0], "Absent") else {
            panic!("Absent was found");
        };
        assert_eq!(missing, "Absent");
        let Err(OracleError::NotApplicable { definition, .. }) =
            StatePredicate::new(&models[0], "InitNode")
        else {
            panic!("InitNode was accepted");
        };
        assert_eq!(definition, "InitNode");
    });
}
