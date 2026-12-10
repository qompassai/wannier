# AGENTS.md

Agent configuration for this project (rendered from the wannier
`agent-runtime` plain-Python cell).

- **Stack:** CPython 3.14, standard library only. There is no
  framework and no runtime dependency — adding one is a design
  change that needs a stated reason, not a convenience.
- **Environment of record:** `flake.nix` (`nix develop`). Never
  pip-install into a venv; the PEP 735 `dev` group in
  `pyproject.toml` names the same pinned tools the flake provides
  (pytest 9.2.0, ruff 0.17.6) for non-Nix readers.
- **Gates before claiming done:** `pytest` (validation +
  adversarial suites), `ruff check .`, `ruff format --check .` —
  all green, plus `python scripts/smoke.py` exiting 0.
- **Style:** Tiger Style Python — bounded work with named
  constants, precise domain exceptions (never a bare `except`),
  type hints on public functions, one owner per resource, no
  `eval`/`exec`/`pickle` of untrusted data, subprocess only via
  argv arrays with `shell=False` and a timeout.
- **The loop contract:** planner -> coder -> reviewer over
  `SafeRuntime`; checks run only from the operator-approved
  allowlist, and only in rounds the operator approves. The loop is
  bounded by `max_rounds`; exhaustion is a result, not an error.
