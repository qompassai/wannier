"""Command-line entry point: run the loop once, with the fake backend.

No network, no model account: the CLI wires ``FakeBackend`` into the
loop so a fresh render demonstrates the full planner -> coder ->
reviewer shape end-to-end. A real deployment replaces the backend
construction here — the loop and runtime do not change.
"""

from __future__ import annotations

import argparse
import sys

from agent_runtime.errors import AgentRuntimeError
from agent_runtime.loop import DEFAULT_MAX_ROUNDS, run_loop
from agent_runtime.model import FakeBackend
from agent_runtime.runtime import SafeRuntime


def build_parser() -> argparse.ArgumentParser:
    """Build the CLI argument parser (kept separate for testing)."""
    parser = argparse.ArgumentParser(
        prog="agent-runtime",
        description="Bounded planner -> coder -> reviewer loop (fake backend, no network).",
    )
    parser.add_argument("task", help="the task for the loop, in one line")
    parser.add_argument(
        "--max-rounds",
        type=int,
        default=DEFAULT_MAX_ROUNDS,
        help=f"round bound (default {DEFAULT_MAX_ROUNDS})",
    )
    return parser


def main(argv: list[str] | None = None) -> int:
    """Run one loop for the CLI task. Returns a process exit code."""
    args = build_parser().parse_args(argv)
    runtime = SafeRuntime()
    try:
        result = run_loop(args.task, FakeBackend(), runtime, max_rounds=args.max_rounds)
    except AgentRuntimeError as exc:
        print(f"error: {exc}", file=sys.stderr)
        return 2
    for record in result.rounds:
        print(f"round {record.round_index}: verdict {record.verdict.strip()}")
    print(f"status: {result.status.value}")
    if result.final_code is not None:
        print("--- approved code ---")
        print(result.final_code, end="")
        return 0
    return 1


if __name__ == "__main__":
    raise SystemExit(main())
