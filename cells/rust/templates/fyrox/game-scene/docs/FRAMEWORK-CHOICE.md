# Framework choice — Fyrox for the game scene

Why this cell is Fyrox, and when to pick it.

- **A full game engine in Rust.** Fyrox 1.0.1 (programme census:
  `~/workspace/rust-framework-templates-20261212/CENSUS.md` row 23 —
  crates.io `"max_stable_version": "1.0.1"`, stable release dated
  2026-03-28) is a feature-rich 3D/2D game engine: scene graph,
  PBR renderer, physics, audio, animation, UI, editor, and a
  plugin system where the game itself is a plugin to the engine.
- **Headless at scene-graph level.** A `Scene` is plain data: a
  test builds one with `Scene::new()`, adds nodes with builders,
  runs `Scene::update(frame_size, dt, switches)`, and asserts on
  the graph — no window, no graphics context, no `Executor::run`.
  That is exactly the estate's headless gate shape; the engine
  route exists for the real game binary (`main.rs`).
- **Licence.** MIT (census row 23); estate payload code is
  Apache-2.0.
- **Feature discipline.** Fyrox 1.0.1 has 4 feature flags; the
  surface takes the defaults only (the `fyrox-impl` static
  route). `dylib` (the dynamic-engine linking model) and
  `mesh_analysis` stay off.
- **Not this cell:** a desktop GUI app (the egui/Iced cells); a
  web app (the Leptos/Yew/Dioxus/Sycamore cells); an HTTP service
  (the Axum/Warp cells); an MCP server (the rmcp cells).
