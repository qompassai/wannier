"""Model backend interface and the deterministic fake backend.

The runtime never talks to a network model directly: it depends on
the :class:`ModelBackend` protocol only. ``FakeBackend`` is the
backend of record for tests and demos — it is deterministic (same
task in, same text out), performs no I/O, and lets the whole
planner -> coder -> reviewer loop run end-to-end with no network.
A real backend implements the same protocol and is injected by the
operator's entry point, never constructed inside the loop.
"""

from __future__ import annotations

from typing import Protocol

from agent_runtime.errors import BackendError, ValidationError

MAX_RESPONSE_CHARS: int = 16_384
MAX_PROMPT_CHARS: int = 8_192

ROLES: tuple[str, ...] = ("planner", "coder", "reviewer")


class ModelBackend(Protocol):
    """One completion call.

    Implementations must be side-effect free with respect to the
    runtime: return text, or raise BackendError.
    """

    def complete(self, role: str, prompt: str) -> str:
        """Return the completion for ``role`` given ``prompt``.

        Raises:
            ValidationError: role or prompt outside the bounds.
            BackendError: the backend could not produce a response.

        """
        ...


def validate_call(role: str, prompt: str) -> None:
    """Shared boundary check every backend call passes through."""
    if role not in ROLES:
        raise ValidationError(f"unknown role: {role!r} (expected one of {ROLES})")
    if not prompt or not prompt.strip():
        raise ValidationError("prompt must be non-empty")
    if len(prompt) > MAX_PROMPT_CHARS:
        raise ValidationError(
            f"prompt of {len(prompt)} chars exceeds MAX_PROMPT_CHARS={MAX_PROMPT_CHARS}"
        )


def bound_response(role: str, text: str) -> str:
    """Reject an empty or oversize backend response."""
    if not text or not text.strip():
        raise BackendError(f"{role} backend returned an empty response")
    if len(text) > MAX_RESPONSE_CHARS:
        raise BackendError(
            f"{role} response of {len(text)} chars exceeds MAX_RESPONSE_CHARS={MAX_RESPONSE_CHARS}"
        )
    return text


class FakeBackend:
    """Deterministic, network-free backend in flow's shape.

    - planner: turns the task's first line into a two-step plan.
    - coder: emits a small, real Python function for the task slug.
    - reviewer: approves code that defines a function and contains
      no banned marker (``TODO`` / ``FIXME``); otherwise asks for a
      revision with a specific reason.
    """

    def complete(self, role: str, prompt: str) -> str:
        """Return the deterministic completion for ``role``."""
        validate_call(role, prompt)
        if role == "planner":
            return bound_response(role, self._plan(prompt))
        if role == "coder":
            return bound_response(role, self._code(prompt))
        return bound_response(role, self._review(prompt))

    @staticmethod
    def _plan(prompt: str) -> str:
        first_line = prompt.strip().splitlines()[0]
        return f"1. Implement: {first_line}\n2. Verify the implementation with a check"

    @staticmethod
    def _code(prompt: str) -> str:
        slug = "answer"
        for token in prompt.replace(":", " ").split():
            cleaned = "".join(ch for ch in token.lower() if ch.isalnum() or ch == "_")
            if cleaned and not cleaned[0].isdigit():
                slug = cleaned
                break
        return (
            f"def {slug}() -> str:\n"
            f'    """Deterministic fake-backend implementation."""\n'
            f'    return "{slug}"\n'
        )

    @staticmethod
    def _review(prompt: str) -> str:
        if "TODO" in prompt or "FIXME" in prompt:
            return "REVISE: remove TODO/FIXME markers before approval"
        if "def " not in prompt:
            return "REVISE: submission defines no function"
        return "APPROVE"
