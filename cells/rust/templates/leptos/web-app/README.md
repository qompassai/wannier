# leptos/web-app — Rust × Leptos web-app template

A wannier cell that renders the estate's Leptos web app: a Cargo
workspace in the core/surface shape — `leptos-web-app-core`, a
framework-free validated, bounded item store with typed errors, and
`leptos-web-app-surface`, the only crate that depends on Leptos
(`leptos = "=0.8.23"`, features `ssr`), rendering the core store's
items as a component tree (`<App>` + `<ItemRow>`).

- **Use-case:** `web-app` — the default estate shape for a Rust
  web frontend.
- **Questions:** `project_name`, `project_description`, `account`
  (qompassai | ntranch).
- **Gates:** the rendered workspace builds and tests headlessly
  (`cargo build --locked` + `cargo test --locked`); the surface
  tests render the component tree in-process via
  `RenderHtml::to_html` and assert on the HTML; the core crate's
  manifest names no framework dependency (grep gate).
  The payload is the ardor scaffold
  `ardor/scaffolds/leptos-web-app/` rendered as a template — the
  scaffold is the proven tree, this cell is its renderable form.
- **Licence:** payload code Apache-2.0; Leptos is MIT (census of
  record: CENSUS.md row 9).

Framework-choice note: `docs/FRAMEWORK-CHOICE.md`.
