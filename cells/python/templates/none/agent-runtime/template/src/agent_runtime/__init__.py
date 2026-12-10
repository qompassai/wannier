"""agent_runtime — a bounded planner -> coder -> reviewer loop.

Stdlib-only. The public surface is the loop (:func:`run_loop`), the
safe runtime (:class:`SafeRuntime`), and the backend protocol
(:class:`ModelBackend` with :class:`FakeBackend` as the deterministic
reference implementation).
"""

from agent_runtime.errors import (
    AgentRuntimeError,
    BackendError,
    CheckFailedError,
    CheckNotApprovedError,
    ValidationError,
)
from agent_runtime.loop import RunResult, RunStatus, run_loop
from agent_runtime.model import FakeBackend, ModelBackend
from agent_runtime.runtime import CheckResult, SafeRuntime

__all__ = [
    "AgentRuntimeError",
    "BackendError",
    "CheckFailedError",
    "CheckNotApprovedError",
    "CheckResult",
    "FakeBackend",
    "ModelBackend",
    "RunResult",
    "RunStatus",
    "SafeRuntime",
    "ValidationError",
    "run_loop",
]

__version__ = "0.1.0"
