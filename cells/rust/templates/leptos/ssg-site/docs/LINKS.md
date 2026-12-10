# Links — Leptos (official first)

Currency evidence checked **2026-12-09** against primary sources.

- **Official documentation (the Leptos Book):**
  https://book.leptos.dev/ — the edition of record for this cell;
  it teaches the 0.8 API line the pins implement.
- **Islands guide (the cell's pattern):**
  https://book.leptos.dev/islands.html — islands activation,
  `#[island]`, `hydrate_islands()`, and the book's own size
  measurements (24 KB static vs 274 KB fully hydrated).
- **WASM size chapter (the profile split + compression):**
  https://book.leptos.dev/deployment/binary_size.html
- **Rust API reference (pinned):**
  https://docs.rs/leptos/0.8.22/leptos/
- **Repository:** https://github.com/leptos-rs/leptos
- **Changelog / releases:** https://github.com/leptos-rs/leptos/releases
  and the crates.io version history
  (https://crates.io/crates/leptos/versions).
- **Build tool:** cargo-leptos —
  https://github.com/leptos-rs/cargo-leptos — releases at
  https://github.com/leptos-rs/cargo-leptos/releases; the pinned
  0.3.11 is the version the estate's site builds with.
- **Community / support:** https://github.com/leptos-rs/leptos/discussions
  and the Leptos Discord (linked from the repository).
- **Project site:** https://leptos.dev

## Currency summary (2026-12-09)

| Check | Evidence |
|---|---|
| Pin exists | `leptos` 0.8.22 on crates.io, published 2026-10-05; `cargo-leptos` 0.3.11 on crates.io, published 2026-10-02 (GitHub release v0.3.11, 2026-10-02) |
| Latest stable | leptos 0.8.23 (2026-10-31); cargo-leptos 0.3.13 (2026-11-30) — the cell pins the estate's versions of record, not the newest |
| Activity | 0.9.0 pre-release line in motion (0.9.0-rc2, 2026-12-04); default branch live (book + framework repos) |
| Death flags | None: not archived, no EOL/deprecation notice |
| Governance | Leptos project (Greg Johnston + contributors), `leptos-rs` GitHub organisation |
