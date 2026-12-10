# bundle-packaging — MCPB packaging add-on — bundle-ready packaging for any server template

A **cross-cutting packaging entry**, documented as an
**add-on, not a server**: any server template in this family
(the rmcp cells, or any estate MCP server) can adopt MCPB
packaging by adding this entry's payload beside its own — a
`manifest.json` at the bundle root describing the server
(manifest_version, identity, author, `server.type` +
`entry_point`, `user_config` prompts for secrets — declared,
never embedded), the bundle layout (`manifest.json`,
`server/`, optional icon/assets), and a digest record so an
installer or census can verify the bundle byte-for-byte.
Bundles are zip archives enabling one-click local installation
in hosts that support MCPB.

- **Taxonomy:** language `rust` · framework `mcpb` ·
  use-case `bundle-packaging` (PLAN vocabulary: MCP extension family).
- **Render address:**
  `wannier copy <wannier-repo>//cells/rust/templates/mcpb/bundle-packaging <dst> [--ref <ref>] [--data k=v]... [--defaults]`
- **Pins:** manifest_version pinned to `0.3`; server types pinned to node | python | binary | uv.
- **Source of record:** modelcontextprotocol/mcpb @ `70fe3b34cd6dff1b3bba046638edc72a6467a4fb` (mixed licence — Apache-2.0 for new contributions, existing code MIT, NOASSERTION: manifest field facts re-derived only, no text/code taken, read 2026-12-09).

## Decision tree — is this shape the right tool here?

1. **The server is consumed by fleet tooling over stdio/SSH**
   and its users already manage client config. Check: who
   installs this, and how? If the answer is the estate's own
   machinery, a bundle adds a second distribution shape. →
   **Plain loose shape** stays.
2. **A human should install the server into a desktop host
   with one click**, with config prompted at install. →
   **This add-on**, adopted beside the server template.
3. **The server is remote (HTTP).** Check: MCPB packages
   *local* servers. → **Not applicable** — remote members use
   Server Cards / the registry, not bundles.

**Recommendation:** Adopt per-server, where a desktop-host audience exists; the add-on never changes the server it packages.

## Comparison harness (Owner addendum, 2026-12-09 21:07 PT)

"If it makes sense to change tool calls to extensions/tasks/etc
with the MCP app please trial and compare first." Every entry in
this family ships the comparison harness shape: the payload's
`tests/comparison.rs` runs **the same workload** through the
plain tool-call shape and through this entry's extension shape,
and records the comparison table (correctness, latency /
round-trips, client-visible behaviour, failure modes) — the
filled table for this entry is `docs/COMPARISON.md`.
**Extension adoption is additive by default;** converting an
existing tool call into an extension mechanism happens only
where a recorded comparison favours it. The harness is part of
the gate battery below, not an optional extra.

## Gates (template-done, CELL-SHAPE §7 + TEMPLATE-STANDARD §3)

1. Renders via `wannier copy` with `--defaults` and with a named
   `--data` set; `wannier verify` on a render exits 0.
2. The rendered project builds green and `cargo test` passes —
   unit tests split validation / adversarial, plus the
   comparison-harness test (`tests/comparison.rs`).
3. Clippy `-D warnings` and `cargo fmt --check` pass on the render.
4. Rendered LICENSE passes the TEMPLATE-STANDARD checksum gate
   (canonical Apache-2.0 sha256
   `76f610361c92a105857f055f0e6d79fea5b532ac097b03b81e4694a3775feb4b`
   modulo the appendix copyright line, holder `Qompass AI`);
   the payload README carries the Variant B header kit.
5. Every `docs/snippets/` file compiles with `rustc` against the
   payload's language pins.
6. Conformance mapping: no bundle scenario exists in the conformance suite (@ 96a6f94) — the payload's manifest-validation + digest battery is the gate; the packaged server itself still answers core `server-initialize` / `tools-list` unchanged.
7. Docs pack complete: this README (decision tree above),
   `docs/ARCHITECTURE.md` (Mermaid), `docs/SNIPPETS.md`,
   `docs/LINKS.md` (dated evidence), `docs/COMPARISON.md`, and
   the `frameworks/` entry.

## Publish cues

Dry-run only (wannier never publishes): `cargo publish --dry-run`.


