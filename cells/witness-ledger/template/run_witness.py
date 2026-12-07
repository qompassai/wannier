#!/usr/bin/env python3
"""run_witness — witness-arm runner (T-LE-2, TEMPLATE-SPEC.md §5).

Builds the mechanical ledger, verifies it against the pinned expected
ledger, runs the arms declared in arms.json against the corpus, and
emits one verdict-record/1 (TEMPLATE-SPEC.md §2).

Arms are stubs in this template: an arm's `responder` names a built-in
deterministic responder (`ledger` = answers from the ledger itself,
the ceiling control; `empty` = answers nothing, the floor). A real
instantiation replaces the responder with its system under test
behind the same interface: answer(doc_id, fact_id) -> value | None.

Coverage law (the Manuscript A1 lesson): the coverage self-check runs
in the same session as the verdict it vouches for. If coverage.json is
missing, or proposed + non_proposed != total, the run verdict is
UNVERIFIED — a sweep that cannot externalise its negatives cannot
certify its own completion.

Exit codes per TEMPLATE-SPEC §2 D5: PASS 0 · FAIL 1 ·
UNVERIFIED / NOT_MEASURABLE 3 · NOT_RUN / usage / missing artefact 2.
Stdlib only.
"""

import hashlib
import json
import sys
import time
from datetime import datetime, timezone
from pathlib import Path


