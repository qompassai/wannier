"""Operator-approved check step: allowlist + per-round approval."""

import sys

from agent_runtime import FakeBackend, RunStatus, SafeRuntime, run_loop


def main() -> int:
    runtime = SafeRuntime(
        approved_checks={"compile": [sys.executable, "-m", "compileall", "-q", "src"]}
    )
    result = run_loop(
        "Write a greeting function",
        FakeBackend(),
        runtime,
        approve_check=lambda round_index, _code: round_index == 1,
        check_name="compile",
    )
    print(f"checked rounds: {[r.check_name for r in result.rounds]}")
    return 0 if result.status is RunStatus.APPROVED else 1


if __name__ == "__main__":
    raise SystemExit(main())
