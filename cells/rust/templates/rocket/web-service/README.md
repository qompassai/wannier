# rocket/web-service — Rust × Rocket web-service wannier cell

A wannier cell that renders a Rocket 0.5.4 web service in the estate
core/surface shape: a framework-free core crate (validated, bounded
in-memory item store, typed errors) and a Rocket surface crate
(builder, managed state, `GET /health` + `GET /items/<id>`, headless
local-client route tests).

- **Questions:** `project_name`, `project_description`, `account`
  (qompassai | ntranch).
- **Framework choice:** see `docs/FRAMEWORK-CHOICE.md` (census of
  record: CENSUS.md row 4 — Rocket 0.5.4, MIT OR Apache-2.0).
- **Gates:** the render builds and tests with
  `cargo build --locked` + `cargo test --locked`; the core crate's
  `[dependencies]` section carries no Rocket (grep gate).
- **Licence:** Apache-2.0 (the canonical estate text in `LICENSE`
  and the payload).
- **Skill of record:** `local-rocket`.
