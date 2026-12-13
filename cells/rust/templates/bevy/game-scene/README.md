# bevy/game-scene — Rust × Bevy game-scene template

A wannier cell that renders the estate's Bevy game scene: a Cargo
workspace in the core/surface shape — `bevy-game-scene-core`, a
framework-free validated, bounded in-memory item store, and
`bevy-game-scene-surface`, the only crate that depends on Bevy
(`bevy = "=0.20.1"`, default-features off, the documented headless
`default_app` collection).

- **Use-case:** `game-scene` — a `GameScenePlugin` holding the core
  store in a `StoreResource`, with a sync system (Update schedule)
  that spawns one entity per validated item, exercised headlessly
  through `MinimalPlugins` and counted `App::update()` calls.
- **Questions:** `project_name`, `project_description`, `account`
  (qompassai | ntranch).
- **Gates:** the rendered workspace builds and tests headlessly
  (`cargo build --locked` + `cargo test --locked`); the surface
  tests assert on ECS world state after counted updates (no
  window, no renderer, no GPU); the core crate's manifest names
  no framework dependency (grep gate). The payload is the ardor
  scaffold `ardor/scaffolds/bevy-game-scene/` rendered as a
  template — the scaffold is the proven tree, this cell is its
  renderable form.
- **Licence:** payload code Apache-2.0; Bevy is MIT OR Apache-2.0
  (census of record: CENSUS.md row 21) — see
  `docs/FRAMEWORK-CHOICE.md`.

Framework-choice note: `docs/FRAMEWORK-CHOICE.md`.
