# macroquad/game-loop — Rust × macroquad game-loop template

A wannier cell that renders the estate's macroquad game loop: a Cargo
workspace in the core/surface shape — `macroquad-game-loop-core`, a
framework-free validated, bounded sprite store with the per-frame
step transition, and `macroquad-game-loop-surface`, the only crate
that depends on macroquad (`macroquad = "=0.4.16"`, no optional
features).

- **Use-case:** `game-loop` — a `#[macroquad::main]` loop whose
  per-frame step delegates all state transitions to the core
  (spawn/update/cull over the core store) and only draws from core
  state, exercised headlessly by driving the factored `step_frame`
  method in tests (macroquad documents no in-process test route;
  window creation is compile-gated only).
- **Questions:** `project_name`, `project_description`, `account`
  (qompassai | ntranch).
- **Gates:** the rendered workspace builds and tests headlessly
  (`cargo build --locked` + `cargo test --locked`); the surface
  tests drive `GameApp::step_frame` with fixed deltas and assert on
  core state (no window, no GL context); the core crate's manifest
  names no framework dependency (grep gate). The payload is the
  ardor scaffold `ardor/scaffolds/macroquad-game-loop/` rendered as
  a template — the scaffold is the proven tree, this cell is its
  renderable form.
- **Licence:** payload code Apache-2.0; macroquad is MIT OR
  Apache-2.0 (census of record: CENSUS.md row 22) — see
  `docs/FRAMEWORK-CHOICE.md`.

Framework-choice note: `docs/FRAMEWORK-CHOICE.md`.
