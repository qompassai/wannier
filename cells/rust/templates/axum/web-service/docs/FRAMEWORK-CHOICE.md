# Framework choice — Axum for the web service

Why this cell is Axum, and when to pick it.

- **The Tokio project's web framework.** Axum 0.8.9 is the census
  version of record (programme census:
  `~/workspace/rust-framework-templates-20261212/CENSUS.md` row 2 —
  crates.io `"max_stable_version": "0.8.9"`, `"license": "MIT"`,
  stable release dated 2026-04-14). It is designed to work with
  tokio and hyper; runtime independence is explicitly not a goal,
  which matches the estate's tokio standard.
- **Macro-free, type-checked surface.** Routing is a plain `Router`
  builder; handlers are async functions whose arguments are
  extractors (types implementing `FromRequest` /
  `FromRequestParts`) and whose return values implement
  `IntoResponse`. There is no routing DSL to learn or to debug —
  the compiler checks the wiring.
- **The error model fits the core/surface split.** Axum services
  are `Infallible`: every error must be converted into a response
  by the type system. The template puts that conversion in exactly
  one place (the surface's `ApiError`), over the core crate's typed
  error enum — domain errors stay framework-free, HTTP statuses
  stay surface-only.
- **Middleware is tower's, not a new dialect.** Axum has no
  middleware system of its own; it composes `tower::Service`, so
  tower-http middleware (tracing, timeouts, compression) applies
  unchanged and is shared with hyper/tonic services.
- **Licence.** MIT (census row 2) — no duties beyond the licence
  notice; the payload itself is Apache-2.0 estate code.
- **Not this cell:** an MCP server (the rmcp cells — a framework
  lane that ships an MCP surface gets its own record and wiring);
  a game shell (the Slint cell); a server-rendered web frontend
  (the Leptos cell).
