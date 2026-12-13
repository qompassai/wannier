# Framework choice — Loco for the web service

Why this cell is Loco, and when to pick it.

- **Rails-shaped, convention over configuration.** Loco 1.4.0 is the
  estate's full-stack service framework of record for services that
  want the whole shape — controllers, config-per-environment, CLI,
  workers, tasks — from one framework (programme census:
  `~/workspace/rust-framework-templates-20261212/CENSUS.md` row 8 —
  crates.io `"max_stable_version": "1.4.0"`, `"license":
  "Apache-2.0"`, stable release dated 2026-11-30).
- **Documented shapes this cell relies on.** The `Hooks` trait is
  the application object; the no-DB `create_app::<Self>` boot serves
  a DB-free service while the with-DB `create_app::<Self, Migrator>`
  form is the one-line change when SeaORM models arrive; request
  tests run headlessly through `loco_rs::testing::request`
  (in-memory test server, test environment, no bound port). All
  three are Loco's documented routes (docs.rs/loco-rs 1.4.0;
  loco.rs/docs/how-to/request-tests).
- **Feature discipline is part of the choice.** Loco's default
  features pull the DB stack (SeaORM + sqlx), auth, mailers, and
  generators. This cell's service is DB-free, so the surface selects
  `cli` + `cache_inmem` with defaults off — picking Loco does not
  mean importing all of Loco.
- **Licence.** Apache-2.0, the estate's posture — no extra duties
  beyond the licence itself.
- **Not this cell:** a bare HTTP service that wants no framework
  shape (the Axum cell); an MCP server (the rmcp cells); a
  DB-backed service that has not yet settled its models — start
  here anyway and make the documented with-DB boot change in
  `src/app.rs` when the first model lands.