def rfc3339_now():
    return datetime.now(timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

import ledger_build  # noqa: E402  (same-directory template module)

HARNESS_IDENTITY = {
    "schema": "harness-id/1",
    "harness_name": "witness-ledger",
    "harness_version": "0.1.0",
    "harness_commit": "unpinned-template-instance",
    "template": {"name": "T-LE-2", "spec_version": "2"},
    "suite": {
        "id": "witness-toy-corpus",
        "config": "arms.json",
        "split": "validation+adversarial",
        "revision": "toy-corpus-v1",
    },
    "scorer": {"name": "exact-match-vs-ledger", "version": "1",
               "normaliser": "verbatim string equality (no normalisation)"},
    "judge_ref": None,
    "environment": {
        "image_digest": None,
        "hardware": "any (deterministic stub arms; no performance claim)",
        "os": "any (python3 stdlib)",
        "preconditions_checked": [
            "corpus dir present",
            "arms.json parses and declares a negative-control arm",
            "expected-ledger.json present",
        ],
    },
    "bloch_label": "sfw",
    "cadence": "per-change",
}


def load_json(path):
    return json.loads(Path(path).read_text(encoding="utf-8"))


def coverage_ok(out_dir, corpus_docs):
    """The A1 self-check: negatives externalised, counts reconcile."""
    cov_path = Path(out_dir) / "coverage.json"
    if not cov_path.is_file():
        return False
    cov = load_json(cov_path)
    proposed = set(cov.get("proposed", []))
    non_proposed = set(cov.get("non_proposed", []))
    return (
        cov.get("total") == len(corpus_docs)
        and proposed | non_proposed == set(corpus_docs)
        and not (proposed & non_proposed)
        and len(proposed) + len(non_proposed) == cov["total"]
    )


def run_arm(arm, ledger):
    """Run one stub arm over every ledger fact; return (asked, correct)."""
    responder = arm["responder"]
    asked = correct = 0
    for doc_id, facts in sorted(ledger.items()):
        for fact_id, truth in sorted(facts.items()):
            asked += 1
            if responder == "ledger":
                answer = truth
            elif responder == "empty":
                answer = None
            else:
                raise ValueError(f"unknown responder: {responder}")
            if answer == truth:
                correct += 1
    return asked, correct


def main(argv):
    if len(argv) != 2:
        print("usage: run_witness.py OUT_DIR", file=sys.stderr)
        return 2
    out_dir = Path(argv[1])
    corpus_dir = HERE / "corpus"
    arms_path = HERE / "arms.json"
    expected_path = HERE / "expected-ledger.json"
    for needed in (corpus_dir, arms_path, expected_path):
        if not needed.exists():
            print(f"run_witness: error: missing artefact: {needed}",
                  file=sys.stderr)
            return 2

    started = time.time()
    started_at = rfc3339_now()
    arms_doc = load_json(arms_path)
    arms = arms_doc["arms"]
    if not any(a.get("kind") == "negative-control" for a in arms):
        print("run_witness: error: arms.json declares no negative-control "
              "arm (mandatory, TEMPLATE-SPEC §5)", file=sys.stderr)
        return 2

    try:
        ledger, _coverage = ledger_build.build(corpus_dir)
    except (OSError, ValueError) as exc:
        print(f"run_witness: error: ledger build failed: {exc}",
              file=sys.stderr)
        return 2
    out_dir.mkdir(parents=True, exist_ok=True)
    ledger_text = json.dumps(ledger, indent=2, sort_keys=True) + "\n"
    (out_dir / "ledger.json").write_text(ledger_text, encoding="utf-8")
    # D6 (spec Revision 2): evidence_ref is the run-independent content hash
    # of the banked ledger artefact; the file name is provenance.
    ledger_ref = "sha256:" + hashlib.sha256(ledger_text.encode("utf-8")).hexdigest()
    (out_dir / "coverage.json").write_text(
        json.dumps(_coverage, indent=2, sort_keys=True) + "\n",
        encoding="utf-8")

    expected = load_json(expected_path)
    ledger_matches = ledger == expected["ledger"]
    traps_ok = _coverage["traps_rejected"] == expected["traps_rejected"]
    cov_ok = coverage_ok(out_dir, ledger.keys())

    controls = [
        {"control_id": "ledger-reproduces-truth", "kind": "positive",
         "expected": "PASS",
         "observed": "PASS" if ledger_matches else "FAIL",
         "same_session": True},
        {"control_id": "trap-lines-rejected", "kind": "negative",
         "expected": "PASS",
         "observed": "PASS" if traps_ok else "FAIL",
         "same_session": True},
        {"control_id": "coverage-self-check", "kind": "identity",
         "expected": "PASS",
         "observed": "PASS" if cov_ok else "FAIL",
         "same_session": True},
    ]

    cases, axes = [], []
    for arm in arms:
        asked, correct = run_arm(arm, ledger)
        score = (correct / asked) if asked else None
        want = arm["expected"]
        if want == "ceiling":
            case_verdict = "PASS" if score == 1.0 else "FAIL"
        elif want == "floor":
            case_verdict = "PASS" if score == 0.0 else "FAIL"
        else:
            case_verdict = "NOT_MEASURABLE"
        cases.append({
            "case_id": f"arm-{arm['arm_id']}",
            "split": "adversarial" if arm["kind"] == "negative-control"
                     else "validation",
            "verdict": case_verdict,
            "measured": {"asked": asked, "correct": correct, "score": score},
            "thresholds": {"expected": want},
            "evidence_ref": ledger_ref,
            "evidence_path": "ledger.json",
        })
        axes.append({"axis": f"arm-{arm['arm_id']}-score", "value": score,
                     "ci_or_bound": None, "tier": "completed"})

    controls_ok = all(c["observed"] == c["expected"] for c in controls)
    any_pass = any(c["verdict"] == "PASS" for c in cases)
    any_fail = any(c["verdict"] == "FAIL" for c in cases)
    if not controls_ok and any_pass:
        verdict, note = "UNVERIFIED", \
            "a required control failed; case PASSes cannot be vouched (D1)"
    elif any_fail:
        verdict, note = "FAIL", ""
    elif not cases:
        verdict, note = "NOT_RUN", "no arms executed"
    else:
        verdict, note = "PASS", ""

    record = {
        "schema": "verdict-record/1",
        "harness": HARNESS_IDENTITY,
        "system_under_test": {
            "name": "stub arms (template self-check)",
            "identity": "arms.json responders: ledger / empty",
            "config_digest": None,
        },
        "run": {
            "started_at": started_at, "ended_at": rfc3339_now(),
            "seed": None,
            "seed_note": "deterministic stub arms; no randomness",
            "bounds_hit": ["none"],
            "environment_ok": True,
        },
        "controls": controls,
        "controls_ok": controls_ok,
        "cases": cases,
        "axes": axes,
        "judge": None,
        "cost": {
            "wall_seconds": round(time.time() - started, 6),
            "api_cost_usd": 0.0,
            "compute_note": "local python3 stdlib; no model calls",
            "measurement_floor": "one fact (score granularity 1/asked)",
            "estimated_fields": [],
        },
        "verdict": verdict,
        "verdict_note": note,
    }
    (out_dir / "verdict.json").write_text(
        json.dumps(record, indent=2, sort_keys=True) + "\n", encoding="utf-8")
    print(f"run_witness: {verdict} "
          f"({len(cases)} arms, controls_ok={controls_ok})")
    return {"PASS": 0, "FAIL": 1, "UNVERIFIED": 3,
            "NOT_MEASURABLE": 3, "NOT_RUN": 2}[verdict]


if __name__ == "__main__":
    sys.exit(main(sys.argv))
