# Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
#
# Licensed under the Apache License, Version 2.0 (the "License").
# SPDX-License-Identifier: Apache-2.0
"""Tests of scripts/rocq-gate.sh: which programs it calls, with stand-ins for the binaries
`ultrastate_receipts` and `rocq_gen`, whose own tests are those of their crates.

    python3 -m unittest discover -s scripts/tests -p '*_tests.py'
"""
import os
import pathlib
import subprocess
import tempfile
import unittest

SCRIPTS = pathlib.Path(__file__).resolve().parent.parent
LIBRARY = SCRIPTS.parent / "rocq/lib"

# Logs its arguments after its name, prints the file `<name>.<first argument>` and exits with the
# status in `<name>.<first argument>.code`.
FAKE = """#!/bin/sh
echo "{name} $*" >> "{folder}/calls"
cat "{folder}/{name}.$1" 2>/dev/null
exit "$(cat "{folder}/{name}.$1.code" 2>/dev/null || echo 0)"
"""


class RocqGateTests(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.folder = pathlib.Path(folder.name).resolve()
        self.environment = dict(os.environ)
        for name, variable in (("receipts", "ULTRASTATE_RECEIPTS"), ("gen", "ULTRASTATE_ROCQ_GEN")):
            fake = self.folder / name
            fake.write_text(FAKE.format(name=name, folder=self.folder), encoding="utf-8")
            fake.chmod(0o755)
            self.environment[variable] = str(fake)
        self.root = self.folder / "root"
        self.proof("own", "source rocq   # no TLA+\nproperty P\n")
        self.proof("a/translated", "module M\n# source rocq\nproperty P\n")

    def proof(self, name, text):
        file = self.root / name / "rocq/proof.txt"
        file.parent.mkdir(parents=True)
        file.write_text(text, encoding="utf-8")

    def write(self, name, text):
        (self.folder / name).write_text(text, encoding="utf-8")

    def main(self, *arguments):
        done = subprocess.run([SCRIPTS / "rocq-gate.sh", "--root", "root", *arguments],
                              cwd=self.folder, env=self.environment, capture_output=True, text=True,
                              check=False)
        calls = self.folder / "calls"
        found = calls.read_text(encoding="utf-8").splitlines() if calls.exists() else []
        calls.unlink(missing_ok=True)
        return done.returncode, [call.replace(f"--root {self.root} --library {LIBRARY}", "AT")
                                 .replace(str(self.root), "ROOT") for call in found], done

    TRANSLATED = [
        "gen --check ROOT/a/translated/rocq",
        "receipts names rocq ROOT/a/translated AT",
        "gen --cases ROOT/target/rocq/a/translated/cases ROOT/a/translated/rocq",
        "receipts gate AT ROOT/a/translated --cases ROOT/target/rocq/a/translated/cases",
    ]

    def test_a_translated_specification_is_compared(self):
        self.write("receipts.names", "- Module `M.tla`: `1`\n")
        code, calls, _ = self.main("root/a/translated")
        self.assertEqual((code, calls), (0, self.TRANSLATED))
        sources = self.root / "target/rocq/a/translated/cases/sources.txt"
        self.assertEqual(sources.read_text(encoding="utf-8"), "- Module `M.tla`: `1`\n")

    def test_one_written_in_rocq_is_not(self):
        code, calls, _ = self.main("root/own", "--only", "L", "theorem")
        self.assertEqual((code, calls), (0, ["receipts gate AT ROOT/own --only L theorem"]))

    def test_without_a_folder_it_takes_what_is_not_current(self):
        stale = "receipts stale --targets rocq AT"
        self.write("receipts.stale", "[]\n")
        code, calls, done = self.main()
        self.assertEqual((code, calls, done.stdout), (0, [stale], "rocq-gate: every record is current\n"))
        entry = '{{"name": "x", "target": "check-rocq-proofs", "file": "{}/rocq/rocq.receipt.md"}}'
        self.write("receipts.stale", f'[{entry.format("own")}, {entry.format("a/translated")}]\n')
        code, calls, _ = self.main()
        self.assertEqual((code, calls), (0, [stale, "receipts gate AT ROOT/own", *self.TRANSLATED]))

    def test_the_self_test_comes_first_and_ends_the_run(self):
        test = f"receipts gate --self-test --root {SCRIPTS.parent}"
        code, calls, _ = self.main("--self-test", "root/own")
        self.assertEqual((code, calls), (0, [test, "receipts gate AT ROOT/own"]))
        self.write("receipts.gate.code", "1")
        code, calls, _ = self.main("--self-test", "root/own")
        self.assertEqual((code, calls), (1, [test]))

    def test_one_that_is_not_proved_does_not_stop_the_next(self):
        self.write("receipts.gate.code", "1")
        code, calls, _ = self.main("root/own", "root/a/translated")
        self.assertEqual((code, calls), (1, ["receipts gate AT ROOT/own", *self.TRANSLATED]))
        self.write("receipts.gate.code", "2")
        code, calls, _ = self.main("root/own", "root/a/translated")
        self.assertEqual((code, calls), (2, ["receipts gate AT ROOT/own"]))

    def test_a_translation_that_is_not_as_generated(self):
        self.write("gen.--check.code", "1")
        code, calls, done = self.main("root/a/translated", "root/own")
        self.assertEqual((code, calls), (1, [self.TRANSLATED[0], "receipts gate AT ROOT/own"]))
        self.assertIn("generate", done.stderr)

    def test_a_step_that_cannot_run(self):
        for name, count in (("receipts.names", 2), ("gen.--cases", 3)):
            with self.subTest(name):
                self.write(f"{name}.code", "1")
                self.assertEqual(self.main("root/a/translated")[:2], (2, self.TRANSLATED[:count]))
                self.write(f"{name}.code", "0")
        self.write("receipts.stale.code", "1")
        self.assertEqual(self.main()[0], 2)

    def test_a_command_line_it_does_not_take(self):
        for arguments in (["--other"], ["--only", "L"], ["root/own", "--only"], ["--root"],
                          ["--root", "none"], ["root/none"]):
            with self.subTest(arguments):
                self.assertEqual(self.main(*arguments)[:2], (2, []))


if __name__ == "__main__":
    unittest.main()
