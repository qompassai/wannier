# Framework choice — Sycamore for the web app

Why this cell is Sycamore, and when to pick it.

- **Fine-grained reactivity.** Sycamore 0.9.4 (programme census:
  `~/workspace/rust-framework-templates-20261212/CENSUS.md` row 12 —
  crates.io `"max_stable_version": "0.9.4"`, stable release dated
  2026-10-06) is a reactive library for web apps in Rust and
  WebAssembly: components run once and signals update only the DOM
  nodes that depend on them — no virtual DOM.
- **SSR as the headless route.** The web backend selects SSR on
  non-wasm targets, so the whole component tree renders to an HTML
  string with `render_to_string` in plain `cargo test` — exactly
  the estate's headless gate shape.
- **Licence.** MIT (census row 12) — no attribution or copyleft
  duties beyond the licence text; estate payload code is
  Apache-2.0.
- **Feature discipline.** The surface uses default features only
  (`web` + `wasm-bindgen-interning`); `suspense` and `hydrate`
  stay off until a rendered app actually needs them.
- **Not this cell:** an HTTP service (the Axum/Warp cells); an SSG
  site (the Leptos cell); a native UI shell (the Slint cell); an
  MCP server (the rmcp cells).
