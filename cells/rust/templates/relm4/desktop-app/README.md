# relm4/desktop-app — Rust × Relm4 desktop-app template

A wannier cell that renders the estate's Relm4 desktop app: a Cargo
workspace in the core/surface shape — `relm4-desktop-app-core`, a
framework-free validated, bounded in-memory item store, and
`relm4-desktop-app-surface`, the only crate that depends on Relm4
(`relm4 = "=0.11.0"`, default features only).

- **Use-case:** `desktop-app` — a Relm4 component (manual
  `SimpleComponent` shape) that presents the core store's items in
  a GTK window with one validated add input, exercised headlessly
  by driving the component's message logic directly (Relm4
  documents no in-process test route; widget construction is
  compile-gated only).
- **Questions:** `project_name`, `project_description`, `account`
  (qompassai | ntranch).
- **Gates:** the rendered workspace builds and tests headlessly
  (`cargo build --locked` + `cargo test --locked`); the surface
  tests drive `ItemsApp::apply` on a constructed model (no GTK
  init, no window, no display); the core crate's manifest names
  no framework dependency (grep gate). The payload is the ardor
  scaffold `ardor/scaffolds/relm4-desktop-app/` rendered as a
  template — the scaffold is the proven tree, this cell is its
  renderable form.
- **Licence:** payload code Apache-2.0; Relm4 is Apache-2.0 OR
  MIT (census of record: CENSUS.md row 17) — see
  `docs/FRAMEWORK-CHOICE.md`.

Framework-choice note: `docs/FRAMEWORK-CHOICE.md`.
