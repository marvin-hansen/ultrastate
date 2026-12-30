# Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
#
# Licensed under the Apache License, Version 2.0 (the "License").
# SPDX-License-Identifier: Apache-2.0
"""Tests of `scripts/example-explore.py --cover` and `.covering.md` sealing/status checks.

    python3 -m unittest discover -s scripts/tests -p '*_tests.py'
"""
import os
import pathlib
import shutil
import subprocess
import sys
import tempfile
import unittest

sys.dont_write_bytecode = True
ROOT = pathlib.Path(__file__).resolve().parent.parent.parent
sys.path.insert(0, str(ROOT / "scripts"))
import receipt_binary  # noqa: E402
import record_text  # noqa: E402

COVERING = "conformance/refused/covering.txt"
SCRIPTS = ("example-explore.py", "example_crates.py", "exploration_record.py",
           "receipt_binary.py", "spec_paths.py", "watchdog.py")
GENERATOR = """#!/bin/sh
echo "gen $*" >> "{root}/calls"
for word; do
    case $word in --folder_out_name=*) name=${{word#*=}} ;; esac
    out=$word
done
mkdir -p "$out/$name/src" "$out/${{name}}_check/src/utils"
printf '# GENERATED CODE. DO NOT EDIT\\n# Model:      N = 3\\n\\n[package]\\n' > "$out/$name/Cargo.toml"
printf '// GENERATED CODE. DO NOT EDIT\\n\\nfn f() {{}}\\n' > "$out/$name/src/lib.rs"
printf 'Property::always("Safe", |_, s| s.safe()),\\n' > "$out/${{name}}_check/src/model.rs"
printf 'pub(crate) const REFUSED_SHA256: &str = "{refused}";\\n' > "$out/${{name}}_check/src/utils/sources.rs"
"""
CARGO = """#!/bin/sh
mkdir -p "$CARGO_TARGET_DIR/release"
cp "{root}/check" "$CARGO_TARGET_DIR/release/model_check"
"""
CHECK = """#!/bin/sh
echo "check $*" >> "{root}/calls"
if [ -f "{root}/hook" ]; then . "{root}/hook"; fi
cat "{root}/cover.report"
grep -q "verdict: pass" "{root}/cover.report"
"""
COVER_REPORT = (
    "mode: cover\nthreads: 4\nmax states: none\nended: complete\n"
    "kept: 10\nvisited: 25\nexpanded: 18\ncontrols: 4\nevents: 30\nsteps: 20\ndepth: 6\n"
    "symmetry: no\nseconds: 0.500\ncovered: Safe\nnot covered: Sent\nviolated: none\n"
    "certificate: verified\nverify seconds: 0.012\n"
    "compare states: 42\ncompare uncovered: 0\ncompare unreachable: 0\nverdict: pass\n"
)


