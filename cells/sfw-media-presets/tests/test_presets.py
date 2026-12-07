#!/usr/bin/env python3
"""Cell gate tests for the sfw-media-presets template (T-MQ-3).

Half validation, half adversarial (estate convention). Stdlib
unittest; run from the cell root:

    python3 -m unittest discover -s tests -v

Validation: both JSON files parse; preset values equal the estate
media-QA gate's PRESETS table (the source of record, re-read from
the skill tree when present); check-selection partitions the gate's
19-check universe per class, with a SKIP rationale for every
exclusion and a named control file per class.
Adversarial: the checks the gate refuses or bounds by design
(looks_ok; loudness under the sfx preset) appear in no class's
applies list.
"""

import json
import unittest
from pathlib import Path

CELL = Path(__file__).resolve().parent.parent
TEMPLATE = CELL / "template"
GATE_PRESETS_PY = Path("/home/phaedrus/media-qa-gate/scripts/media_qa.py")

PRESETS = json.loads((TEMPLATE / "presets.json").read_text(encoding="utf-8"))
SELECTION = json.loads(
    (TEMPLATE / "check-selection.json").read_text(encoding="utf-8"))


class TestPresets(unittest.TestCase):
    def test_values_match_gate_source_of_record(self):
        if not GATE_PRESETS_PY.is_file():
            self.skipTest("media-QA gate source not present on this host")
        import ast
        tree = ast.parse(GATE_PRESETS_PY.read_text(encoding="utf-8"))
        table = None
        for node in ast.walk(tree):
            if isinstance(node, ast.Assign) and any(
                    isinstance(t, ast.Name) and t.id == "PRESETS"
                    for t in node.targets):
                table = ast.literal_eval(node.value)
        self.assertIsNotNone(table)
        for cls, spec in PRESETS["classes"].items():
            gate = table[spec["media_qa_preset"]]
            self.assertEqual(spec["targets"]["integrated_lufs"], gate[0], cls)
            self.assertEqual(
                spec["targets"]["loudness_tolerance_db"], gate[1], cls)
            self.assertEqual(
                spec["targets"]["true_peak_ceiling_dbtp"], gate[2], cls)

    def test_every_class_has_control_file(self):
        for cls, sel in SELECTION["classes"].items():
            self.assertTrue(sel["control_file"], cls)


class TestCheckSelection(unittest.TestCase):
    def test_selection_partitions_universe(self):
        universe = set(SELECTION["check_universe"])
        self.assertEqual(len(universe), 19)
        for cls, sel in SELECTION["classes"].items():
            applies, excluded = set(sel["applies"]), set(sel["excluded"])
            self.assertFalse(applies & excluded, cls)
            self.assertEqual(applies | excluded, universe, cls)
            for check, why in sel["excluded"].items():
                self.assertTrue(why.strip(), f"{cls}/{check} lacks rationale")

    def test_refused_and_preset_skips_never_apply(self):
        for cls, sel in SELECTION["classes"].items():
            self.assertNotIn("looks_ok", sel["applies"], cls)
        self.assertNotIn(
            "loudness", SELECTION["classes"]["sfx-library"]["applies"])
        self.assertNotIn(
            "loudness_range", SELECTION["classes"]["sfx-library"]["applies"])


if __name__ == "__main__":
    unittest.main()
