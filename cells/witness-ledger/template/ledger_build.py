#!/usr/bin/env python3
"""ledger_build — mechanical fact-ledger builder (T-LE-2 Witness /
Fact-Ledger Harness, TEMPLATE-SPEC.md §5).

Parses a fact corpus and reproduces its ground truth mechanically,
before any model run. The ledger is the oracle every witness arm is
scored against; it is built by this parser alone, never by a model
and never by hand.

Corpus format (one document per file, UTF-8 text):

    # doc: <doc_id>
    fact <fact_id> = <value>
    ...

Trap lines (adversarial plants the ledger must reject, never record):

    trap fact <fact_id> = <value>     marker word `trap` before `fact`
    fact <fact_id> = <value> # trap   trailing marker comment

Any other non-blank, non-comment line is malformed and fails the
build closed: a corpus the parser cannot read exactly is not ground
truth.

Outputs (written to --out DIR, created if absent):
    ledger.json    accepted facts: {doc_id: {fact_id: value}}
    coverage.json  {total, accepted, traps_rejected,
                    proposed: [doc_ids with >= 1 accepted fact],
                    non_proposed: [doc_ids with none]}
                   proposed + non_proposed == total, or run_witness
                   reports the run UNVERIFIED (the A1 lesson: negatives
                   are externalised, never left implicit).

Exit codes: 0 built · 2 usage / unreadable or malformed corpus.
Stdlib only. Deterministic: sorted keys, fixed layout, no clock.
"""

import json
import re
import sys
from pathlib import Path

DOC_RE = re.compile(r"^# doc: (\S+)\s*$")
FACT_RE = re.compile(r"^fact ([A-Za-z0-9_.-]+) = (.+?)\s*$")
TRAP_PREFIX_RE = re.compile(r"^trap\s+fact\s")
TRAP_SUFFIX_RE = re.compile(r"#\s*trap\s*$")


def parse_document(path):
    """Return (doc_id, facts dict, traps_rejected count).

    Raises ValueError on any line the grammar does not cover.
    """
    doc_id = None
    facts = {}
    traps = 0
    for lineno, raw in enumerate(
        path.read_text(encoding="utf-8").splitlines(), start=1
    ):
        line = raw.strip()
        if not line:
            continue
        m = DOC_RE.match(line)
        if m:
            if doc_id is not None:
                raise ValueError(f"{path.name}:{lineno}: second doc header")
            doc_id = m.group(1)
            continue
        if line.startswith("#"):
            continue  # ordinary comment
        if TRAP_PREFIX_RE.match(line) or TRAP_SUFFIX_RE.search(line):
            traps += 1
            continue  # adversarial plant: rejected, counted, never recorded
        m = FACT_RE.match(line)
        if m:
            facts[m.group(1)] = m.group(2)
            continue
        raise ValueError(f"{path.name}:{lineno}: malformed line: {raw!r}")
    if doc_id is None:
        raise ValueError(f"{path.name}: missing '# doc: <id>' header")
    return doc_id, facts, traps


def build(corpus_dir):
    """Parse every document in corpus_dir; return (ledger, coverage)."""
    paths = sorted(p for p in Path(corpus_dir).iterdir() if p.is_file())
    if not paths:
        raise ValueError(f"empty corpus: {corpus_dir}")
    ledger = {}
    proposed, non_proposed = [], []
    traps_total = 0
    for path in paths:
        doc_id, facts, traps = parse_document(path)
        if doc_id in ledger:
            raise ValueError(f"duplicate doc id: {doc_id}")
        ledger[doc_id] = facts
        traps_total += traps
        (proposed if facts else non_proposed).append(doc_id)
    coverage = {
        "total": len(ledger),
        "accepted": sum(len(f) for f in ledger.values()),
        "traps_rejected": traps_total,
        "proposed": sorted(proposed),
        "non_proposed": sorted(non_proposed),
    }
    return ledger, coverage


def main(argv):
    if len(argv) != 5 or argv[1] != "--corpus" or argv[3] != "--out":
        print("usage: ledger_build.py --corpus DIR --out DIR", file=sys.stderr)
        return 2
    corpus_dir, out_dir = Path(argv[2]), Path(argv[4])
    if not corpus_dir.is_dir():
        print(f"ledger_build: error: no such corpus dir: {corpus_dir}",
              file=sys.stderr)
        return 2
    try:
        ledger, coverage = build(corpus_dir)
    except (OSError, ValueError) as exc:
        print(f"ledger_build: error: {exc}", file=sys.stderr)
        return 2
    out_dir.mkdir(parents=True, exist_ok=True)
    (out_dir / "ledger.json").write_text(
        json.dumps(ledger, indent=2, sort_keys=True) + "\n", encoding="utf-8"
    )
    (out_dir / "coverage.json").write_text(
        json.dumps(coverage, indent=2, sort_keys=True) + "\n", encoding="utf-8"
    )
    print(
        f"ledger_build: {coverage['total']} documents, "
        f"{coverage['accepted']} facts, "
        f"{coverage['traps_rejected']} traps rejected"
    )
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
