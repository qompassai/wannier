# AGENTS.md

Agent-facing pointer for this project (rendered from the wannier
Rust × rmcp `mcp-server` cell).

- **Stack:** Rust + rmcp `=3.13.0` (exact pin; an rmcp version move
  is a fleet event under D-113, never a drift). Toolchain:
  `rust-toolchain` in this directory. Transport: stdio only.
- **Protocol era:** modern only (2026-07-28). `get_info` advertises
  exactly that era; do not add legacy-era negotiation.
- **Stdout is protocol.** Diagnostics go to stderr, always. A log
  line, debug print, or stray `println!` on stdout corrupts the
  session.
- **Core/handler split:** tool behaviour lives in the pure core
  (`src/lib.rs`) and is unit-tested there; `src/server.rs` only
  decodes parameters, calls the core, and maps refusals onto MCP
  error codes. New tools follow the same split.
- **Bounds are named:** every caller-controlled input carries a
  named bound enforced before work begins (see `MAX_TEXT_BYTES`).
  Refusals are whole, never truncate-and-continue.
- **Registry surfaces:** `server.json` and
  `.well-known/agent-card.json` describe this server to registries
  and client-config generators; update both in the same change that
  adds, removes, or renames a tool.
- **Gates before done:** `cargo build`, `cargo test` (unit +
  `tests/protocol.rs` protocol smoke), `cargo clippy -- -D warnings`,
  `cargo fmt --check`.
