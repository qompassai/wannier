# iced/desktop-app — Rust × Iced desktop-app template

A wannier cell that renders the estate's Iced desktop app: a Cargo
workspace in the core/surface shape — `iced-desktop-app-core`, a
framework-free validated, bounded in-memory item store, and
`iced-desktop-app-surface`, the only crate that depends on Iced
(`iced = "=0.14.0"`, default features only).

- **Use-case:** `desktop-app` — an Iced application (the documented
  `new`/`update`/`view` triplet over the core store) with messages
  for listing and validated adding, exercised headlessly by driving
  `update` directly and through the documented `iced_test`
  Simulator.
- **Questions:** `project_name`, `project_description`, `account`
  (qompassai | ntranch).
- **Gates:** the rendered workspace builds and tests headlessly
  (`cargo build --locked` + `cargo test --locked`); no test opens
  a window or starts a runtime; the core crate's manifest names no
  framework dependency (grep gate). The payload is the ardor
  scaffold `ardor/scaffolds/iced-desktop-app/` rendered as a
  template — the scaffold is the proven tree, this cell is its
  renderable form.
- **Licence:** payload code Apache-2.0; Iced is MIT (census of
  record: CENSUS.md row 15) — see `docs/FRAMEWORK-CHOICE.md`.

Framework-choice note: `docs/FRAMEWORK-CHOICE.md`.
