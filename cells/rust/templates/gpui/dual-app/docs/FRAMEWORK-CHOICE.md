# Framework choice — GPUI (+ ratatui) for the dual-surface app

Why this cell is GPUI, why it carries a ratatui surface beside
it, and when to pick it.

- **Retained, GPU-accelerated, editor-grade.** GPUI 0.3.0
  (census of record: this cell's landing record — split out of
  the Zed monorepo into `zed-industries/gpui` and published to
  crates.io 2026-12-09, `gpui` + `gpui_platform` 0.3.0,
  Apache-2.0) is the UI framework the Zed editor is built on:
  state in entities, views as entities implementing `Render`,
  re-render on `notify`, a `div` builder styled after web flex
  layout, and a platform layer (`gpui_platform::application()`)
  owning windows and input. On Linux it renders through
  Vulkan/wgpu on Wayland or X11.
- **Headless by construction.** GPUI's documented test support
  (`test-support` feature) runs the app on `TestAppContext` and
  a window on `VisualTestContext` — the surface's state and
  behaviour are asserted without a display. The one thing the
  headless route does not prove is pixels; the template states
  that boundary in its tests and its skill.
- **The dual surface is the estate's shape, not GPUI's.** The
  Owner's dual-surface ruling (2026-12-15) makes one
  framework-free core carry two surfaces — GPUI for the
  desktop, ratatui 0.30.2 (CENSUS.md row 20, MIT) for the
  terminal — with a parity gate between them. ratatui's
  `TestBackend` gives the TUI the same headless property.
- **Licence.** GPUI Apache-2.0; ratatui MIT; estate payload
  code is Apache-2.0.
- **Pin discipline.** The surfaces pin exact versions
  (`=0.3.0`, `=0.30.2`) and the workspace commits its
  `Cargo.lock`; `scripts/check-gpui-pin.sh` fails a floating
  or git-form GPUI reference by name. GPUI's API moved at the
  0.3.0 split (bootstrap, crate split) — a version move is a
  deliberate pin-change event with the battery re-run, never a
  floating branch.
- **Not this cell:** a game shell (the Slint cell); a web app
  (the Leptos/Yew/Dioxus/Sycamore cells); an HTTP service (the
  Axum/Warp cells); an MCP server (the rmcp cells); a mobile
  app (not covered — see the cell README's decision tree,
  branch 8); video surfaces (not covered — branch 9).
