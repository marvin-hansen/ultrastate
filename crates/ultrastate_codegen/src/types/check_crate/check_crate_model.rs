// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use super::CheckCrate;
use super::check_crate_cover::control_spec;
use crate::utils::names::snake;
use crate::utils::wrap::item_doc;

impl CheckCrate<'_> {
    /// The file of the model of the cluster: `init`, the actions of a state and `next`, the
    /// configuration the oracle loads and the variables in declaration order, the invariants the
    /// core translates as properties, and `impl Covering` when the cluster is eligible.
    pub(super) fn model_file(&self) -> String {
        let (model, state) = (self.model_name(), self.cluster.name());
        let claims = self.cluster.claims();
        let ticked: Vec<String> = claims.iter().map(|c| format!("`{c}`")).collect();
        let properties = if claims.is_empty() {
            "none".to_owned()
        } else {
            ticked.join(", ")
        };
        let kind = self.kind();
        let doc = item_doc(&format!(
            "The {kind} of `{}.tla` as an `ultrastate_sweep` model: `{state}::init`, the \
             actions of a state and `next`, with the invariants the core translates as \
             properties: {properties}.",
            self.cluster.source_module()
        ));
        let declared = if self.is_machine() {
            "The variable of the machine's model.".to_owned()
        } else {
            format!(
                "The variables of `{}.tla`, in the order it declares them.",
                self.cluster.source_module()
            )
        };
        let vars: Vec<String> = self
            .cluster
            .variables()
            .iter()
            .map(|(_, _, tla)| format!("{tla:?}"))
            .collect();
        let mut sweep_items = vec!["Model"];
        let method = if claims.is_empty() {
            String::new()
        } else {
            sweep_items.push("Property");
            let entries: String = claims
                .iter()
                .map(|c| {
                    format!(
                        "            Property::always(\"{c}\", |_, s: &{state}| s.{}()),\n",
                        snake(c)
                    )
                })
                .collect();
            format!(
                "\n\n    fn properties(&self) -> Vec<Property<Self>> {{\n        vec![\n\
                 {entries}        ]\n    }}"
            )
        };
        let (core_imports, covering_impl) = self.covering_block(&mut sweep_items);
        let sweep_import = match sweep_items.as_slice() {
            [one] => (*one).to_owned(),
            many => format!("{{{}}}", many.join(", ")),
        };
        format!(
            "//! The type `{model}`.\n\nuse {core}::{{{core_imports}}};\nuse ultrastate_sweep::\
             {sweep_import};\n\n{doc}#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]\n\
             #[non_exhaustive]\npub struct {model};\n\nimpl {model} {{\n    /// The file name \
             of the model's configuration.\n    pub const CONFIG: &'static \
             str = {config:?};\n\n    /// {declared}\n    pub const VARIABLES: [&'static str; {count}] = [{vars}];\n}}\
             \n\nimpl Model for {model} {{\n    type State = {state};\n    type Action = \
             Action;\n\n    fn init_states(&self) -> Vec<{state}> {{\n        \
             vec![{state}::init()]\n    }}\n\n    fn actions(&self, state: &{state}, actions: \
             &mut Vec<Action>) {{\n        actions.extend(state.actions());\n    }}\n\n    fn \
             next_state(&self, last_state: &{state}, action: Action) -> Option<{state}> {{\n        \
             last_state.next(action)\n    }}{method}\n}}\n{covering_impl}",
            core = self.states(),
            config = self.config,
            count = vars.len(),
            vars = vars.join(", "),
        )
    }

    fn covering_block(&self, sweep_items: &mut Vec<&'static str>) -> (String, String) {
        let state = self.cluster.name();
        let Ok(covering) = self.cluster.covering() else {
            return (format!("Action, {state}"), String::new());
        };
        sweep_items.insert(0, "Covering");
        let spec = control_spec(
            &self.cluster,
            self.generated.compute_type(),
            covering.net_field(),
        );
        let mut imports = spec.imports;
        let _action = imports.insert("Action".to_owned());
        let _state = imports.insert(state.to_owned());
        let core_imports = imports.into_iter().collect::<Vec<_>>().join(", ");
        let net = covering.net_field();
        let control_ty = spec.ty;
        let control_expr = spec.expr;
        let still_fn = match covering.still_method() {
            Some(method) => format!(
                "\n\n    fn is_still(&self, state: &{state}) -> bool {{\n        \
                 state.{method}()\n    }}"
            ),
            None => String::new(),
        };
        let preserved_fn = if covering.preserved().is_empty() {
            "\n\n    fn preserved(&self) -> Vec<&'static str> {\n        Vec::new()\n    }"
                .to_owned()
        } else {
            let names: Vec<String> = covering
                .preserved()
                .iter()
                .map(|name| format!("{name:?}"))
                .collect();
            format!(
                "\n\n    fn preserved(&self) -> Vec<&'static str> {{\n        \
                 vec![{}]\n    }}",
                names.join(", ")
            )
        };
        let block = format!(
            "\nimpl Covering for {model} {{\n    \
             type Control = {control_ty};\n\n    \
             fn control(&self, state: &{state}) -> Self::Control {{\n        {control_expr}\n    }}\n\n    \
             fn covers(&self, a: &{state}, b: &{state}) -> bool {{\n        \
             a.{net}().is_superset(b.{net}())\n    }}\n\n    \
             fn rank(&self, state: &{state}) -> usize {{\n        \
             state.{net}().len()\n    }}{still_fn}{preserved_fn}\n}}\n",
            model = self.model_name(),
        );
        (core_imports, block)
    }
}
