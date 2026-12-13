# Patterns

Conventions, recipes, gotchas for this repo.

- **The core decides, the surface draws:** `GameApp::step_frame`
  only delegates to the core's transition; `draw` reads core state
  and mutates nothing. Every game rule (validation, bounds,
  lifetimes) lives in the core and returns its typed error.
- **Errors are app state:** the loop has no error channel, so a
  rejected operation is recorded in `last_error` and rendered —
  never unwrapped in the loop.
- **Headless tests only:** every behaviour carries a test that
  drives `GameApp::step_frame` and asserts on core state; no test
  opens the loop or a window.
