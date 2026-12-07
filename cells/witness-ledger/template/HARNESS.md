# T-LE-2 — Witness / Fact-Ledger Harness (wannier instantiation)

```json
{
  "schema": "harness-id/1",
  "harness_name": "witness-ledger",
  "harness_version": "0.1.0",
  "harness_commit": "unpinned-template-instance",
  "template": { "name": "T-LE-2", "spec_version": "2" },
  "suite": { "id": "witness-toy-corpus", "config": "arms.json", "split": "validation+adversarial", "revision": "toy-corpus-v1" },
  "scorer": { "name": "exact-match-vs-ledger", "version": "1", "normaliser": "verbatim string equality (no normalisation)" },
  "judge_ref": null,
  "environment": {
    "image_digest": null,
    "hardware": "any (deterministic stub arms; no performance claim)",
    "os": "any (python3 stdlib)",
    "preconditions_checked": ["corpus dir present", "arms.json parses and declares a negative-control arm", "expected-ledger.json present"]
  },
  "bloch_label": "sfw",
  "cadence": "per-change"
}
```

(`image_digest` is null because the harness is a stdlib-only script
with no container/VM image; the reason is stated here per
TEMPLATE-SPEC §3. An instantiation pins `harness_commit` to the commit
of the harness tree it runs.)

## What this is

The witness shape generalised from the Manuscript witness programme
(GUIDE §5.1/§5.2): ground truth is reproduced **mechanically, by a
parser, before any model run** (GUIDE R6/R7). `ledger_build` parses
the corpus into a fact ledger; witness arms are then scored against
the ledger, never against their own transcripts. The worked example
is the teaching artefact, so this is a content template and its home
is wannier (TEMPLATE-SPEC §1 rule 4, §5).

## record_coverage declaration (mandatory — the Manuscript A1 lesson)

Negatives are externalised, in the same artefact set as the
positives, on every run:

- `ledger_build` writes `coverage.json` beside `ledger.json` on
  every build. It names **both** sets explicitly: `proposed` (every
  document that contributed at least one accepted fact) and
  `non_proposed` (every document that contributed none), plus
  `total`, `accepted` (fact count), and `traps_rejected`.
- A document that yields no facts is **listed in `non_proposed`** —
  never omitted, never silently dropped. Silence is not a negative.
- `run_witness` runs the coverage self-check in the same session as
  the verdict it vouches for: if `coverage.json` is missing, or
  `proposed + non_proposed != total`, or the two sets overlap, the
  run verdict is **UNVERIFIED** (TEMPLATE-SPEC §2 D1) — a sweep that
  cannot externalise its negatives cannot certify its own completion.
- The shipped toy corpus carries the fixture for this: `doc-delta`
  states no facts and must appear in `non_proposed`.

## Files

- `ledger_build` (`ledger_build.py`) — the corpus parser; reproduces
  ground truth mechanically; rejects adversarial trap lines (prefix
  `trap fact …` and suffix `# trap` markers), counts them, and fails
  closed (exit 2) on any line its grammar does not cover.
- `arms.json` — arm definitions. The **negative-control arm is
  mandatory** (no corpus access; must score at floor); `run_witness`
  refuses to run without one. The shipped ceiling arm answers from
  the ledger itself and must score 1.0.
- `run_witness` — one command: builds the ledger, verifies it
  against the pinned `expected-ledger.json`, runs the arms, runs the
  coverage self-check, emits `verdict-record/1`. Exit codes per
  TEMPLATE-SPEC §2 D5.
- `corpus/` — the shipped toy corpus: 4 documents, 2 trap lines.
- `expected-ledger.json` — the pinned ground truth for the toy
  corpus, derived by hand from the corpus files (independent of the
  parser it checks).

## Named verifier

Phase 4 validation (TEMPLATE-SPEC §5 hook), executed by the Phase 4
lane, not by this template: instantiate on the shipped toy corpus —
ledger reproduces truth 4/4 and rejects both traps before the stub
model arm runs; delete the coverage output → the run must report
UNVERIFIED.
