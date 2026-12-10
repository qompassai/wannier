# rmcp — Rust

- **Verdict:** CURRENT (2026-12-09, after re-check — see below)
- **What it is:** The official Rust SDK for the Model Context
  Protocol: server and client handlers, tool/prompt/resource
  routing with macro-generated schemas, and transports (stdio,
  child-process, streamable HTTP). It is a library, not a server
  framework in the web sense: the process, state, and tool logic
  are the project's own.
- **Use-case fit:** The right tool for MCP servers in Rust —
  local stdio tool servers spawned by MCP hosts, and (with the
  HTTP transport features) network-reachable servers. It is the
  estate's MCP fleet standard (D-113, modern protocol era only,
  2026-07-28). Not the right tool when the server must live inside
  an existing Go service (use the MCP Go SDK) or a TypeScript-first
  codebase with no Rust in the deploy path (use the TypeScript SDK).
- **Wannier cell:** `cells/rust/templates/rmcp/mcp-server` in
  qompassai/wannier — stdio transport, exact pins, committed
  lockfile, a ping-class tool plus one real bounded tool, registry
  surfaces (`server.json`, agent card), gated snippets.
- **STACK-FIT:** Tier A, workflow W6 (PLAN §2; the MCP programme's
  43 servers are the consumer).

## Maintenance evidence (re-checked 2026-12-09)

The 2026-11-29 frameworks-research verdict for rmcp was
UNVERIFIED (a rate-limited pass, no adverse evidence). The checks
were re-run firsthand on 2026-12-09 before this cell pinned:

- Latest release: rmcp **3.13.0** — crates.io `max_stable_version`
  3.13.0 (updated 2026-12-09T14:53:55Z) and GitHub release
  `rmcp-v3.13.0` (published 2026-12-09T14:54:08Z) agree. Passes
  the 12-month release-recency check.
- Default-branch activity: commit `ccceebcac592` on 2026-12-09,
  repository `pushed_at` 2026-12-09T18:59:50Z — passes the
  6-month activity check.
- Death flags: none found — repository not archived, no
  deprecated / EOL / unmaintained notice (2026-12-09).
- Governance: the official Model Context Protocol project —
  https://github.com/modelcontextprotocol/rust-sdk/graphs/contributors

## Links

- Official documentation: https://docs.rs/rmcp
- Repository: https://github.com/modelcontextprotocol/rust-sdk
- Changelog / releases: https://github.com/modelcontextprotocol/rust-sdk/releases
- crates.io: https://crates.io/crates/rmcp
- MCP specification: https://modelcontextprotocol.io/specification/2026-07-28
