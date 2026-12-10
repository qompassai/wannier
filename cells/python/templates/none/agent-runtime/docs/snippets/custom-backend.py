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
