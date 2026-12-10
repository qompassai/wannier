# Rules — plain-Python agent runtime

The cell's discipline as small, individually-referenced,
severity-tagged rule entries (TEMPLATE-STANDARD §6 format). Each
rule names the payload mechanism that enforces it; a rule with no
mechanism is a wish, and none are listed.

## Rule py-agent-1 — Bound every loop (Severity: critical)

The planner -> coder -> reviewer loop runs at most `max_rounds`
rounds (default 3, hard limit `MAX_ROUNDS_LIMIT = 8`, enforced in
`loop.run_loop`). A reviewer that never approves produces an
`EXHAUSTED` result. An unbounded agent loop is a runaway-cost and
runaway-side-effect defect, not a style issue.

## Rule py-agent-2 — No framework, no runtime dependency (Severity: high)

The rendered project's `[project] dependencies` is empty and the
interpreter is CPython 3.14 stdlib only. Plain Python is the cell's
claim; a runtime dependency lands only with a stated reason in the
project's CHANGELOG and a pin in `pyproject.toml`.

## Rule py-agent-3 — Checks run only from the operator allowlist (Severity: critical)

`SafeRuntime.run_check` executes argv arrays copied from the
operator's allowlist at construction, with `shell=False`, a
timeout (`CHECK_TIMEOUT_S`), and bounded captured output. A name
outside the allowlist raises `CheckNotApprovedError` before any
process starts. Model output never becomes a command line.

## Rule py-agent-4 — The operator approves each round's check (Severity: high)

A check runs in a round only when the operator's `approve_check`
callable approves that round and the code it produced. Approval is
per-round and per-code, never a standing "run anything" grant.

## Rule py-agent-5 — Backends are injected, never constructed by the loop (Severity: medium)

The loop depends on the `ModelBackend` protocol only.
`FakeBackend` is the deterministic reference implementation used
by tests, the CLI, and the smoke script; a real backend is built
at the entry point and passed in. The loop contains no provider
names, no API keys, and no network code.

## Rule py-agent-6 — Fail closed on check failure (Severity: high)

A failing or timed-out approved check raises `CheckFailedError`
and ends the run. Unchecked code is never presented to the
reviewer as if it had passed; "the check failed but the code
looked fine" is not a state this runtime has.

## Rule py-agent-7 — The flake is the environment of record (Severity: medium)

`flake.nix` provides CPython 3.14 + the pinned dev tools (ruff
0.17.6, pytest 9.2.0). The PEP 735 dev group in `pyproject.toml`
and the PEP 723 block in `scripts/smoke.py` name the same pins for
non-Nix readers; where any of them disagrees with the flake, the
flake wins and the metadata is the defect. No venv, no pip
installs into the environment.

## Rule py-agent-8 — Tests split validation / adversarial (Severity: medium)

`tests/test_validation.py` proves the documented behaviour on
good input; `tests/test_adversarial.py` attacks it — oversize
tasks and responses, unapproved and metacharacter check names,
allowlist widening by dict mutation, reviewers that never
approve. A behaviour with no adversarial test is unfinished.
