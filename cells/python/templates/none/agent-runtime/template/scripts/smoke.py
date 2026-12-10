# /// script
# requires-python = ">=3.14,<3.15"
# dependencies = []
# ///
"""Single-file smoke surface (PEP 723): run the loop end-to-end.

The inline metadata is the script's contract — stdlib only, CPython
3.14 — and the Nix flake remains the environment of record; where
the two disagree, the flake wins. Run from the project root:

    python scripts/smoke.py "Write a greeting function"

Exits 0 when the fake-backend loop approves, 1 when it exhausts,
2 on a validation error. No network is touched.
"""

from __future__ import annotations

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent / "src"))

from agent_runtime import FakeBackend, SafeRuntime, run_loop
from agent_runtime.errors import AgentRuntimeError


def main(argv: list[str]) -> int:
    """Run one loop for the argv task and print the verdict trail."""
    task = argv[1] if len(argv) > 1 else "Write a greeting function"
    try:
        result = run_loop(task, FakeBackend(), SafeRuntime())
    except AgentRuntimeError as exc:
        print(f"error: {exc}", file=sys.stderr)
        return 2
    for record in result.rounds:
        print(f"round {record.round_index}: {record.verdict.strip()}")
    print(f"status: {result.status.value}")
    return 0 if result.final_code is not None else 1


if __name__ == "__main__":
    raise SystemExit(main(sys.argv))
