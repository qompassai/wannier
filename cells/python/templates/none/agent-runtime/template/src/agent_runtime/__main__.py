"""``python -m agent_runtime`` — delegates to the CLI."""

from agent_runtime.cli import main

if __name__ == "__main__":
    raise SystemExit(main())
