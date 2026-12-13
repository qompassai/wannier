# slint/game-shell — Rust × Slint game-shell template

A wannier cell that renders the estate's Slint game shell: a Cargo
workspace in the core/surface shape — `slint-game-shell-core`, a
framework-free deterministic fixed-step state machine, and
`slint-game-shell-surface`, the only crate that depends on Slint
(`slint = "=1.19.1"`, `slint-build = "=1.19.1"`, compiled through
`build.rs` from `ui/app-window.slint`).

- **Use-case:** `game-shell` — Slint is the estate's one game face;
  this is its minimal shell for a new title.
- **Questions:** `project_name`, `project_description`, `account`
  (qompassai | ntranch).
- **Gates:** the rendered workspace builds and tests headlessly
  (`cargo build --locked` + `cargo test --locked`); the core crate's
  manifest names no Slint dependency (grep gate). The payload is the
  ardor scaffold `ardor/scaffolds/slint-game-shell/` rendered as a
  template — the scaffold is the proven tree, this cell is its
  renderable form.
- **Licence:** payload code Apache-2.0; Slint is relied on under
  LicenseRef-Slint-Royalty-free-2.0 (census of record: CENSUS.md
  row 1) — attribution duty at distribution time, see
  `docs/FRAMEWORK-CHOICE.md`.

Framework-choice note: `docs/FRAMEWORK-CHOICE.md`.
