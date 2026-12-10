# events-poll-server — MCP Events server template — poll mode only (SEP-3415)

A wannier cell for **MCP Events**
(`io.modelcontextprotocol/events`, Beta, SEP-3415) in
**poll mode only**: the server advertises named, subscribable
event types (`events/list` with subscription-argument and
payload schemas), and clients poll `events/poll` with a cursor
— at-least-once resumption, `eventId` deduplication,
`truncated: true` signalling an unrecoverable gap, `maxAgeMs`
bounding replay. **Push (`events/stream`) and webhook
(`events/subscribe`) are explicitly out**: a webhook makes a
fleet server dial out to client-supplied URLs — an SSRF-shaped
surface, excluded by Owner ruling (2026-12-09). Payloads are
untrusted data: minimal payloads, detail fetched via tools.

- **Taxonomy:** language `rust` · framework `rmcp` ·
  use-case `events-poll-server` (PLAN vocabulary: MCP extension family).
- **Render address:**
  `wannier copy <wannier-repo>//cells/rust/templates/rmcp/events-poll-server <dst> [--ref <ref>] [--data k=v]... [--defaults]`
- **Pins:** std-only Rust core; delivery modes pinned to `["poll"]` — the mode list is a named constant the adversarial tests assert.
- **Source of record:** the extensions overview + audit §7 (SEP-3415 Final) — no dedicated repo exists among the twelve for Events; the audit is the estate's firsthand record, checked 2026-12-09.

## Decision tree — is this shape the right tool here?

1. **The client is waiting on work it started.** Check: who
   initiated the work? If the client did, that is Tasks.
   → **The task-server cell.**
2. **Occurrences arrive from an upstream system and a client
   needs them over MCP**, tolerating poll latency. →
   **Events, poll mode — this cell.**
3. **You need server-initiated delivery** (push stream or a
   webhook callback). → **Out of scope by ruling.** Webhook is
   an SSRF-shaped surface; revisit only on a named Owner
   ruling, never by template default.

**Recommendation:** Poll mode for MCP-shaped event consumers (serve-verdict and drift signals are the estate's candidates); the file/hook fabric stays the plain shape for estate-internal consumers.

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
6. Conformance mapping: core `server-initialize`, `tools-list` (conformance @ 96a6f94) mapped onto the payload tests; the extension-specific gates are the poll-cursor and mode-refusal tests (webhook/push methods answer -32601 — they do not exist).
7. Docs pack complete: this README (decision tree above),
   `docs/ARCHITECTURE.md` (Mermaid), `docs/SNIPPETS.md`,
   `docs/LINKS.md` (dated evidence), `docs/COMPARISON.md`, and
   the `frameworks/` entry.

## Publish cues

Dry-run only (wannier never publishes): `cargo publish --dry-run`.


