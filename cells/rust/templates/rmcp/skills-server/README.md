# skills-server — Skills over MCP server template (SEP-2640)

A wannier cell that renders a server serving **Agent
Skills over MCP** (`io.modelcontextprotocol/skills`, Beta,
SEP-2640 Final): skills are exposed as MCP resources, listed
via `skills/list` with the SKILL.md frontmatter unchanged and a
**full file manifest** — every file's URI, SHA-256 digest, and
byte size — and fetched via `skills/get` + `resources/read`.
The host verifies size + digest of every file against the
retained manifest before use, and persisted approvals bind to
the exact URI+digest set. This is the gunsmith-side delivery
shape: the census stays the findability layer; this extension
is the delivery layer beneath it.

- **Taxonomy:** language `rust` · framework `rmcp` ·
  use-case `skills-server` (PLAN vocabulary: MCP extension family).
- **Render address:**
  `wannier copy <wannier-repo>//cells/rust/templates/rmcp/skills-server <dst> [--ref <ref>] [--data k=v]... [--defaults]`
- **Pins:** std-only Rust core (SHA-256 implemented in-crate, FIPS 180-4); recommended ceilings 512 files / 16 MiB per skill, per the extension.
- **Source of record:** modelcontextprotocol/ext-skills @ `c040fe23ec084fbb540390f994a50c8c75e72f7b` (Apache-2.0, read 2026-12-09) + audit §5.

## Decision tree — is this shape the right tool here?

1. **The consumer is a local process on the same machine** with
   filesystem access to the skill corpus. Check: does it need
   discovery + verified delivery, or just the file? → **Plain
   filesystem load** stays correct and simpler.
2. **A fleet client (Diver-side, phlow-side) must discover and
   load skills from the fleet's skill authority** with
   integrity evidence stronger than a filesystem read. →
   **Skills over MCP — this cell** (gunsmith-side; Bloch scope
   law: the Qompass corpus only — bespoke-side serving is a
   separate twin ruling).
3. **You want skill bodies on a public web surface.** → **Out
   of scope, ruled**: the registry publishes card metadata
   only, never SKILL.md bodies.

**Recommendation:** Serve skills over MCP inside the fleet, gunsmith-side, as the delivery layer under the census; filesystem loading remains the plain shape for local consumers.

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
6. Conformance mapping: `resources-*` server scenarios + core `server-initialize` (conformance @ 96a6f94) mapped onto the payload tests; manifest digest verification is the extension-specific gate.
7. Docs pack complete: this README (decision tree above),
   `docs/ARCHITECTURE.md` (Mermaid), `docs/SNIPPETS.md`,
   `docs/LINKS.md` (dated evidence), `docs/COMPARISON.md`, and
   the `frameworks/` entry.

## Publish cues

Dry-run only (wannier never publishes): `cargo publish --dry-run`.

## Experimental-domain notes (track-only, no templates)

- **Variants** (experimental-ext-variants @
  `cfc05d6f5eb8829f9896d44a6d47360bd15c3b5c`, Apache-2.0,
  SEP-2053, read 2026-12-09): one server exposing several
  variants of itself (tool sets / description verbosity per
  client) is the protocol-shaped cousin of gunsmith's
  index-first census (cheap index, detail on demand), which
  already solves the estate's context-cost problem without
  protocol machinery. **Track only** — no template, no wire
  adoption; revisit if variants reach Beta.
