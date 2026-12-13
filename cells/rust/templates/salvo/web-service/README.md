# salvo/web-service — Rust \u00d7 Salvo web-service template

A wannier cell that renders the estate's Salvo web service: a Cargo
workspace in the core/surface shape — `salvo-web-service-core`, a
framework-free validated, bounded in-memory item store, and
`salvo-web-service-surface`, the only crate that depends on Salvo
(`salvo = "=1.3.0"`), owning the Router tree, the handlers, and the
`StatusError` mapping.

- **Use-case:** `web-service` — a small HTTP service with a health
  endpoint and one resource backed by a domain core. (Not the rmcp
  MCP-server cell `cells/rust/templates/rmcp/mcp-salvo-server` —
  that is a different artefact, an MCP server that happens to mount
  on Salvo.)
- **Questions:** `project_name`, `project_description`, `account`
  (qompassai | ntranch).
- **Gates:** the rendered workspace builds and tests headlessly
  (`cargo build --locked` + `cargo test --locked`); the surface
  tests drive every route through Salvo's documented test client
  (`salvo::test::TestClient`) — no port is bound; the core crate's
  manifest names no Salvo dependency (grep gate). The payload is
  the ardor scaffold `ardor/scaffolds/salvo-web-service/` rendered
  as a template — the scaffold is the proven tree, this cell is its
  renderable form.
- **Licence:** payload code Apache-2.0; Salvo is Apache-2.0
  (census of record: CENSUS.md row 6) — see
  `docs/FRAMEWORK-CHOICE.md`.

Framework-choice note: `docs/FRAMEWORK-CHOICE.md`.
