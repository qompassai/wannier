# server-card — Server Card generation template (SEP-2127)

A wannier cell for the **card-generation entry**: a small
Rust tooling shape that derives a member's **Server Card**
(SEP-2127, Beta) as a static JSON artefact — identity plus, only
where a real remote endpoint of record exists, its remote
transport block. Cards deliberately exclude primitives and
capabilities (those are live, per-session facts), carry no
credential material, and a stdio-only member's card contains
**no invented endpoint**: identity only. Generation is a
derived-artefact act (same census, same supersession discipline
as the registry entry), not a new authoring burden.

- **Taxonomy:** language `rust` · framework `rmcp` ·
  use-case `server-card` (PLAN vocabulary: MCP extension family).
- **Render address:**
  `wannier copy <wannier-repo>//cells/rust/templates/rmcp/server-card <dst> [--ref <ref>] [--data k=v]... [--defaults]`
- **Pins:** std-only Rust core; card `$schema` = `https://static.modelcontextprotocol.io/schemas/v1/server-card.schema.json`.
- **Source of record:** modelcontextprotocol/ext-server-card @ `28db12c9b4a379489d46e49bf1bd4a991f05c9b7` (Apache-2.0, read 2026-12-09; its README still carries the Experimental banner — the extensions overview's Beta is the stage of record, per the audit §6) + audit §6.

## Decision tree — is this shape the right tool here?

1. **The member is stdio-only and has no remote endpoint.**
   Check: is there a streamable-HTTP URL of record? If not, the
   card is identity-only — or not generated at all. → **Identity-
   only card, or skip**; never invent an endpoint.
2. **The member has a real remote endpoint** and external
   crawlers / catalogues should find it pre-connection. →
   **This cell**, card generated beside the registry entry.
3. **You need the member's tools or capabilities.** Check: those
   are runtime facts. → **`server/discover` / the live server**,
   never the card.

**Recommendation:** Generate cards as registry-derived artefacts for members with real remote endpoints; identity-only (or none) for stdio members.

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
6. Conformance mapping: core `server-initialize` (the live side the card never replaces) mapped onto the payload tests; card validation follows the ext-server-card repo's own examples discipline (valid documents validate, invalid ones refuse).
7. Docs pack complete: this README (decision tree above),
   `docs/ARCHITECTURE.md` (Mermaid), `docs/SNIPPETS.md`,
   `docs/LINKS.md` (dated evidence), `docs/COMPARISON.md`, and
   the `frameworks/` entry.

## Publish cues

Dry-run only (wannier never publishes): `cargo publish --dry-run`.

## Experimental-domain notes (track-only, no templates)

- **Tool annotations** (experimental-ext-tool-annotations @
  `fecace78a9552f70ba735d750fc3c4b190e20429`, licence
  NOASSERTION — names and shapes noted, nothing taken, read
  2026-12-09): two draft identifiers split from SEP-1913 —
  `io.modelcontextprotocol/trust-annotations` (a small
  `sensitive`/`untrusted` vocabulary on result `_meta` plus an
  `evidenceRef` pointer) and
  `io.modelcontextprotocol/action-metadata`
  (`inputMetadata`/`returnMetadata`/outcome classifiers incl.
  `requires_review`). **Convergence:** the registry's RATINGS
  ruling already reserved `verification.tool_classes` (per-tool
  MCP-Top-10 risk classes with a basis line) as the estate's
  per-tool risk surface. When the tool_classes classifier is
  built, its output shape is checked against
  `action-metadata`'s classifiers before the estate mints its
  own vocabulary in a second place. No wire adoption now.
