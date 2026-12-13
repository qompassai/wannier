# actix/web-service — Rust × Actix Web web-service template

A wannier cell that renders the estate's Actix Web service: a Cargo
workspace in the core/surface shape — `actix-web-service-core`, a
framework-free validated in-memory item store, and
`actix-web-service-surface`, the only crate that depends on Actix
(`actix-web = "=4.23.0"`), owning the `App`, handlers, extractors,
shared state, and the core-error → HTTP-status mapping.

- **Use-case:** `web-service` — a small JSON HTTP service; the
  surface is exercised headlessly through `actix_web::test`, no
  socket bound in tests.
- **Questions:** `project_name`, `project_description`, `account`
  (qompassai | ntranch).
- **Gates:** the rendered workspace builds and tests headlessly
  (`cargo build --locked` + `cargo test --locked`); the core crate's
  manifest names no Actix dependency (grep gate). The payload is the
  ardor scaffold `ardor/scaffolds/actix-web-service/` rendered as a
  template — the scaffold is the proven tree, this cell is its
  renderable form.
- **Licence:** payload code Apache-2.0; actix-web is MIT OR
  Apache-2.0 (census of record: CENSUS.md row 3).

Framework-choice note: `docs/FRAMEWORK-CHOICE.md`.
