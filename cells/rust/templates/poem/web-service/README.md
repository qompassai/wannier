# poem/web-service — Rust × Poem web-service template

A wannier cell that renders the estate's Poem web service: a Cargo
workspace in the core/surface shape — `poem-web-service-core`, a
framework-free validated, bounded in-memory item store, and
`poem-web-service-surface`, the only crate that depends on Poem
(`poem = "=3.1.12"` with the `test` feature), exposing `GET /health`,
`GET /items`, `GET /items/:id`, and `POST /items` over the core.

- **Use-case:** `web-service` — a small JSON HTTP service; the
  minimal correct Poem bootstrap in the estate shape.
- **Questions:** `project_name`, `project_description`, `account`
  (qompassai | ntranch).
- **Gates:** the rendered workspace builds and tests headlessly
  (`cargo build --locked` + `cargo test --locked`); the route tests
  drive the real route table through `poem::test::TestClient` — no
  listener, no port. The core crate's manifest names no Poem
  dependency (grep gate on its [dependencies] section). The payload
  is the ardor scaffold `ardor/scaffolds/poem-web-service/` rendered
  as a template — the scaffold is the proven tree, this cell is its
  renderable form.
- **Licence:** payload code Apache-2.0; Poem is MIT OR Apache-2.0
  (census of record: CENSUS.md row 5) — see
  `docs/FRAMEWORK-CHOICE.md`.

Framework-choice note: `docs/FRAMEWORK-CHOICE.md`.
