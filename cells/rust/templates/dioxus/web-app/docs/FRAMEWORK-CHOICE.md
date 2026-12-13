# Framework choice — Dioxus for the web app

Why this cell is Dioxus, and when to pick it.

- **One codebase, web first.** Dioxus 0.7.10 is the census version
  of record (programme census:
  `~/workspace/rust-framework-templates-20261212/CENSUS.md` row 10 —
  crates.io `"max_stable_version": "0.7.10"`,
  `"license": "MIT OR Apache-2.0"`, stable release dated
  2026-07-30). It builds cross-platform apps (web, desktop, mobile,
  server) from a single Rust codebase; this cell uses the web-app
  shape.
- **Components are functions, markup is `rsx!`.** A component takes
  its Properties and returns an `Element`; reactivity is
  signals-based (`use_signal`), inspired by React and SolidJS. The
  compiler checks the tree — there is no template language to drift
  from the Rust types.
- **A documented headless route exists.** The companion crate
  `dioxus-ssr` renders a `VirtualDom` to an HTML string
  (`VirtualDom::new_with_props` → `rebuild_in_place()` →
  `dioxus_ssr::render`), so the page is testable in-process with no
  browser, no server, and no port — the estate's headless gate
  discipline applies unchanged.
- **The feature graph is explicit.** Platform features (`web`,
  `desktop`, `mobile`, `liveview`, `server`, `fullstack`) decide
  what `launch()` runs; the template enables none of them and
  renders through SSR, so a live platform is a deliberate, reviewed
  addition, not an accident of defaults. The digest in the
  `local-dioxus` skill records the full graph.
- **Licence.** MIT OR Apache-2.0 (census row 10) — the estate
  relies on the Apache-2.0 option; the payload itself is Apache-2.0
  estate code.
- **Not this cell:** an HTTP backend service (the Axum/Actix cells);
  a mostly-static prerendered site (the Leptos cell); a game shell
  (the Slint cell); an MCP server (the rmcp cells).
