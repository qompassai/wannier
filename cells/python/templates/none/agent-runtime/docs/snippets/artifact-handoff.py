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
