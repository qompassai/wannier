# Framework choice — Bevy for the game scene

Why this cell is Bevy, and when to pick it.

- **ECS game engine, pure Rust.** Bevy 0.20.1 (programme census:
  `~/workspace/rust-framework-templates-20261212/CENSUS.md` row 21 —
  crates.io `"max_stable_version": "0.20.1"`, stable release dated
  2026-10-28) is a modular ECS game engine: per-entity data are
  Components, single-instance data are Resources, and behaviour is
  plain-function systems on schedules.
- **Headless by construction.** The documented minimal plugin
  group (`MinimalPlugins`) needs no window or renderer, and the
  official docs name the `default_app` feature collection as the
  baseline for headless apps that require no rendering — so the
  scene logic gates under plain `cargo test` with counted
  `App::update()` calls, and no X11/Wayland/audio system libraries
  are needed.
- **Licence.** MIT OR Apache-2.0 (census row 21) — the estate
  relies on the Apache-2.0 option; estate payload code is
  Apache-2.0.
- **Feature discipline.** The full default profile (2d+3d+ui+
  audio) and the platform collection stay off; a rendered game
  that needs a window swaps in `DefaultPlugins` deliberately and
  records the change.
- **Not this cell:** a desktop GUI app (the egui cell); a web app
  (the Leptos/Yew/Dioxus/Sycamore cells); an HTTP service (the
  Axum/Warp cells); an MCP server (the rmcp cells).