class CoveringExplore(unittest.TestCase):
    """Whole runs of `example-explore.py --cover` in a small checkout."""

    def setUp(self):
        record_text.use_the_binary()
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.root = pathlib.Path(folder.name).resolve()
        (self.root / "scripts").mkdir()
        for name in SCRIPTS:
            shutil.copy(ROOT / "scripts" / name, self.root / "scripts")
        self.write("Cargo.toml", '[workspace]\nmembers = ["a"]\n\n[workspace.dependencies]\n'
                                 'tla-tools-eval = { git = "https://x", rev = "aaa111" }\n')
        self.write("Cargo.lock", "")
        self.write(record_text.CHECKS, "crate\tcheck\terror\n")
        self.write(COVERING, "crate\tcheck\terror\n")
        self.write("e/config.path",
                   "spec = spec\nconfig = spec/config\nlib = spec/lib\npaper = paper\nout = out\n")
        self.write("e/spec/config/M.tla", "---- MODULE M ----\nEXTENDS Node, Naturals\n====\n")
        self.write("e/spec/config/M.cfg", "SPECIFICATION Spec\n")
        self.write("e/spec/Node.tla", "---- MODULE Node ----\n====\n")
        (self.root / "e/out").mkdir()
        self.write("cover.report", COVER_REPORT)
        refused = record_text.sha256_of(self.root / record_text.CHECKS)
        for name, text in (("gen", GENERATOR), ("bin/cargo", CARGO), ("check", CHECK)):
            self.write(name, text.format(root=self.root, refused=refused))
            (self.root / name).chmod(0o755)
        self.file = self.root / "e/out/model.covering.md"

    def write(self, path, text):
        file = self.root / path
        file.parent.mkdir(parents=True, exist_ok=True)
        file.write_text(text, encoding="utf-8")

    def run_explore(self, *args):
        self.write("calls", "")
        env = {**os.environ, "PATH": f"{self.root / 'bin'}:{os.environ['PATH']}",
               "ULTRASTATE_GENERATOR": str(self.root / "gen"),
               "CARGO_TARGET_DIR": str(self.root / "target")}
        run = subprocess.run([sys.executable, self.root / "scripts/example-explore.py",
                              "e", "model", "M.cfg", *args],
                             env=env, capture_output=True, text=True, check=False)
        calls = (self.root / "calls").read_text(encoding="utf-8").splitlines()
        return run.returncode, run.stdout + run.stderr, calls

    def status_of(self, path):
        return receipt_binary.output(["status", path], self.root).splitlines()[0]

    def test_cover_verify_compare_record_and_status(self):
        code, out, calls = self.run_explore(
            "--cover", "--verify-certificate", "--compare", "--record", "--threads=4",
            "--obligation-budget=700000000")
        self.assertEqual(code, 0, out)
        self.assertIn(" --obligation_budget=700000000 ", calls[0])
        self.assertEqual(calls[1:], ["check cover --verify-certificate --compare --threads=4"])
        text = self.file.read_text(encoding="utf-8")
        self.assertTrue(record_text.sealed(text))
        self.assertIn("10 kept, 25 visited, 18 expanded, 4 controls", text)
        self.assertIn(f"- Refused errors `{COVERING}`:", text)
        self.assertNotIn(record_text.CHECKS, text)
        self.assertEqual(self.status_of(self.file), "current")

        self.write(COVERING, "crate\tcheck\terror\nc\tk\te\n")
        self.assertEqual(self.status_of(self.file), "stale")

    def test_cover_flags_require_cover_mode(self):
        for flag in ("--verify-certificate", "--compare"):
            with self.subTest(flag):
                code, out, _ = self.run_explore(flag)
                self.assertEqual(code, 2)
                self.assertIn("require --cover", out)

    def test_obligation_budget_validation(self):
        for flag in ("--obligation-budget=0", "--obligation-budget=-1"):
            with self.subTest(flag):
                code, out, _ = self.run_explore(flag)
                self.assertEqual(code, 2)
                self.assertIn("must be positive", out)
        code, out, _ = self.run_explore("--obligation-budget=100", "--violates=Safe")
        self.assertEqual(code, 2)
        self.assertIn("cannot be used with --violates", out)

    def test_cover_violates_requires_complete_violation_and_verified_cert(self):
        self.write("cover.report", COVER_REPORT.replace("violated: none", "violated: Safe")
                   .replace("pass", "fail"))
        code, out, calls = self.run_explore(
            "--cover", "--verify-certificate", "--compare", "--violates=Safe", "--record")
        self.assertEqual(code, 0, out)
        self.assertIn(" --skip_obligations ", calls[0])
        self.assertIn("The model must violate `Safe`, and does under covering.",
                      self.file.read_text(encoding="utf-8"))

        self.write("cover.report", COVER_REPORT.replace("violated: none", "violated: Safe")
                   .replace("certificate: verified", "certificate: failed").replace("pass", "fail"))
        code, out, _ = self.run_explore("--cover", "--verify-certificate", "--violates=Safe")
        self.assertNotEqual(code, 0)
        self.assertIn("not verified", out)

        self.write("cover.report", COVER_REPORT.replace("violated: none", "violated: Safe")
                   .replace("compare uncovered: 0", "compare uncovered: 2").replace("pass", "fail"))
        code, out, _ = self.run_explore("--cover", "--compare", "--violates=Safe")
        self.assertNotEqual(code, 0)
        self.assertIn("disagreed with full BFS", out)

        self.write("cover.report", COVER_REPORT.replace("violated: none", "violated: Safe")
                   .replace("compare unreachable: 0", "compare unreachable: 1")
                   .replace("pass", "fail"))
        code, out, _ = self.run_explore("--cover", "--compare", "--violates=Safe")
        self.assertNotEqual(code, 0)
        self.assertIn("disagreed with full BFS", out)

        self.write("cover.report", COVER_REPORT.replace("violated: none", "violated: Safe")
                   .replace("verdict: pass", "failure: preserved property Safe verdict differs\nverdict: fail"))
        code, out, _ = self.run_explore("--cover", "--compare", "--violates=Safe")
        self.assertNotEqual(code, 0)
        self.assertIn("reported failures", out)
        self.assertIn("verdict differs", out)

        self.write("cover.report", COVER_REPORT.replace("ended: complete", "ended: failed")
                   .replace("pass", "fail"))
        code, out, _ = self.run_explore("--cover", "--verify-certificate", "--violates=Safe")
        self.assertNotEqual(code, 0)
        self.assertIn("did not complete", out)
        self.assertNotIn("not verified", out)

    def test_cover_exit_two_and_bounded_record_and_missing_list(self):
        self.write("check", "#!/bin/sh\necho 'ineligible' >&2\nexit 2\n")
        (self.root / "check").chmod(0o755)
        self.write("bin/cargo", CARGO.format(root=self.root))
        code, out, _ = self.run_explore("--cover", "--verify-certificate", "--violates=Safe")
        self.assertEqual(code, 2, out)
        self.assertNotIn("not verified", out)

        self.write("check", CHECK.format(root=self.root))
        (self.root / "check").chmod(0o755)
        self.write("cover.report", COVER_REPORT.replace("ended: complete", "ended: at the bound of 10 states"))
        code, out, _ = self.run_explore("--cover", "--record")
        self.assertNotEqual(code, 0)
        self.assertIn("did not complete", out)
        self.assertFalse(self.file.exists())

        (self.root / COVERING).unlink()
        code, out, calls = self.run_explore("--cover", "--record")
        self.assertNotEqual(code, 0)
        self.assertIn(COVERING, out)
        self.assertEqual(calls, [])

    def test_cover_source_change_aborts_record_and_edit_is_detected(self):
        self.write("hook", f"echo '# change' >> '{self.root / COVERING}'\n")
        code, out, _ = self.run_explore("--cover", "--record")
        self.assertNotEqual(code, 0)
        self.assertIn("changed during the run", out)
        self.assertFalse(self.file.exists())

        (self.root / "hook").unlink()
        orig_gen = (self.root / "gen").read_text(encoding="utf-8")
        self.write("gen", orig_gen + f"echo '# change' >> '{self.root / COVERING}'\n")
        (self.root / "gen").chmod(0o755)
        code, out, _ = self.run_explore("--cover", "--record")
        self.assertNotEqual(code, 0)
        self.assertIn("changed during the run", out)
        self.assertFalse(self.file.exists())

        self.write("gen", orig_gen)
        (self.root / "gen").chmod(0o755)
        self.assertEqual(self.run_explore("--cover", "--record")[0], 0)
        self.file.write_text("# tampered\n" + self.file.read_text(encoding="utf-8"),
                             encoding="utf-8")
        self.assertEqual(self.status_of(self.file), "edited")


if __name__ == "__main__":
    unittest.main()
