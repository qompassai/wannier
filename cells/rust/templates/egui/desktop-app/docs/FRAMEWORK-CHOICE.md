# Framework choice — egui for the desktop app

Why this cell is egui, and when to pick it.

- **Immediate mode, pure Rust.** egui 0.38.0 (programme census:
  `~/workspace/rust-framework-templates-20261212/CENSUS.md` row 14 —
  crates.io `"max_stable_version": "0.38.0"`, stable release dated
  2026-12-01) is an easy-to-use immediate-mode GUI in pure Rust:
  the whole interface is laid out each frame and a widget call
  returns that frame's interaction, so there is no retained widget
  tree to keep in sync.
- **Headless by construction.** The `Context` API needs no window:
  a test runs frames with `Context::run_ui(RawInput::default(), …)`
  and asserts on the `FullOutput` — exactly the estate's headless
  gate shape. `eframe` (the companion pin, also 0.38.0) is the
  documented native/web host when a real window is wanted.
- **Licence.** MIT OR Apache-2.0 (census row 14) — the estate
  relies on the Apache-2.0 option; estate payload code is
  Apache-2.0.
- **Feature discipline.** egui's 15 feature flags are all off by
  default; the surface selects none directly and takes egui
  through eframe's defaults (which enable `default_fonts`).
  `persistence`, `serde`, and `experimental` stay off until a
  rendered app actually needs them.
- **Not this cell:** a web app (the Leptos/Yew/Dioxus/Sycamore
  cells); a game shell (the Slint cell); an HTTP service (the
  Axum/Warp cells); an MCP server (the rmcp cells).
