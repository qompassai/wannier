#!/usr/bin/env python3
"""Cell gate tests for the witness-ledger template (T-LE-2).

Half validation, half adversarial (estate convention). Stdlib
unittest; run from the cell root:

    python3 -m unittest discover -s tests -v

Validation: the shipped toy corpus builds to the pinned expected
ledger, both trap lines are rejected, coverage externalises the
fact-less document, and run_witness emits a PASS verdict record.
Adversarial: a malformed corpus line fails the build closed; a
missing coverage output makes the coverage self-check fail (the
Phase 4 UNVERIFIED hook, exercised at the unit level).
"""

import importlib.util
import json
import sys
import tempfile
import unittest
from pathlib import Path

CELL = Path(__file__).resolve().parent.parent
TEMPLATE = CELL / "template"


def load_module(name):
    spec = importlib.util.spec_from_file_location(name, TEMPLATE / f"{name}.py")
    module = importlib.util.module_from_spec(spec)
    sys.modules[name] = module
    spec.loader.exec_module(module)
    return module


ledger_build = load_module("ledger_build")
run_witness = load_module("run_witness")


class TestToyCorpus(unittest.TestCase):
    def test_ledger_reproduces_pinned_truth(self):
        ledger, _ = ledger_build.build(TEMPLATE / "corpus")
        expected = json.loads(
            (TEMPLATE / "expected-ledger.json").read_text(encoding="utf-8"))
        self.assertEqual(ledger, expected["ledger"])

    def test_both_traps_rejected(self):
        _, coverage = ledger_build.build(TEMPLATE / "corpus")
        self.assertEqual(coverage["traps_rejected"], 2)

    def test_coverage_externalises_negative(self):
        _, coverage = ledger_build.build(TEMPLATE / "corpus")
        self.assertEqual(coverage["total"], 4)
        self.assertEqual(coverage["non_proposed"], ["doc-delta"])
        self.assertEqual(
            len(coverage["proposed"]) + len(coverage["non_proposed"]),
            coverage["total"])

    def test_run_witness_pass_verdict(self):
        with tempfile.TemporaryDirectory() as tmp:
            rc = run_witness.main(["run_witness.py", tmp])
            self.assertEqual(rc, 0)
            record = json.loads(
                (Path(tmp) / "verdict.json").read_text(encoding="utf-8"))
            self.assertEqual(record["verdict"], "PASS")
            self.assertTrue(record["controls_ok"])
            self.assertEqual(record["harness"]["bloch_label"], "sfw")


class TestAdversarial(unittest.TestCase):
    def test_malformed_line_fails_closed(self):
        with tempfile.TemporaryDirectory() as tmp:
            corpus = Path(tmp) / "corpus"
            corpus.mkdir()
            (corpus / "bad.txt").write_text(
                "# doc: doc-bad\nthis line is not a fact\n",
                encoding="utf-8")
            with self.assertRaises(ValueError):
                ledger_build.build(corpus)

    def test_missing_coverage_fails_self_check(self):
        with tempfile.TemporaryDirectory() as tmp:
            self.assertFalse(run_witness.coverage_ok(tmp, ["doc-alpha"]))


if __name__ == "__main__":
    unittest.main()
