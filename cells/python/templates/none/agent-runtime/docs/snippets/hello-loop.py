"""Hello surface: run the bounded loop once with the fake backend."""

from agent_runtime import FakeBackend, SafeRuntime, run_loop


def main() -> int:
    result = run_loop("Write a greeting function", FakeBackend(), SafeRuntime())
    print(f"status: {result.status.value}")
    print(result.final_code, end="")
    return 0 if result.status.value == "approved" else 1


if __name__ == "__main__":
    raise SystemExit(main())
