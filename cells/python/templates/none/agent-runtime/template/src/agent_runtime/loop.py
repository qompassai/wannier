"""The bounded planner -> coder -> reviewer loop (flow's shape).

One round is: planner writes a plan, coder writes code against the
plan, the operator-approved check step runs (only when the operator
approves that round's check), reviewer approves or sends the work
back with a reason. The loop is bounded by ``max_rounds`` — a
reviewer that never approves produces an ``EXHAUSTED`` result, not
an infinite loop. Failure at any step leaves the runtime's artifact
store holding only the artifacts of completed steps.
"""

from __future__ import annotations

from dataclasses import dataclass, field
from enum import StrEnum
from typing import TYPE_CHECKING

from agent_runtime.errors import ValidationError
from agent_runtime.model import ModelBackend, bound_response, validate_call

if TYPE_CHECKING:
    from collections.abc import Callable

    from agent_runtime.runtime import SafeRuntime

MAX_TASK_CHARS: int = 4_096
MAX_ROUNDS_LIMIT: int = 8
MAX_PLAN_STEPS: int = 16
DEFAULT_MAX_ROUNDS: int = 3


class RunStatus(StrEnum):
    """Terminal state of a loop run."""

    APPROVED = "approved"
    EXHAUSTED = "exhausted"


@dataclass(frozen=True)
class RoundRecord:
    """What one round produced."""

    round_index: int
    plan: str
    code: str
    check_name: str | None
    verdict: str


@dataclass(frozen=True)
class RunResult:
    """The loop's stable result shape."""

    status: RunStatus
    task: str
    rounds: tuple[RoundRecord, ...] = field(default_factory=tuple)

    @property
    def final_code(self) -> str | None:
        """The approved code, or ``None`` when the run exhausted."""
        if self.status is RunStatus.APPROVED and self.rounds:
            return self.rounds[-1].code
        return None


def _parse_plan(text: str) -> tuple[str, ...]:
    steps = tuple(line.strip() for line in text.splitlines() if line.strip())
    if not steps:
        raise ValidationError("planner produced an empty plan")
    if len(steps) > MAX_PLAN_STEPS:
        raise ValidationError(f"plan of {len(steps)} steps exceeds MAX_PLAN_STEPS={MAX_PLAN_STEPS}")
    return steps


def run_loop(
    task: str,
    backend: ModelBackend,
    runtime: SafeRuntime,
    *,
    max_rounds: int = DEFAULT_MAX_ROUNDS,
    approve_check: Callable[[int, str], bool] | None = None,
    check_name: str | None = None,
) -> RunResult:
    """Run the bounded loop for ``task`` and return its result.

    ``approve_check`` is the operator's per-round gate for the check
    step: when it is ``None`` or returns ``False``, no check runs
    that round. When it approves and ``check_name`` names an
    approved check, the runtime runs it; a failing check raises
    ``CheckFailedError`` and ends the run (fail-closed: unverified
    code never reaches the reviewer as if checked).

    Raises:
        ValidationError: task or ``max_rounds`` outside the bounds.
        BackendError: a backend response was empty or oversize.
        CheckNotApprovedError: an approved round named a check the
            runtime does not allow.

    """
    if not task or not task.strip():
        raise ValidationError("task must be non-empty")
    if len(task) > MAX_TASK_CHARS:
        raise ValidationError(f"task of {len(task)} chars exceeds MAX_TASK_CHARS={MAX_TASK_CHARS}")
    if type(max_rounds) is not int or not 1 <= max_rounds <= MAX_ROUNDS_LIMIT:
        raise ValidationError(f"max_rounds must be an int in [1, {MAX_ROUNDS_LIMIT}]")

    records: list[RoundRecord] = []
    feedback = ""
    for round_index in range(1, max_rounds + 1):
        plan_prompt = task if not feedback else f"{task}\nReviewer feedback: {feedback}"
        validate_call("planner", plan_prompt)
        plan_text = bound_response("planner", backend.complete("planner", plan_prompt))
        steps = _parse_plan(plan_text)
        runtime.put_artifact(f"plan-{round_index}", plan_text)

        code_prompt = "Plan:\n" + "\n".join(steps)
        validate_call("coder", code_prompt)
        code = bound_response("coder", backend.complete("coder", code_prompt))
        runtime.put_artifact(f"code-{round_index}", code)

        ran_check: str | None = None
        check_feedback = ""
        if (
            check_name is not None
            and approve_check is not None
            and approve_check(round_index, code)
        ):
            runtime.run_check(check_name)
            ran_check = check_name

        verdict = bound_response("reviewer", backend.complete("reviewer", code))
        records.append(
            RoundRecord(
                round_index=round_index,
                plan=plan_text,
                code=code,
                check_name=ran_check,
                verdict=verdict,
            )
        )
        if verdict.strip() == "APPROVE":
            return RunResult(status=RunStatus.APPROVED, task=task, rounds=tuple(records))
        feedback = verdict.strip() or check_feedback
    return RunResult(status=RunStatus.EXHAUSTED, task=task, rounds=tuple(records))
