# Patterns

Conventions, recipes, gotchas for this repo.

- **The view renders, the core decides:** `view` in the surface
  `lib.rs` only reads core state and turns it into widgets; every
  domain rule (validation, bounds, duplicates) lives in the core
  and returns its typed error, which the surface records as app
  state and shows.
- **Messages are the only mutation path:** every user action is a
  `Message` variant consumed by `update`; tests replay the same
  messages the widgets produce (via the `iced_test` Simulator), so
  the tested path is the shipped path.
- **Headless tests only:** every app behaviour carries a test that
  drives `update` or simulates the view; no test opens a window or
  starts the runtime.
