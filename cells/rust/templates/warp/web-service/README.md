# warp/web-service — Rust × Warp web-service template

A wannier cell that renders the estate's Warp web service: a Cargo
workspace in the core/surface shape — `warp-web-service-core`, a
framework-free validated, bounded in-memory item store, and
`warp-web-service-surface`, the only crate that depends on Warp
(`warp = "=0.4.4"`, features `server` + `test`; tokio `=1.54.2` as
its runtime).

- **Use-case:** `web-service` — a small JSON HTTP service: health
  route plus one resource route (items) backed by the core store.
- **Questions:** `project_name`, `project_description`, `account`
  (qompassai | ntranch).
- **Gates:** the rendered workspace builds and tests headlessly
  (`cargo build --locked` + `cargo test --locked`); the surface
  tests exercise the routes through `warp::test` (no server is
  started); the core crate's manifest names no framework dependency
  (grep gate). The payload is the ardor scaffold
  `ardor/scaffolds/warp-web-service/` rendered as a template — the
  scaffold is the proven tree, this cell is its renderable form.
- **Licence:** payload code Apache-2.0; Warp is MIT (census of
  record: CENSUS.md row 7) — see `docs/FRAMEWORK-CHOICE.md`.

Framework-choice note: `docs/FRAMEWORK-CHOICE.md`.
