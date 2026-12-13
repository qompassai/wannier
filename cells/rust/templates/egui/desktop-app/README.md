# egui/desktop-app — Rust × egui desktop-app template

A wannier cell that renders the estate's egui desktop app: a Cargo
workspace in the core/surface shape — `egui-desktop-app-core`, a
framework-free validated, bounded in-memory item store, and
`egui-desktop-app-surface`, the only crate that depends on egui
(`egui = "=0.38.0"`, through the companion pin `eframe = "=0.38.0"`).

- **Use-case:** `desktop-app` — an `eframe::App` implementation
  (`DesktopApp`) that presents the core store's items in a central
  panel with one validated add interaction, exercised headlessly
  through egui's documented `Context::run_ui` route
  (`RawInput::default()`, no viewport).
- **Questions:** `project_name`, `project_description`, `account`
  (qompassai | ntranch).
- **Gates:** the rendered workspace builds and tests headlessly
  (`cargo build --locked` + `cargo test --locked`); the surface
  tests run frames through `Context::run_ui` on a plain
  `egui::Context` (no window, no GPU, no display); the core
  crate's manifest names no framework dependency (grep gate). The
  payload is the ardor scaffold
  `ardor/scaffolds/egui-desktop-app/` rendered as a template — the
  scaffold is the proven tree, this cell is its renderable form.
- **Licence:** payload code Apache-2.0; egui is MIT OR Apache-2.0
  (census of record: CENSUS.md row 14) — see
  `docs/FRAMEWORK-CHOICE.md`.

Framework-choice note: `docs/FRAMEWORK-CHOICE.md`.
