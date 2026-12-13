# Framework choice — Yew for the web app

Why this cell is Yew, and when to pick it.

- **A component-based Rust frontend framework.** Yew 0.23.0 is the
  census version of record (programme census:
  `~/workspace/rust-framework-templates-20261212/CENSUS.md` row 11 —
  crates.io `"max_stable_version": "0.23.0"`,
  `"license": "MIT OR Apache-2.0"`, stable release dated
  2026-03-10). It builds multi-threaded front-end web apps in
  WebAssembly with a JSX-like `html!` macro and a reactive virtual
  DOM (docs.rs/yew/0.23.0, crate root).
- **Function components + hooks.** The documented, SSR-recommended
  shape is a single `#[component]` function returning `Html`, with
  hooks (`use_state`, `use_effect`, …) for state and lifecycle
  (docs.rs/yew/0.23.0, `functional` module).
- **A documented headless route.** Server-side rendering works on
  all targets with feature `ssr` (docs.rs/yew/0.23.0, crate root
  note), so the template's gate renders the real app through
  `ServerRenderer` natively and asserts on the HTML — no browser
  automation, no server left running.
- **Feature discipline is explicit.** Yew's default feature set is
  empty: `csr` gates the client `Renderer`, `ssr` gates the server
  renderers, `hydration` pulls `csr`. The template enables exactly
  the feature its gate uses and records the graph in the skill
  digest.
- **Licence.** MIT OR Apache-2.0 (census row 11) — the payload
  itself is Apache-2.0 estate code.
- **Not this cell:** an HTTP backend service (the Axum/Actix
  cells); a server-prerendered static site (the Leptos cell); a
  game shell (the Slint cell).
