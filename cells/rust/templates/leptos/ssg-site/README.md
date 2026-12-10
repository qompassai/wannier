# ssg-site — Rust × Leptos framework template

A wannier cell that renders a mostly-static Leptos site in
**islands mode**: cargo-leptos project, axum SSR binary used as a
prerender tool, every route scraped into a static `dist/`, and
interactivity only as small `#[island]` components — so the WASM
bundle grows with interactivity, not with content. The demo is
two prerendered routes (`/`, `/about`) and one island (a counter)
on the home page, gated by a hard raw-WASM budget of **250,000
bytes** — the same shape that costs the estate's live site
3,829,997 B in full-hydration mode.

- **Taxonomy:** language `rust` · framework `leptos` ·
  use-case `ssg-site` (PLAN vocabulary: `site`).
- **Render address:**
  `wannier copy <wannier-repo>//cells/rust/templates/leptos/ssg-site <dst> [--ref <ref>] [--data k=v]... [--defaults]`
- **Pins (crates.io, checked 2026-12-09):** leptos `=0.8.22`,
  leptos_axum `=0.8.10`, leptos_meta `=0.8.7`,
  leptos_router `=0.8.17`, axum `=0.8.9`, tokio `=1.53.2` —
  the qompass.ai site's resolved versions of record — plus
  cargo-leptos `=0.3.11` and the dated nightly toolchain
  `nightly-2026-10-30` (rustc 1.101.0-nightly).

## Decision tree — is Leptos SSG (islands) the right tool here?

Work the branches in order; each condition is checkable before you
write code.

1. **The site needs a live server at request time** — sessions,
   per-user data, writes, search over changing content. Check:
   name the datum that must be fresh per request; if one exists,
   a static prerender cannot serve it. → **Leptos live SSR**
   (the same framework served by axum/actix, no prerender) —
   a different shape, not this cell.
2. **Nearly every page is interactive** — the app is a tool, not
   a document: dashboards, editors, anything where the static
   sea would be a puddle. Check: list the pages and mark the
   interactive ones; if most are marked, islands save nothing.
   → **Full-hydration Leptos** (or a CSR framework) and pay the
   bundle honestly.
3. **The content pipeline is not Rust** — authors write Markdown
   in another toolchain, or the team does not ship Rust. Check:
   who produces the content, and in what? → **A content-first
   SSG** (Astro, Hugo, Zola) with islands of its own kind.
4. **The UI must share types with a Rust backend API** and the
   surface is one rich client application rather than pages.
   Check: the deliverable is an app behind a login, not pages
   behind URLs. → **Leptos CSR (Trunk)** or another Rust WASM
   framework (Dioxus, Yew) as a client of the API.
5. **The deliverable is pages** — content is the product,
   interactivity is sparse and enumerable (a widget here, a
   quiz there), and first-load bytes matter. Check: you can
   list the interactive components on one hand, and the rest
   is prose. → **Leptos SSG in islands mode — this cell.**

**Recommendation:** for the estate's public surfaces (content
sites whose interactivity is a short list), this cell is the
default. Escalate to branches 1–4 only when their checkable
condition is actually met.

## Gates (evidence of record, 2026-12-09)

1. Renders via `wannier copy` with `--defaults` and with a named
   `--data` set; `wannier verify` on a render exits 0.
2. Phase A (bootstrap render, brokered on primo, 2026-12-10):
   `cargo leptos build --release`, `scripts/prerender.sh`,
   `scripts/check-wasm-budget.sh`, `cargo test`,
   `cargo clippy --features ssr -- -D warnings`, and
   `cargo fmt --check` all green — `PHASE_A_ALL_GREEN`.
   Measured: raw WASM **124,528 B** against the 250,000 B budget;
   tests **7 passed / 0 failed**; prerender emits `/` and
   `/about` into `dist/`.
3. Lint cures of record (both found by the phase-A gates):
   `clippy::mem_forget` fires inside the `#[island]` macro
   expansion, whose lint level comes from the crate [lints]
   table, not the item — the allow lives at module scope in
   `src/islands.rs`, with the mechanism named in a comment; and
   the payload's `main.rs` / `tests/site.rs` are kept
   `cargo fmt`-clean as rendered; and the payload's
   `prerender.sh.jinja` spells its empty-routes guard
   Jinja-safely (`${#...}` would open a template comment
   and kill the render — caught by the phase-B render).
4. Snippet gate: every `docs/snippets/` file compiles against
   the pins as part of the rendered project's own build (the
   snippets are the payload's own components, verbatim).
5. Smoke mechanism, stated plainly: the hydration smoke is a
   headless-Chromium CDP load of the prerendered `dist/` —
   it passes only when the counter island's
   `data-counter-hydrated` attribute flips to `"true"` in the
   live DOM, proving the WASM hydrated, not merely that the
   HTML arrived. No real browser window or device is claimed.

## Publish cues

Dry-run only (wannier never publishes): `cargo publish --dry-run`
(the rendered package is a site binary; the cue exists to prove
the manifest parses, not to ship the site to crates.io).

## Docs pack

- `docs/ARCHITECTURE.md` — build/prerender/visit flows (Mermaid).
- `docs/SNIPPETS.md` + `docs/snippets/` — gated code fragments.
- `docs/LINKS.md` — official links with dated currency evidence.
- Framework entry: `cells/rust/template/frameworks/leptos/README.md`.
