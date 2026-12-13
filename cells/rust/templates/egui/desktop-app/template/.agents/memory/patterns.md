# Patterns

Conventions, recipes, gotchas for this repo.

- **The panel reads, the core decides:** the panel content in the
  surface `lib.rs` only reads core state and turns it into widgets;
  every domain rule (validation, bounds, duplicates) lives in the
  core and returns its typed error.
- **One validation path:** the add button and the tests both call
  `DesktopApp::add_draft`; validation is never re-implemented
  inside a widget closure.
- **Headless tests only:** every panel state carries a test through
  `Context::run_ui` with `RawInput::default()`; no test opens a
  window or needs a GPU.
