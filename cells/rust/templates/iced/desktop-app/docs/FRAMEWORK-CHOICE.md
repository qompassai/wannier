# Framework choice — Iced for the desktop app

Why this cell is Iced, and when to pick it.

- **Elm-style, type-safe.** Iced 0.14.0 (programme census:
  `~/workspace/rust-framework-templates-20261212/CENSUS.md` row 15 —
  crates.io `"max_stable_version": "0.14.0"`, stable release dated
  2025-12-07) is a cross-platform GUI library for Rust focused on
  simplicity and type-safety: one state struct, a `Message` enum,
  an `update` function, and a pure `view` function returning an
  `Element` tree — the whole interaction model is typed values.
- **Headless testing is documented.** The companion `iced_test`
  crate (0.14.0, MIT) tests applications in headless mode: drive
  `update` directly, or run the view through its `Simulator`
  (click widgets, collect messages, find displayed values) — no
  window, no display server, exactly the estate's gate shape.
- **Licence.** MIT (census row 15) — no attribution or copyleft
  duties beyond the licence text; estate payload code is
  Apache-2.0.
- **Feature discipline.** The surface uses default features only
  (wgpu + tiny-skia renderers, wayland + x11 backends); the
  optional widgets (`canvas`, `markdown`, `qr_code`, `svg`,
  image) stay off until a rendered app actually needs one.
- **Not this cell:** a web app (the Leptos/Yew/Sycamore cells); an
  immediate-mode debug UI (the egui cell); a Slint game shell
  (the Slint cell); an MCP server (the rmcp cells).
