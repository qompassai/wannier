# AGENTS.md

Agent-facing pointer for this project (rendered from the wannier
Rust × Leptos `ssg-site` cell).

- **Stack:** Rust + Leptos `=0.8.22` in **islands mode**, built by
  cargo-leptos `=0.3.11`, prerendered by `scripts/prerender.sh`
  into static `dist/`. Toolchain: `rust-toolchain.toml` (dated
  nightly pin). Exact pins on purpose — a version move is a
  deliberate act.
- **Islands discipline:** pages are server components
  (`src/pages/`); interactivity exists ONLY as small `#[island]`
  components in `src/islands.rs`. Never hydrate the whole app
  (`hydrate_body` is forbidden here), never make a page itself an
  island, and keep islands small — every island line is WASM the
  visitor downloads.
- **The budget is a gate:** the built WASM must stay at or under
  250,000 raw bytes (`scripts/check-wasm-budget.sh`). A change
  that breaks the budget has broken the site's shape, whatever
  else it does.
- **Adding a page = four touches:** the page component under
  `src/pages/`, its `pub mod` line in `src/pages/mod.rs`, its
  `Route` in `src/app.rs`, and its path in `src/routes.rs`
  (`ROUTES` — the prerender script reads the list from there,
  so it is never a fifth touch).
- **CSP hashes:** `src/main.rs` pins Leptos' inline bootstrap by
  sha256 hash. A Leptos upgrade changes those script bodies and
  silently kills hydration under the policy — re-pin the hashes
  from the built `dist/` HTML in the same commit as any Leptos
  version move, and keep the edge config's copy of the policy in
  sync.
- **Profiles:** the WASM library builds under
  `[profile.wasm-release]` (size); the server binary under
  `[profile.release]` (speed). Do not merge them back into one
  profile.
- **Gates before done:** `cargo leptos build --release`,
  `scripts/prerender.sh`, `scripts/check-wasm-budget.sh`,
  `cargo test`, `cargo clippy --features ssr -- -D warnings`,
  `cargo fmt --check`.
- **Serving:** `dist/` is static; serve it with the CSP from
  `src/main.rs` at the edge, and serve the `.wasm` **compressed**
  (gzip/brotli) — an uncompressed WASM is the single largest
  avoidable cost on a site of this shape.
