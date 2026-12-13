# Patterns

Conventions, recipes, gotchas for this repo.

- **The tasks call, the core decides:** tasks in the surface `lib.rs`
  only move data between embassy-sync statics and the core store;
  every domain rule (validation, bounds, duplicates) lives in the
  core and returns its typed error.
- **One spawn site:** tasks are spawned only by `spawn_pair` from
  the `Executor::run` init closure; a second spawn of the same
  `#[task]` in one process fails (default pool size 1).
- **Guards drop before awaits:** take values out of the store mutex,
  drop the guard, then await the next primitive.
