# Patterns

Conventions, recipes, gotchas for this repo.

- **The scene reads, the core decides:** the surface `lib.rs` only
  projects core state into the graph; every domain rule (validation,
  bounds, duplicates) lives in the core and returns its typed error.
- **One sync path:** the engine-driven plugin and the tests both go
  through `SceneController::sync_and_update`; reconciliation is never
  re-implemented inside a `Plugin` method.
- **Headless tests only:** every scene state carries a test at
  scene-graph level; no test opens a window or runs an `Executor`.
