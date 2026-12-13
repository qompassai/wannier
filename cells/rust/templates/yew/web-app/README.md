# yew/web-app — Rust × Yew web-app template

A wannier cell that renders the estate's Yew web app: a Cargo
workspace in the core/surface shape — `yew-web-app-core`, a
framework-free validated, bounded item store with typed errors, and
`yew-web-app-surface`, the only crate that depends on Yew
(`yew = "=0.23.0"` with feature `ssr`, `tokio = "=1.54.2"` as the SSR
runtime), rendering the store through a `#[component]` function
component.

- **Use-case:** `web-app` — the default estate shape for a Rust
  WebAssembly web frontend.
- **Questions:** `project_name`, `project_description`, `account`
  (qompassai | ntranch).
- **Gates:** the rendered workspace builds and tests headlessly
  (`cargo build --locked` + `cargo test --locked`); the surface
  tests render the app via Yew's documented `ServerRenderer` SSR
  route and assert on the HTML string; the core crate's manifest
  names no framework dependency (grep gate). The payload is the
  ardor scaffold `ardor/scaffolds/yew-web-app/` rendered as a
  template — the scaffold is the proven tree, this cell is its
  renderable form.
- **Licence:** payload code Apache-2.0; Yew is MIT OR Apache-2.0
  (census of record: CENSUS.md row 11).

Framework-choice note: `docs/FRAMEWORK-CHOICE.md`.
