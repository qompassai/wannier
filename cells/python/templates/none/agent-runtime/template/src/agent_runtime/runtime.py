"""The shared safe runtime the loop's roles run over.

One owner for every side effect the loop may cause:

- **Checks** are subprocesses from an operator-approved allowlist
  only. A check name not in the allowlist is refused before any
  process starts. Every run uses an argv array with ``shell=False``,
  an explicit timeout, and bounded captured output.
- **Artifacts** are an in-memory, size-bounded store the roles use
  to hand work to each other (plan -> code -> verdict).

Nothing in this module starts a process or touches the filesystem
at import time.
"""

from __future__ import annotations

import subprocess
from dataclasses import dataclass

from agent_runtime.errors import (
    CheckFailedError,
    CheckNotApprovedError,
    ValidationError,
)

MAX_ARTIFACTS: int = 64
MAX_ARTIFACT_CHARS: int = 65_536
MAX_CHECK_OUTPUT_CHARS: int = 8_192
CHECK_TIMEOUT_S: float = 30.0


@dataclass(frozen=True)
class CheckResult:
    """Outcome of one approved check run."""

    name: str
    returncode: int
    output: str


class SafeRuntime:
    """Bounded check runner + artifact store, owned by one caller.

    ``approved_checks`` maps a check name to its exact argv. The
    mapping is copied at construction; later mutation of the
    caller's dict does not widen what may run.
    """

    def __init__(self, approved_checks: dict[str, list[str]] | None = None) -> None:
        """Copy the operator's allowlist; validate every entry."""
        checks = approved_checks if approved_checks is not None else {}
        for name, argv in checks.items():
            if not name or not argv or not all(isinstance(part, str) and part for part in argv):
                raise ValidationError(f"approved check {name!r} must map to a non-empty argv")
        self._approved_checks: dict[str, tuple[str, ...]] = {
            name: tuple(argv) for name, argv in checks.items()
        }
        self._artifacts: dict[str, str] = {}

    @property
    def approved_check_names(self) -> tuple[str, ...]:
        """Names the operator approved, sorted for deterministic display."""
        return tuple(sorted(self._approved_checks))

    def run_check(self, name: str) -> CheckResult:
        """Run the approved check ``name`` exactly as configured.

        Raises:
            CheckNotApprovedError: ``name`` is not in the allowlist.
            CheckFailedError: the check exited non-zero or timed out.

        """
        argv = self._approved_checks.get(name)
        if argv is None:
            raise CheckNotApprovedError(
                f"check {name!r} is not operator-approved (approved: {self.approved_check_names})"
            )
        try:
            proc = subprocess.run(  # noqa: S603 - argv from the operator allowlist only
                list(argv),
                capture_output=True,
                check=False,
                shell=False,
                text=True,
                timeout=CHECK_TIMEOUT_S,
            )
        except subprocess.TimeoutExpired as exc:
            raise CheckFailedError(
                f"check {name!r} exceeded CHECK_TIMEOUT_S={CHECK_TIMEOUT_S}"
            ) from exc
        except OSError as exc:
            raise CheckFailedError(f"check {name!r} failed to launch: {exc}") from exc
        output = (proc.stdout + proc.stderr)[:MAX_CHECK_OUTPUT_CHARS]
        if proc.returncode != 0:
            raise CheckFailedError(
                f"check {name!r} exited {proc.returncode}: {output.strip()[:200]}"
            )
        return CheckResult(name=name, returncode=proc.returncode, output=output)

    def put_artifact(self, key: str, text: str) -> None:
        """Store ``text`` under ``key`` within the store's bounds."""
        if not key:
            raise ValidationError("artifact key must be non-empty")
        if len(text) > MAX_ARTIFACT_CHARS:
            raise ValidationError(
                f"artifact of {len(text)} chars exceeds MAX_ARTIFACT_CHARS={MAX_ARTIFACT_CHARS}"
            )
        if key not in self._artifacts and len(self._artifacts) >= MAX_ARTIFACTS:
            raise ValidationError(f"artifact store is full (MAX_ARTIFACTS={MAX_ARTIFACTS})")
        self._artifacts[key] = text

    def get_artifact(self, key: str) -> str:
        """Return the artifact stored under ``key``.

        Raises:
            ValidationError: no artifact under ``key``.

        """
        try:
            return self._artifacts[key]
        except KeyError:
            raise ValidationError(f"no artifact stored under {key!r}") from None
