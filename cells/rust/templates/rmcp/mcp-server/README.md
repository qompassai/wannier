# mcp-server — Rust × rmcp framework template

A wannier cell that renders a minimal-but-real MCP server on rmcp,
the official Rust MCP SDK: stdio transport, modern protocol era
only (2026-07-28, fleet standard D-113), exact version pins, a
committed lockfile, and two real tools — `ping` (liveness/echo) and
`word_count` (exact text counts under a named input bound). The
estate's MCP fleet (43 servers) is built on this shape; this cell
codifies it from the shipping exemplars (theodolite, fathom).

- **Taxonomy:** language `rust` · framework `rmcp` ·
  use-case `mcp-server` (PLAN vocabulary: `mcp-server`).
- **Render address:**
  `wannier copy <wannier-repo>//cells/rust/templates/rmcp/mcp-server <dst> [--ref <ref>] [--data k=v]... [--defaults]`
- **Pins (crates.io, re-checked 2026-12-09):** `rmcp` =3.13.0,
  `tokio` =1.54.1, `serde` =1.0.230, `serde_json` =1.0.157.
  Toolchain: `rust-toolchain` from the base Rust cell.

## Decision tree — is rmcp the right tool here?

Work the branches in order; each condition is checkable before you
write code.

1. **The server must live inside an existing Go service** and share
   its process, types, and release train. Check: name the Go service
   that would host it; if there is none, this branch does not apply.
   → **MCP Go SDK** (the estate's Go mcp-server cell, for
   rose-adjacent services only).
2. **The server is a thin front over web APIs** and the team and
   codebase are TypeScript-first, with no Rust anywhere in the
   deploy path. Check: the deploy target already runs Node; if it
   would need a Node runtime added just for this server, it does
   not pay for itself. → **TypeScript MCP SDK.**
3. **The tool surface is one fixed request/response pair** with no
   discovery, no schema, and no second client ever. Check: write
   down the second client; if a real one exists — an inspector, a
   registry, another host — this branch is already false.
   → **Hand-rolled JSON-RPC** (and accept owning the protocol).
4. **Clients must reach the server over the network**, not as a
   spawned subprocess. Check: the client config names a URL, not a
   command. → **rmcp with the streamable-HTTP transport** — same
   SDK and handler shape as this cell; add the transport features
   and an auth story deliberately, do not start there.
5. **A local tool server for MCP hosts** — spawned per session,
   speaking the modern era, with typed tools and a Rust core the
   tools can be tested against without a transport. Check: the
   client launches a command and speaks over its stdio.
   → **rmcp over stdio — this cell.**

**Recommendation:** for estate MCP work, rmcp over stdio via this
cell is the default — it is the fleet standard (D-113). Escalate
to branches 1–4 only when their checkable condition is actually
met.

## Gates (evidence of record, 2026-12-09)

1. Renders via `wannier copy` with `--defaults` and with a named
   `--data` set; both renders build; `wannier verify` on a render
   exits 0.
2. In each render: `cargo build`, `cargo test` (core unit tests —
   validation and adversarial — plus the `tests/protocol.rs`
   protocol smoke driving the real rmcp client in-process),
   `cargo clippy -- -D warnings`, `cargo fmt --check` — all green.
3. Snippet gate: every `docs/snippets/` file compiles against the
   pin (`=3.13.0`) as an example target in a scratch crate sharing
   the payload's dependency pins.
4. Rendered LICENSE passes the TEMPLATE-STANDARD checksum gate for
   the chosen `license_kind` (byte-identical to the canonical text
   modulo the appendix copyright line: `Copyright 2026 Qompass AI`).
5. Smoke mechanism, stated plainly: the protocol smoke is
   in-process (duplex transport, real client ↔ real server). No
   external MCP host was driven; client compatibility beyond the
   rmcp client is not claimed.

## Publish cues

Dry-run only (wannier never publishes): `cargo publish --dry-run`.

## Docs pack

- `docs/ARCHITECTURE.md` — project structure and data flow (Mermaid).
- `docs/SNIPPETS.md` + `docs/snippets/` — severity-tagged rule
  entries (TEMPLATE-STANDARD §6 format) with gated snippets.
- `docs/LINKS.md` — official links with dated currency evidence,
  including the UNVERIFIED → CURRENT re-check of record.
- Framework entry: `cells/rust/template/frameworks/rmcp/README.md`.
