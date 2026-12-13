# dioxus/web-app — Rust × Dioxus web-app template

A wannier cell that renders the estate's Dioxus web app: a Cargo
workspace in the core/surface shape — `dioxus-web-app-core`, a
framework-free validated, bounded item store with typed errors, and
`dioxus-web-app-surface`, the only crate that depends on Dioxus
(`dioxus = "=0.7.10"`, `dioxus-ssr = "=0.7.10"`), rendering the core
store as a Dioxus page (an `rsx!` component tree fed an owned
snapshot of the store via props).

- **Use-case:** `web-app` — the default estate shape for a Rust web
  frontend app.
- **Questions:** `project_name`, `project_description`, `account`
  (qompassai | ntranch).
- **Gates:** the rendered workspace builds and tests headlessly
  (`cargo build --locked` + `cargo test --locked`); the surface
  tests render the component tree in-process via the documented
  dioxus-ssr route (`VirtualDom` + `dioxus_ssr::render`) and assert
  on the HTML; the core crate's manifest names no framework
  dependency (grep gate). The payload is the ardor scaffold
  `ardor/scaffolds/dioxus-web-app/` rendered as a template — the
  scaffold is the proven tree, this cell is its renderable form.
- **Licence:** payload code Apache-2.0; Dioxus is MIT OR Apache-2.0
  (census of record: CENSUS.md row 10).

Framework-choice note: `docs/FRAMEWORK-CHOICE.md`.
