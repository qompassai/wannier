# Patterns

Conventions, recipes, gotchas for this repo.

- **The widget tree reads, the core decides:** `render` in the
  surface `lib.rs` only reads core state and turns it into widgets;
  every domain rule (validation, bounds, duplicates) lives in the
  core and returns its typed error.
- **One validation path:** the event loop and the tests both call
  `TuiApp::add_draft`; validation is never re-implemented inside a
  draw closure.
- **Headless tests only:** every frame state carries a test through
  a `TestBackend` terminal asserting on buffer contents; no test
  opens a real terminal.
