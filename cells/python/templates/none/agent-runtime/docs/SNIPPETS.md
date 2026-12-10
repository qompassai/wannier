# Snippets

Idiomatic fragments for this template, pinned to the same versions as
the payload (CPython 3.14, stdlib only). Each snippet below is a file
under `docs/snippets/` with identical contents, and every file is a
runnable program: the snippet gate executes each one against the
pinned interpreter with the rendered project's `src/` on
`PYTHONPATH` (`PYTHONPATH=<render>/src python docs/snippets/<file>.py`,
exit 0 required) — a snippet that does not run against the pin is a
defect, on the same footing as a failing test.

The first is the task the template's own hello-surface touches; the
rest are the next things every project does next.

## Hello surface — the loop end-to-end

File: `docs/snippets/hello-loop.py`

The task the template itself touches: run the bounded loop once with the deterministic fake backend and print the approved code.

```python
"""Hello surface: run the bounded loop once with the fake backend."""

from agent_runtime import FakeBackend, SafeRuntime, run_loop


def main() -> int:
    result = run_loop("Write a greeting function", FakeBackend(), SafeRuntime())
    print(f"status: {result.status.value}")
    print(result.final_code, end="")
    return 0 if result.status.value == "approved" else 1


if __name__ == "__main__":
    raise SystemExit(main())
```

## Inject a custom backend

File: `docs/snippets/custom-backend.py`

The next thing every project does: replace the fake backend with a real one. The loop depends on the protocol only — validate and bound inside the backend, as here.

```python
"""Inject a custom backend: the loop depends on the protocol only."""

from agent_runtime import RunStatus, SafeRuntime, run_loop
from agent_runtime.model import bound_response, validate_call


class EchoBackend:
    """A minimal backend that approves any code defining a function."""

    def complete(self, role: str, prompt: str) -> str:
        validate_call(role, prompt)
        if role == "planner":
            return bound_response(role, "1. Implement the task\n2. Verify it")
        if role == "coder":
            return bound_response(role, "def answer() -> int:\n    return 42\n")
        return bound_response(role, "APPROVE" if "def " in prompt else "REVISE: no function")


def main() -> int:
    result = run_loop("Return the answer", EchoBackend(), SafeRuntime())
    print(f"status: {result.status.value}")
    return 0 if result.status is RunStatus.APPROVED else 1


if __name__ == "__main__":
    raise SystemExit(main())
```

## Operator-approved check step

File: `docs/snippets/approved-check.py`

Wire a real check (here: byte-compile the project) into the loop: allowlisted argv in the runtime, per-round approval from the operator.

```python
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
```

## Bounded exhaustion is a result

File: `docs/snippets/bounded-exhaustion.py`

A reviewer that never approves does not hang the runtime: the round bound ends the run with an `exhausted` result.

```python
"""Bounded exhaustion: a reviewer that never approves ends the run."""

from agent_runtime import FakeBackend, RunStatus, SafeRuntime, run_loop


class NeverApproveBackend(FakeBackend):
    """Fake backend whose reviewer always asks for a revision."""

    def complete(self, role: str, prompt: str) -> str:
        if role == "reviewer":
            return "REVISE: not yet"
        return super().complete(role, prompt)


def main() -> int:
    result = run_loop("Write a greeting function", NeverApproveBackend(), SafeRuntime())
    print(f"status: {result.status.value} after {len(result.rounds)} rounds")
    return 0 if result.status is RunStatus.EXHAUSTED and len(result.rounds) == 3 else 1


if __name__ == "__main__":
    raise SystemExit(main())
```

## Artifact handoff through the store

File: `docs/snippets/artifact-handoff.py`

Roles hand work to each other through `SafeRuntime`'s bounded artifact store; oversize artifacts are refused with `ValidationError`.

```python
"""Artifact handoff: roles share work through the bounded store."""

from agent_runtime import SafeRuntime
from agent_runtime.errors import ValidationError


def main() -> int:
    runtime = SafeRuntime()
    runtime.put_artifact("plan", "1. Implement\n2. Verify")
    print(runtime.get_artifact("plan").splitlines()[0])
    try:
        runtime.put_artifact("too-big", "x" * 65_537)
    except ValidationError as exc:
        print(f"refused oversize artifact: {exc}")
        return 0
    return 1


if __name__ == "__main__":
    raise SystemExit(main())
```
