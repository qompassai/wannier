"""Validation tests: the loop's documented behaviour on good input."""

from __future__ import annotations

import sys
from typing import TYPE_CHECKING

from agent_runtime import FakeBackend, RunStatus, SafeRuntime, run_loop
from agent_runtime.cli import main

if TYPE_CHECKING:
    import pytest


def test_loop_approves_fake_backend_task_in_one_round() -> None:
    result = run_loop("Write a greeting function", FakeBackend(), SafeRuntime())
    assert result.status is RunStatus.APPROVED
    assert len(result.rounds) == 1
    assert result.final_code is not None
    assert "def " in result.final_code


def test_fake_backend_is_deterministic() -> None:
    backend = FakeBackend()
    first = run_loop("Sort a list of names", backend, SafeRuntime())
    second = run_loop("Sort a list of names", backend, SafeRuntime())
    assert first == second


def test_plan_and_code_are_stored_as_artifacts() -> None:
    runtime = SafeRuntime()
    run_loop("Write a greeting function", FakeBackend(), runtime)
    assert "Implement:" in runtime.get_artifact("plan-1")
    assert "def " in runtime.get_artifact("code-1")


def test_approved_check_runs_when_operator_approves() -> None:
    runtime = SafeRuntime(approved_checks={"unit": [sys.executable, "-c", "raise SystemExit(0)"]})
    result = run_loop(
        "Write a greeting function",
        FakeBackend(),
        runtime,
        approve_check=lambda _round, _code: True,
        check_name="unit",
    )
    assert result.status is RunStatus.APPROVED
    assert result.rounds[0].check_name == "unit"


def test_check_is_skipped_when_operator_does_not_approve() -> None:
    runtime = SafeRuntime(approved_checks={"unit": [sys.executable, "-c", "raise SystemExit(0)"]})
    result = run_loop(
        "Write a greeting function",
        FakeBackend(),
        runtime,
        approve_check=lambda _round, _code: False,
        check_name="unit",
    )
    assert result.rounds[0].check_name is None


def test_revision_feedback_reaches_the_next_round() -> None:
    class ReviseOnceBackend(FakeBackend):
        def __init__(self) -> None:
            self.review_calls = 0

        def complete(self, role: str, prompt: str) -> str:
            if role == "reviewer":
                self.review_calls += 1
                if self.review_calls == 1:
                    return "REVISE: tighten the docstring"
            return super().complete(role, prompt)

    result = run_loop("Write a greeting function", ReviseOnceBackend(), SafeRuntime())
    assert result.status is RunStatus.APPROVED
    assert len(result.rounds) == 2


def test_cli_main_approves_and_returns_zero(capsys: pytest.CaptureFixture[str]) -> None:
    exit_code = main(["Write a greeting function"])
    captured = capsys.readouterr()
    assert exit_code == 0
    assert "status: approved" in captured.out
