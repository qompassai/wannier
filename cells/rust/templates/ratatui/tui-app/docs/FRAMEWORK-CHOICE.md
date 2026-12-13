# Framework choice — ratatui for the TUI app

Why this cell is ratatui, and when to pick it.

- **Immediate rendering, pure Rust.** ratatui 0.30.2 (programme
  census: `~/workspace/rust-framework-templates-20261212/CENSUS.md`
  row 20 — crates.io `"max_stable_version": "0.30.2"`, stable
  release dated 2026-06-19) is a lightweight library of widgets
  and utilities for terminal user interfaces: each frame renders
  the whole widget tree into an intermediate buffer and only the
  diff reaches the terminal, so there is no retained widget tree
  to keep in sync.
- **Headless by construction.** The `TestBackend` is an in-memory
  backend documented for integration tests of the entire terminal
  UI: a test draws the app through a `Terminal` over it and
  asserts on the buffer — exactly the estate's headless gate
  shape. A real terminal is only ever opened by `main.rs`'s
  `ratatui::run` loop.
- **Licence.** MIT (census row 20); estate payload code is
  Apache-2.0.
- **Feature discipline.** ratatui's 21 feature flags have 7 on by
  default; the surface keeps the defaults (crossterm 0.29
  backend, all widgets, macros, layout-cache) and selects no
  optional or unstable feature. A second backend or an
  `unstable-*` feature is a deliberate pin-change event.
- **Not this cell:** a desktop GUI app (the egui/Iced cells); a
  web app (the Leptos/Yew/Dioxus/Sycamore cells); a game shell
  (the Slint cell); an HTTP service (the Axum/Warp cells); an
  MCP server (the rmcp cells).
