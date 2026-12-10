# Leptos — Rust

- **Verdict:** CURRENT (2026-12-09)
- **What it is:** A full-stack Rust web framework with fine-grained
  reactivity: the same components render on the server (SSR) and
  hydrate in the browser (WASM). Its **islands mode** inverts the
  default — pages are static HTML unless a component opts into
  interactivity with `#[island]`, so WASM size grows with
  interactivity rather than content.
- **Use-case fit:** The estate's web framework of record
  (qompass.ai is a Leptos SSG). The SSG/islands shape fits
  content sites whose interactivity is sparse and enumerable —
  the public surface class. Live SSR fits the (currently
  consumerless) class of sites needing per-request data; full
  hydration and CSR fit app-class surfaces and are not the
  estate's default. Not the right tool for non-Rust content
  pipelines (use a content-first SSG) or for surfaces that must
  share a non-Rust frontend ecosystem.
- **Wannier cell:** `cells/rust/templates/leptos/ssg-site`
  in qompassai/wannier — cargo-leptos + axum prerender to
  `dist/`, islands-mode shell, split `[profile.wasm-release]`,
  CSP-hash discipline, exact pins, committed lockfile, gated
  snippets, and a hard 250,000-byte raw-WASM budget gate on the
  rendered demo.
- **STACK-FIT:** the estate's Leptos review of 2026-12-09
  (`leptos-review-20261209/REVIEW.md`) is the fit study of
  record: version parity with the book (0.8 API), the islands
  finding, and the measured baselines this cell's budget gate
  is set against.

## Maintenance evidence (checked 2026-12-09)

- Pin of record: leptos **0.8.22** (crates.io, published
  2026-10-05) with cargo-leptos **0.3.11** (published
  2026-10-02) — the qompass.ai site's pins, not the newest:
  latest stable is 0.8.23 (2026-10-31) and cargo-leptos 0.3.13
  (2026-11-30). Passes the 12-month release-recency check.
- Default-branch activity: the 0.9.0 pre-release line is in
  motion (0.9.0-rc2 published 2026-12-04); the book repository
  teaches the current 0.8 API. Passes the 6-month activity
  check.
- Death flags: none found — repository not archived, no
  deprecated / EOL / unmaintained notice (2026-12-09).
- Governance: Leptos project (Greg Johnston and contributors),
  `leptos-rs` GitHub organisation —
  https://github.com/leptos-rs/leptos/graphs/contributors

## Links

- Official documentation (the Leptos Book): https://book.leptos.dev/
- Reference / API (pinned): https://docs.rs/leptos/0.8.22/leptos/
- Repository: https://github.com/leptos-rs/leptos
- Changelog / releases: https://github.com/leptos-rs/leptos/releases
- Community / support: https://github.com/leptos-rs/leptos/discussions
