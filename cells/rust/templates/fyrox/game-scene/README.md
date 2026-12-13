# fyrox/game-scene — Rust × Fyrox game-scene template

A wannier cell that renders the estate's Fyrox game scene: a Cargo
workspace in the core/surface shape — `fyrox-game-scene-core`, a
framework-free validated, bounded in-memory item store, and
`fyrox-game-scene-surface`, the only crate that depends on Fyrox
(`fyrox = "=1.0.1"`).

- **Use-case:** `game-scene` — a `GameScene` whose Fyrox `Scene`
  node graph mirrors the core store (one named pivot node per
  item), driven by a plugin-shaped `SceneController` implementing
  the documented `Plugin` trait, exercised headlessly at
  scene-graph level (`Scene::new`, builders, `Scene::update` —
  no engine window).
- **Questions:** `project_name`, `project_description`, `account`
  (qompassai | ntranch).
- **Gates:** the rendered workspace builds and tests headlessly
  (`cargo build --locked` + `cargo test --locked`); the surface
  tests construct scenes without an engine window and assert on
  node state; the core crate's manifest names no framework
  dependency (grep gate). The payload is the ardor scaffold
  `ardor/scaffolds/fyrox-game-scene/` rendered as a template — the
  scaffold is the proven tree, this cell is its renderable form.
- **Licence:** payload code Apache-2.0; Fyrox is MIT
  (census of record: CENSUS.md row 23) — see
  `docs/FRAMEWORK-CHOICE.md`.

Framework-choice note: `docs/FRAMEWORK-CHOICE.md`.
