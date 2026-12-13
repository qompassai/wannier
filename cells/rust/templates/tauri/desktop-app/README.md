# tauri/desktop-app — Rust × Tauri desktop-app template

A wannier cell that renders the estate's Tauri desktop app: a Cargo
workspace in the core/surface shape — `tauri-desktop-app-core`, a
framework-free validated, bounded item store with typed errors, and
`tauri-desktop-app-surface`, the only crate that depends on Tauri
(`tauri = "=2.13.1"`, build companion `tauri-build = "=2.8.1"`),
following the documented Tauri 2 app shape (`build.rs`,
`tauri.conf.json`, `capabilities/`, `frontend/`, `icons/`) and
exposing the core store through two commands (`list_items`,
`add_item`) over IPC.

- **Use-case:** `desktop-app` — the default estate shape for a Rust
  native desktop app with a web frontend.
- **Questions:** `project_name`, `project_description`, `account`
  (qompassai | ntranch).
- **Gates:** the rendered workspace builds and tests headlessly
  (`cargo build --locked` + `cargo test --locked`); the surface
  tests exercise the app through Tauri's documented test route
  (`tauri::test` — mock runtime, real IPC via `get_ipc_response`)
  and assert on the results; the core crate's manifest names no
  framework dependency (grep gate). The payload is the ardor
  scaffold `ardor/scaffolds/tauri-desktop-app/` rendered as a
  template — the scaffold is the proven tree, this cell is its
  renderable form.
- **Licence:** payload code Apache-2.0; Tauri is Apache-2.0 OR MIT
  (census of record: CENSUS.md row 13).

Framework-choice note: `docs/FRAMEWORK-CHOICE.md`.
