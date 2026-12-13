# Framework choice — Rocket for the web service

Why this cell is Rocket, and when to pick it.

- **Typed, self-contained handlers.** Rocket 0.5.4 (programme census:
  `~/workspace/rust-framework-templates-20261212/CENSUS.md` row 4 —
  crates.io `"max_stable_version": "0.5.4"`, licence
  `"MIT OR Apache-2.0"`, stable release dated 2026-11-19) converts
  untyped HTTP input into typed handler arguments through route
  attributes, parameter guards, and request guards, with forwarding
  and ranking when a guard does not match. Handlers are regular
  functions with regular arguments and zero global state, which is
  what makes the estate core/surface split mechanical.
- **Managed state with launch-time sentinels.** `.manage(...)` +
  `&State<T>` gives one typed home for the core service, and an
  unmanaged state type is refused at launch rather than failing per
  request.
- **Headless testing is documented, not improvised.** The local
  client (`rocket::local::blocking::Client`) dispatches against the
  built instance with no socket, so the template's route tests are
  part of the render, not an afterthought.
- **Not this cell:** an MCP server (the rmcp cells — Rocket ships no
  MCP surface in this set); a server-rendered frontend (the Leptos
  cell); a minimal single-file HTTP shim where Rocket's guard and
  catcher machinery is unused weight (a plainer backend cell).
