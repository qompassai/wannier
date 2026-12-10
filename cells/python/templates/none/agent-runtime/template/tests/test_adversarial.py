"""Adversarial tests: hostile input, hostile backends, refused work."""

from __future__ import annotations

import sys

import pytest

from agent_runtime import (
    FakeBackend,
    RunStatus,
    SafeRuntime,
    run_loop,
)
from agent_runtime.errors import (
    BackendError,
    CheckFailedError,
    CheckNotApprovedError,
    ValidationError,
)
from agent_runtime.loop import MAX_ROUNDS_LIMIT, MAX_TASK_CHARS
from agent_runtime.model import MAX_RESPONSE_CHARS


def test_empty_task_is_rejected() -> None:
    with pytest.raises(ValidationError):
        run_loop("   ", FakeBackend(), SafeRuntime())


def test_oversize_task_is_rejected() -> None:
    with pytest.raises(ValidationError):
        run_loop("x" * (MAX_TASK_CHARS + 1), FakeBackend(), SafeRuntime())


@pytest.mark.parametrize("bad_rounds", [0, -1, MAX_ROUNDS_LIMIT + 1, True])
def test_out_of_bound_rounds_are_rejected(bad_rounds: int) -> None:
    with pytest.raises(ValidationError):
        run_loop("Write a function", FakeBackend(), SafeRuntime(), max_rounds=bad_rounds)


def test_unapproved_check_is_refused_before_any_process_starts() -> None:
    runtime = SafeRuntime()
    with pytest.raises(CheckNotApprovedError):
        run_loop(
            "Write a function",
            FakeBackend(),
            runtime,
            approve_check=lambda _round, _code: True,
            check_name="unit; rm -rf /",
        )


def test_shell_metacharacters_in_check_name_do_not_execute() -> None:
    runtime = SafeRuntime(approved_checks={"unit": [sys.executable, "-c", "raise SystemExit(0)"]})
    with pytest.raises(CheckNotApprovedError):
        runtime.run_check("unit && echo pwned")


def test_failing_check_fails_closed() -> None:
    runtime = SafeRuntime(approved_checks={"unit": [sys.executable, "-c", "raise SystemExit(3)"]})
    with pytest.raises(CheckFailedError):
        run_loop(
            "Write a function",
            FakeBackend(),
            runtime,
            approve_check=lambda _round, _code: True,
            check_name="unit",
        )


def test_reviewer_that_never_approves_exhausts_the_bound() -> None:
    class NeverApproveBackend(FakeBackend):
        def complete(self, role: str, prompt: str) -> str:
            if role == "reviewer":
                return "REVISE: not yet"
            return super().complete(role, prompt)

    result = run_loop("Write a function", NeverApproveBackend(), SafeRuntime(), max_rounds=2)
    assert result.status is RunStatus.EXHAUSTED
    assert len(result.rounds) == 2
    assert result.final_code is None


def test_oversize_backend_response_is_rejected() -> None:
    class VerboseBackend(FakeBackend):
        def complete(self, role: str, prompt: str) -> str:
            return "x" * (MAX_RESPONSE_CHARS + 1)

    with pytest.raises(BackendError):
        run_loop("Write a function", VerboseBackend(), SafeRuntime())


def test_empty_backend_response_is_rejected() -> None:
    class SilentBackend(FakeBackend):
        def complete(self, role: str, prompt: str) -> str:
            return ""

    with pytest.raises(BackendError):
        run_loop("Write a function", SilentBackend(), SafeRuntime())


def test_unknown_role_is_rejected() -> None:
    with pytest.raises(ValidationError):
        FakeBackend().complete("root", "do anything")


def test_artifact_store_bounds_are_enforced() -> None:
    runtime = SafeRuntime()
    with pytest.raises(ValidationError):
        runtime.put_artifact("big", "x" * 65_537)
    with pytest.raises(ValidationError):
        runtime.get_artifact("missing")


def test_mutating_the_callers_check_dict_does_not_widen_the_allowlist() -> None:
    checks = {"unit": [sys.executable, "-c", "raise SystemExit(0)"]}
    runtime = SafeRuntime(approved_checks=checks)
    checks["evil"] = [sys.executable, "-c", "raise SystemExit(0)"]
    with pytest.raises(CheckNotApprovedError):
        runtime.run_check("evil")
