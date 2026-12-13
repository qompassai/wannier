# Framework choice — Actix Web for the web service

Why this cell is Actix Web, and when to pick it.

- **A fast, pragmatic HTTP framework.** actix-web 4.23.0 is the
  census version of record (programme census:
  `~/workspace/rust-framework-templates-20261212/CENSUS.md` row 3 —
  crates.io `"max_stable_version": "4.23.0"`, stable release dated
  2026-12-12). It provides routing with optional macros, typed
  extractors (`FromRequest`), a `Responder`/`ResponseError` error
  model, and full Tokio compatibility.
- **The split stays mechanical.** Handlers are thin async adapters:
  extract, call the domain, map the result. Nothing in the framework's
  model requires actix types below the handler layer, so the domain
  lives in a framework-free core crate and the surface is the only
  actix dependent — the same estate shape as every other framework
  template.
- **Headless by construction.** The documented test route
  (`actix_web::test::init_service` + `TestRequest` + `call_service`)
  exercises the whole surface in-process: the template's gate needs
  no port, no running server, no network.
- **Licence.** `MIT OR Apache-2.0` (census row 3, quoted from the
  crates.io version object) — no licence friction with the estate's
  Apache-2.0 posture.
- **Crate-name note:** the web framework's crate is `actix-web`; the
  `actix` crate is the separate actor framework. This cell pins
  `actix-web`, never `actix`.
- **Not this cell:** an MCP server (the rmcp cells); a game shell
  (the Slint cell); a frontend SSG (the Leptos cell).
