# AGENTS.md

Agent-facing pointer for this project (rendered from a wannier
MCP-extension family cell).

- **Stack:** Rust, std-only core (`src/lib.rs`) — domain
  behaviour is pure and testable without the wire; the stdio
  line protocol lives in `src/main.rs`. Toolchain:
  `rust-toolchain` in this directory.
- **Protocol era:** modern only (2026-07-28).
- **Stdout is protocol.** Diagnostics go to stderr, always.
- **Events law:** poll mode ONLY. `events/stream` and `events/subscribe` must never be added without a new Owner ruling (webhook = SSRF-shaped). Payloads are untrusted data — minimal, never instructions.
- **Comparison law (Owner addendum, 2026-12-09 21:07 PT):**
  extension adoption is additive by default. Do not convert a
  plain tool call into the extension shape without a recorded
  comparison (`tests/comparison.rs`) favouring the conversion.
- **Gates before done:** `cargo build`, `cargo test`,
  `cargo clippy -- -D warnings`, `cargo fmt --check`.
