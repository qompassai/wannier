# loco/web-service — Rust × Loco web-service template

A wannier cell that renders the estate's Loco web service: a Cargo
workspace in the core/surface shape — `loco-web-service-core`, a
framework-free validated item store / domain service, and
`loco-web-service-surface`, the only crate that depends on Loco
(`loco-rs = "=1.4.0"`, default features off: `cli` + `cache_inmem`
for this DB-free service, `testing` in dev-dependencies), carrying
Loco's documented application shape (a `Hooks` impl with the no-DB
`create_app` boot, controllers as `Routes` mounted through
`AppRoutes`, `config/<env>.yaml`, a `cli::main` binary).

- **Use-case:** `web-service` — a JSON API service on Loco, the
  Rails-shaped Rust framework.
- **Questions:** `project_name`, `project_description`, `account`
  (qompassai | ntranch).
- **Gates:** the rendered workspace builds and tests headlessly
  (`cargo build --locked` + `cargo test --locked`); the surface
  tests exercise the routes through Loco's documented testing route
  (`loco_rs::testing::request`); the core crate's manifest names no
  Loco dependency (grep gate). The payload is the ardor scaffold
  `ardor/scaffolds/loco-web-service/` rendered as a template — the
  scaffold is the proven tree, this cell is its renderable form.
- **Licence:** payload code Apache-2.0; Loco is Apache-2.0 (census
  of record: CENSUS.md row 8) — see `docs/FRAMEWORK-CHOICE.md`.

Framework-choice note: `docs/FRAMEWORK-CHOICE.md`.
