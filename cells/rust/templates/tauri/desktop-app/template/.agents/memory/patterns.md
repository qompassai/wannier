# Patterns

Conventions, recipes, gotchas for this repo.

- **Commands are adapters:** lock the managed store, make one core
  call, map the outcome. A validation written in a command body is
  invisible to core tests — rules live in the core.
- **Errors serialize:** everything a command returns, errors
  included, implements `Serialize`; the surface error type
  serializes as its message string so `invoke()` rejects with the
  core message.
- **Headless by construction:** tests build the app under the mock
  runtime and speak real IPC; if a test needs a window, the shape
  is wrong.
