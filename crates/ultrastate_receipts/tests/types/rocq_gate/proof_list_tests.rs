// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
use std::path::Path;

use ultrastate_receipts::{ProofList, RocqSource};

const TRANSLATED: &str = "\
# a comment
module M   # the module

invariant Inv
property P
property Q'
configuration config/One.cfg
configuration ../Two.cfg
";

#[test]
fn what_a_list_names() {
    let list = ProofList::parse(TRANSLATED).unwrap();
    assert_eq!((list.source(), list.module()), (RocqSource::Tla, Some("M")));
    assert_eq!(list.invariant(), Some("Inv"));
    assert_eq!(list.properties(), ["P", "Q'"]);
    assert_eq!(list.configurations(), ["config/One.cfg", "../Two.cfg"]);
    let only = ProofList::parse("module M\nproperty P\nconfiguration c\n").unwrap();
    assert_eq!(
        (only.source(), only.module(), only.invariant()),
        (RocqSource::Tla, Some("M"), None)
    );
    for (text, invariant) in [
        ("source rocq\nproperty P\n", None),
        ("source rocq\ninvariant I\nproperty P\n", Some("I")),
    ] {
        let own = ProofList::parse(text).unwrap();
        assert_eq!((own.source(), own.module()), (RocqSource::Rocq, None));
        assert_eq!(own.invariant(), invariant);
        assert!(own.configurations().is_empty());
    }
}

#[test]
fn a_list_that_is_refused() {
    let one = "it does not name one module, at most one invariant and a configuration";
    let own =
        "a specification written in Rocq has no module, no configuration and at most one invariant";
    for (text, why) in [
        ("module\n", "`module` is not a word and a name"),
        ("module M N\n", "`module M N` is not a word and a name"),
        ("lemma L\n", "`lemma` is no word of a proof.txt"),
        ("property P\nproperty P\n", "it names the property P twice"),
        (
            "source tla\nproperty P\n",
            "the only source to name is rocq",
        ),
        (
            "source rocq\nsource coq\nproperty P\n",
            "the only source to name is rocq",
        ),
        (
            "source rocq\nproperty P.Q\n",
            "`P.Q` is no name of a property",
        ),
        ("source rocq\n", "it names no property"),
        ("invariant I\nproperty P\nconfiguration c\n", one),
        ("module M\ninvariant I\nproperty P\n", one),
        (
            "module M\ninvariant I\ninvariant J\nproperty P\nconfiguration c\n",
            one,
        ),
        (
            "module M\nmodule N\ninvariant I\nproperty P\nconfiguration c\n",
            one,
        ),
        ("source rocq\nmodule M\nproperty P\n", own),
        ("source rocq\nconfiguration c\nproperty P\n", own),
        ("source rocq\ninvariant I\ninvariant J\nproperty P\n", own),
    ] {
        assert_eq!(ProofList::parse(text).unwrap_err(), why, "{text}");
    }
    let error = ProofList::read(Path::new("/none/proof.txt")).unwrap_err();
    assert!(error.to_string().contains("/none/proof.txt"));
}

#[test]
fn the_name_of_a_property() {
    let list = |name: &str| ProofList::parse(&format!("source rocq\nproperty {name}\n"));
    for name in ["A", "_a1", "a'", "Inv_5"] {
        assert_eq!(list(name).unwrap().properties(), [name]);
    }
    for name in ["1a", "'a", "a.b", "a-b", "é"] {
        let why = format!("`{name}` is no name of a property");
        assert_eq!(list(name).unwrap_err(), why);
    }
}
