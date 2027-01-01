# AGENTS.md

Agent-facing pointer for this project (rendered from the wannier
Rust × rmcp `mcp-app-server` cell).

- **Stack:** Rust + rmcp `=3.8.0` (exact pin — the fleet pin of
  record, D-113, and the version the gunsmith MCP Apps pilot
  proved SEP-1865 against; an rmcp version move is a fleet event,
  never a drift). Toolchain: `rust-toolchain` in this directory.
  Transport: stdio only.
- **Protocol era:** modern only (2026-07-28). The era guard
  (`src/guard.rs`) fronts the SDK: `resources/list` and
  `prompts/list` are forwarded, `resources/read` and
  `prompts/get` are shape-validated (a missing or non-string
  `uri` / `name` is refused at the guard with `-32602`); unknown
  methods get `-32601` at the guard. Do not remove the resource
  or prompt methods from the guard's forward list — without
  them no App resource and no prompt can ever reach the SDK.
- **Apps law (SEP-1865):** the dashboard is an enhancement, never
  the only path. `dashboard_data` must return byte-identical text
  whether or not the client declared `io.modelcontextprotocol/ui`
  — its implementation never inspects the negotiated extensions.
  The two-session proof in `tests/apps.rs` is the gate; do not
  weaken it.
- **Instructions law (Convention 1):** the served instructions
  string is authored in `src/instructions.md`, embedded with
  `include_str!`, and set in `get_info` — never inline it in the
  handler. The limits tests at the bottom of `src/server.rs`
  hold it inside the client facts: non-empty, ≤ 2,048 chars
  total, first line ≤ 250 chars and self-sufficient, and no
  tool names that do not exist. Guidance:
  `docs/INSTRUCTIONS-AUTHORING.md`.
- **Prompts law:** the prompts primitive is served
  (`prompts/list` forwarded, `prompts/get` shape-validated at
  the guard). The shipped prompt is `summarize_dashboard`. A
  prompt is an enhancement in the Apps sense — never the only
  path to the data.
- **CSP law:** the dashboard resource's `_meta.ui.csp` allows no
  external origins and requests no host permissions. The page is
  one self-contained HTML file; payload JSON is embedded with
  `<` escaped so data can never close the script block.
- **Stdout is protocol.** Diagnostics go to stderr, always.
- **Core/handler split:** data behaviour lives in the pure core
  (`src/lib.rs`); `src/server.rs` owns protocol concerns;
  `src/app.rs` owns the Apps surface (advertisement, resource,
  page). New tools follow the same split.
- **Bounds are named:** the data document carries a named bound
  (`MAX_DATA_BYTES`), refused whole over it, never truncated.
- **Registry surfaces:** `server.json` and
  `.well-known/agent-card.json` describe this server; update both
  in the same change that adds, removes, or renames a tool.
- **Gates before done:** `cargo build`, `cargo test` (unit +
  `tests/apps.rs` two-session protocol proof),
  `cargo clippy -- -D warnings`, `cargo fmt --check`.
