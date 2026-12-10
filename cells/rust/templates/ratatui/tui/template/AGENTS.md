# AGENTS.md

Agent-facing pointer for this project (rendered from the wannier
Rust × ratatui `tui` cell).

- **Stack:** Rust + ratatui `=0.30.2` with the crossterm backend,
  crossterm `=0.29.0` for events (exact pins; a ratatui move changes
  widget APIs and buffer semantics — it is a deliberate act, never
  a drift). Toolchain: `rust-toolchain` in this directory.
- **State/render split:** the state machine and all rendering live
  in the library (`src/lib.rs`) as a function of `App` state;
  `src/main.rs` owns only the terminal (raw mode, alternate screen,
  event poll, restore-on-exit). New behaviour goes in the library,
  where it is testable headlessly.
- **Terminal restoration is a hard rule:** every exit path —
  success, error, panic-adjacent early return — restores raw mode
  and leaves the alternate screen. Never add an exit that skips it.
- **Bounds are named:** caller-controlled sizes carry a named bound
  enforced before work begins (see `MAX_ITEMS`). Refusals are
  whole, never truncate-and-continue. Selection clamps; it does
  not wrap.
- **Headless verdicts:** rendering claims are proven against
  `TestBackend` buffers in tests (`tests/smoke.rs`), never by
  eyeballing a live terminal. State plainly when a check is
  headless-only.
- **Gates before done:** `cargo build`, `cargo test` (library unit
  tests + `tests/smoke.rs` headless render smoke),
  `cargo clippy -- -D warnings`, `cargo fmt --check`.
