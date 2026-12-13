# Patterns

Conventions, recipes, gotchas for this repo.

- **Handlers are thin:** extract, call the core, map the result.
  Core errors become Loco errors in exactly one function
  (`map_core_error` in the controller) — validation to 400, missing
  resource to 404.
- **One mapping for state:** the DB-free template shares one core
  store per process behind a `Mutex`; request tests are `#[serial]`
  because they share it. A DB-backed service replaces the store with
  SeaORM models reached through `AppContext`.
