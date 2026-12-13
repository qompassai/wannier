# Framework choice — Warp for the web service

Why this cell is Warp, and when to pick it.

- **Composable Filters.** Warp 0.4.4 (programme census:
  `~/workspace/rust-framework-templates-20261212/CENSUS.md` row 7 —
  crates.io `"max_stable_version": "0.4.4"`, stable release dated
  2026-11-13) builds a service as one composed `Filter` tree:
  routing, extraction, and rejection are values, so the whole route
  tree is a testable unit — `warp::test` sends mocked requests
  through it without starting a server, which is exactly the
  estate's headless gate shape.
- **Built on hyper.** HTTP/1 + HTTP/2, async on tokio, and hyper's
  tested HTTP implementation come with the framework rather than
  being assembled per service.
- **Licence.** MIT (census row 7) — no attribution or copyleft
  duties beyond the licence text; estate payload code is
  Apache-2.0.
- **Feature discipline.** Warp 0.4.4 enables no features by
  default: this cell's surface enables `server` (serving) and
  `test` (the headless test route) explicitly, and nothing else.
- **Not this cell:** an MCP server (the rmcp cells); a web-frontend
  SSG (the Leptos cell); a UI shell (the Slint cell); a service
  that wants a route-table framework with middleware stacks — the
  Axum/Salvo cells carry that shape.
