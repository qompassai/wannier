# Framework choice — Leptos for the web app

Why this cell is Leptos, and when to pick it.

- **One codebase, three rendering shapes.** Leptos 0.8.23 is the
  census version of record (programme census:
  `~/workspace/rust-framework-templates-20261212/CENSUS.md` row 9 —
  crates.io `"max_stable_version": "0.8.23"`, `"license": "MIT"`,
  stable release dated 2026-10-31). The same Leptos code builds
  CSR single-page apps, SSR multi-page apps, and
  progressively-enhanced hydrated apps (docs.rs/leptos 0.8.23,
  "About Leptos") — the template starts at SSR, the shape with a
  headless test route.
- **Fine-grained reactivity, typed views.** Signals, `Memo`s, and
  `Effect`s update the view at signal granularity; components are
  `#[component]` functions returning `impl IntoView` built with
  `view!` — the compiler checks the tree.
- **The error model fits the core/surface split.** Errors are
  `Result` values handled in the component tree
  (`<ErrorBoundary>`); server functions return
  `Result<_, ServerFnError>`. Domain errors stay typed in the
  framework-free core; presentation stays surface-only.
- **Headless gate.** With the `ssr` feature, a view renders to an
  HTML string via `RenderHtml::to_html` — the template's tests
  assert on real rendered output with no browser and no server.
- **Licence.** MIT (census row 9) — no duties beyond the licence
  notice; the payload itself is Apache-2.0 estate code.
- **Not this cell:** an HTTP backend service (the Axum/Actix
  cells); a game shell (the Slint cell); an MCP server (the rmcp
  cells).
