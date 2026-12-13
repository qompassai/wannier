# sycamore/web-app — Rust × Sycamore web-app template

A wannier cell that renders the estate's Sycamore web app: a Cargo
workspace in the core/surface shape — `sycamore-web-app-core`, a
framework-free validated, bounded in-memory item store, and
`sycamore-web-app-surface`, the only crate that depends on Sycamore
(`sycamore = "=0.9.4"`, default features only).

- **Use-case:** `web-app` — a Sycamore page (component tree) that
  renders the core store's items, exercised headlessly through
  Sycamore's documented SSR route (`render_to_string`).
- **Questions:** `project_name`, `project_description`, `account`
  (qompassai | ntranch).
- **Gates:** the rendered workspace builds and tests headlessly
  (`cargo build --locked` + `cargo test --locked`); the surface
  tests render through `render_to_string` on the native target (no
  browser, no server); the core crate's manifest names no framework
  dependency (grep gate). The payload is the ardor scaffold
  `ardor/scaffolds/sycamore-web-app/` rendered as a template — the
  scaffold is the proven tree, this cell is its renderable form.
- **Licence:** payload code Apache-2.0; Sycamore is MIT (census of
  record: CENSUS.md row 12) — see `docs/FRAMEWORK-CHOICE.md`.

Framework-choice note: `docs/FRAMEWORK-CHOICE.md`.
