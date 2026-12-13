# Patterns

Conventions, recipes, gotchas for this repo.

- **Components present, the core decides:** the component in the
  surface `lib.rs` only holds core state and turns messages into
  core operations; every domain rule (validation, bounds,
  duplicates) lives in the core and returns its typed error.
- **Errors are model state:** the component trait has no error
  channel, so a rejected operation is recorded in the model and
  rendered by `update_view` — never unwrapped in `update`.
- **Headless tests only:** every message carries a test that drives
  `ItemsApp::apply` on a constructed model; no test initialises
  GTK or opens a window.
