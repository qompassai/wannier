"""Domain exceptions for the agent runtime.

Every expected failure raises one of these precise types; callers
catch the layer they can interpret. Programmer invariants use
``assert`` instead (and are never the only guard on external input).
"""


class AgentRuntimeError(Exception):
    """Base class for every domain error raised by this package."""


class ValidationError(AgentRuntimeError):
    """External input failed validation (task text, bounds, names)."""


class BackendError(AgentRuntimeError):
    """A model backend returned an unusable response."""


class CheckNotApprovedError(AgentRuntimeError):
    """A check was requested that the operator never approved."""


class CheckFailedError(AgentRuntimeError):
    """An approved check ran and reported failure."""
