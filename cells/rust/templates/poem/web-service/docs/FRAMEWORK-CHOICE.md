# Framework choice — Poem for the web service

Why this cell is Poem, and when to pick it.

- **A small, explicit HTTP surface.** Poem 3.1.12 (census of record:
  `~/workspace/rust-framework-templates-20261212/CENSUS.md` row 5 —
  crates.io `"max_stable_version": "3.1.12"`, licence
  `"MIT OR Apache-2.0"`, stable release dated 2025-07-28) builds a
  service from plain pieces: `#[handler]` functions, a single
  `Route` table assembled in one place, extractors (`Data`, `Json`,
  `Path`) at the handler boundary, and typed core errors mapped to
  statuses at that same boundary. Nothing is macro-generated, which
  is what makes the core/surface split mechanical — the surface
  crate is the only place Poem types exist.
- **Headless test route of record.** Poem's documented
  `poem::test::TestClient` (feature `test`) drives the real route
  table in process: the template's route tests need no listener and
  no port, so the build gate is the whole gate.
- **Watch of record.** The census carries a WATCH on Poem: 3.1.12
  (2025-07-28) is the newest stable, and the project repo's README
  announces the upcoming Poem 4 release family — the project is
  active, the pin is a stable line, and the coordinator ruled
  proceed (programme record, P0 rulings). A version move is a census
  act, never a silent bump.
- **Not this cell:** a UI surface (the Slint cell); an MCP server
  (the rmcp cells); a full-stack framework with batteries included
  (the Loco cell) — this cell is the minimal service shape.
