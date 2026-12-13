# Framework choice — Salvo for the web service

Why this cell is Salvo, and when to pick it.

- **A routing-first web framework.** Salvo 1.3.0 is the estate's
  Salvo of record (programme census:
  `~/workspace/rust-framework-templates-20261212/CENSUS.md` row 6 —
  crates.io `"max_stable_version": "1.3.0"`, stable release dated
  2026-12-07, licence Apache-2.0). Its Router is a tree of filters
  with handlers as both endpoints and middleware (hoops), which is
  what makes the core/surface split mechanical: the surface crate
  is the only place the Router, the handlers, and the
  `StatusError` mapping exist, and the domain core never names the
  framework.
- **Headless by construction.** Salvo ships a documented test
  client (`salvo::test::TestClient`, feature `test` on by default):
  the whole surface is exercised against a `Service` with no socket
  bound, so the template's build gate is a test run, not a server
  run.
- **Licence.** Apache-2.0, the estate's own posture — no extra
  duties beyond the licence itself.
- **Not this cell:** an MCP server (the rmcp cells, including
  `cells/rust/templates/rmcp/mcp-salvo-server`, which mounts an
  rmcp server on Salvo — a different artefact from this web-service
  template); a UI shell (the Slint cell); a web-frontend SSG (the
  Leptos cell).
