// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
use std::path::{Path, PathBuf};
use std::time::Duration;

use ultrastate_receipts::{Caps, Command, RocqGate};

use crate::utils_tests::Scratch;

fn parsed(text: &str, cwd: &Path) -> Result<Command, String> {
    let args: Vec<String> = text.split(' ').map(str::to_owned).collect();
    Command::parse(&args, cwd).map_err(|error| error.to_string())
}

fn refused(text: &str) -> String {
    parsed(&format!("--root /r gate {text}"), Path::new("/c")).unwrap_err()
}

#[test]
fn the_gate_without_an_option() {
    let gate = RocqGate::new(Path::new("/r"));
    assert_eq!(
        parsed("--root /r gate", Path::new("/c")),
        Ok(Command::Gate {
            gate: gate.clone(),
            folders: Vec::new()
        })
    );
    assert_eq!(
        parsed("--root /r gate a /b", Path::new("/c")),
        Ok(Command::Gate {
            gate: gate.clone(),
            folders: vec![PathBuf::from("/c/a"), PathBuf::from("/b")]
        })
    );
    assert_eq!(
        parsed("--root /r gate --self-test", Path::new("/c")),
        Ok(Command::GateSelfTest { gate })
    );
}

#[test]
fn every_option_of_the_gate() {
    let caps = Caps::new(9, Duration::from_secs(8));
    let gate = RocqGate::new(Path::new("/r"))
        .with_library("/c/lib")
        .with_build("/c/built")
        .with_rocq("/c/bin/rocq")
        .with_jobs(7, caps);
    let text = "--root /r --library lib gate --build built --rocq bin/rocq --memory-mb 9 --seconds 8 --jobs 7";
    assert_eq!(
        parsed(&format!("{text} --self-test"), Path::new("/c")),
        Ok(Command::GateSelfTest { gate: gate.clone() })
    );
    let only = vec!["L".to_owned(), "theorem".to_owned()];
    assert_eq!(
        parsed(
            &format!("{text} a --cases k --only L theorem"),
            Path::new("/c")
        ),
        Ok(Command::Gate {
            gate: gate.with_cases("/c/k").with_only(only),
            folders: vec![PathBuf::from("/c/a")]
        })
    );
    // A name alone is looked up in the PATH.
    assert_eq!(
        parsed("--root /r gate --rocq other", Path::new("/c")),
        Ok(Command::Gate {
            gate: RocqGate::new(Path::new("/r")).with_rocq("other"),
            folders: Vec::new()
        })
    );
}

#[test]
fn folders_below_a_link() {
    let scratch = Scratch::new();
    let root = scratch.root().join("own");
    std::fs::create_dir_all(root.join("a")).unwrap();
    let link = scratch.root().join("link");
    std::os::unix::fs::symlink(&root, &link).unwrap();
    assert_eq!(
        parsed(&format!("--root {} gate a", link.display()), &link),
        Ok(Command::Gate {
            gate: RocqGate::new(&root),
            folders: vec![root.join("a")]
        })
    );
}

#[test]
fn arguments_that_the_gate_refuses() {
    let test = "gate --self-test takes no folder, no --only and no --cases";
    for (text, why) in [
        ("--only", "--only needs a name"),
        ("--fast", "unknown argument `--fast`"),
        ("--only L --fast", "unknown argument `--fast`"),
        ("--self-test a", test),
        ("--self-test --only L", test),
        ("--self-test --cases k", test),
        ("--cases k", "--cases goes with one folder"),
        ("a b --cases k", "--cases goes with one folder"),
        ("--jobs 0", "--jobs needs a number above 0, not `0`"),
        ("--jobs -1", "--jobs needs a number above 0, not `-1`"),
        ("--seconds x", "--seconds needs a number above 0, not `x`"),
        ("--memory-mb", "--memory-mb needs a value"),
        ("--build", "--build needs a value"),
        ("--rocq", "--rocq needs a value"),
    ] {
        assert_eq!(refused(text), why, "{text}");
    }
}
