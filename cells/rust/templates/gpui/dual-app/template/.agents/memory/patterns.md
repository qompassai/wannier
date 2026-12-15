# Patterns

Conventions, recipes, gotchas for this repo.

- **Presentation reads, the core decides:** each surface's
  render path only reads core state and turns it into elements
  or widgets; every domain rule (validation, bounds,
  duplicates) lives in the core and returns its typed error.
- **One validation path:** the listeners, the event loop, and
  the tests all call the same factored operations
  (`set_draft` / `add_draft` / `remove_by_id`); validation is
  never re-implemented inside a render or draw closure.
- **Parity is a gate, not a hope:** an operation added to one
  surface lands in the other surface and both parity batteries
  in the same change; `scripts/check-parity.sh` fails by name
  otherwise.
- **Headless tests only:** GPUI behaviour is asserted through
  `TestAppContext` / `VisualTestContext`, TUI frames through a
  `TestBackend` terminal asserting on buffer contents; no test
  opens a real window or terminal.
