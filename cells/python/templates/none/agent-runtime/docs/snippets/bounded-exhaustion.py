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
