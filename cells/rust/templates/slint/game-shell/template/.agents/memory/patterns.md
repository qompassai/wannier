# Patterns

Conventions, recipes, gotchas for this repo.

- **Properties in, callbacks out:** after any core mutation, re-push
  every property from core state (`push_state` in `main.rs`); user
  intent enters only as a `.slint` callback handled in Rust.
- **Weak handles in callbacks:** closures capture `as_weak()` and
  upgrade first — never a strong component handle.
