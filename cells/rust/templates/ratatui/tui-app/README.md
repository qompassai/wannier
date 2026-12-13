# ratatui/tui-app — Rust × ratatui TUI-app template

A wannier cell that renders the estate's ratatui TUI app: a Cargo
workspace in the core/surface shape — `ratatui-tui-app-core`, a
framework-free validated, bounded in-memory item store, and
`ratatui-tui-app-surface`, the only crate that depends on ratatui
(`ratatui = "=0.30.2"`, default features).

- **Use-case:** `tui-app` — an app struct (`TuiApp`) holding the
  core store, rendered as a widget tree (item list + status bar)
  over a terminal backend, with one validated add interaction,
  exercised headlessly through ratatui's documented `TestBackend`
  route (draw into a TestBackend terminal, assert on the buffer).
- **Questions:** `project_name`, `project_description`, `account`
  (qompassai | ntranch).
- **Gates:** the rendered workspace builds and tests headlessly
  (`cargo build --locked` + `cargo test --locked`); the surface
  tests draw through a `TestBackend` terminal (no real terminal,
  no display); the core crate's manifest names no framework
  dependency (grep gate). The payload is the ardor scaffold
  `ardor/scaffolds/ratatui-tui-app/` rendered as a template — the
  scaffold is the proven tree, this cell is its renderable form.
- **Licence:** payload code Apache-2.0; ratatui is MIT (census of
  record: CENSUS.md row 20) — see `docs/FRAMEWORK-CHOICE.md`.

Framework-choice note: `docs/FRAMEWORK-CHOICE.md`.
