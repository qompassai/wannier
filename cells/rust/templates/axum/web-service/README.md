# axum/web-service — Rust × Axum web-service template

A wannier cell that renders the estate's Axum web service: a Cargo
workspace in the core/surface shape — `axum-web-service-core`, a
framework-free validated, bounded item store with typed errors, and
`axum-web-service-surface`, the only crate that depends on Axum
(`axum = "=0.8.9"`, `tokio = "=1.54.2"`), binding the core to HTTP
routes (`GET /health`, `GET /items`, `POST /items`,
`GET /items/{id}`).

- **Use-case:** `web-service` — the default estate shape for a Rust
  HTTP backend service.
- **Questions:** `project_name`, `project_description`, `account`
  (qompassai | ntranch).
- **Gates:** the rendered workspace builds and tests headlessly
  (`cargo build --locked` + `cargo test --locked`); the route tests
  drive the router in-process via `tower::ServiceExt::oneshot`; the
  core crate's manifest names no framework dependency (grep gate).
  The payload is the ardor scaffold
  `ardor/scaffolds/axum-web-service/` rendered as a template — the
  scaffold is the proven tree, this cell is its renderable form.
- **Licence:** payload code Apache-2.0; Axum is MIT (census of
  record: CENSUS.md row 2).

Framework-choice note: `docs/FRAMEWORK-CHOICE.md`.
