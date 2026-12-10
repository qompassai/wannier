# task-server — Rust × rmcp MCP Tasks server template

A wannier cell that renders a Rust × rmcp MCP server whose
long-running tool runs are exposed as **MCP Tasks**
(`io.modelcontextprotocol/tasks`, Beta, intended destination
Core): a request may be answered with a durable task handle
instead of blocking; clients poll `tasks/get`, answer
mid-flight input through `tasks/update` (status
`input_required` — the operator-hold shape), and may
`tasks/cancel` cooperatively. When the client did not negotiate
the extension, the server degrades gracefully to the plain
synchronous result — same bytes, no handle.

- **Taxonomy:** language `rust` · framework `rmcp` ·
  use-case `task-server` (PLAN vocabulary: MCP extension family).
- **Render address:**
  `wannier copy <wannier-repo>//cells/rust/templates/rmcp/task-server <dst> [--ref <ref>] [--data k=v]... [--defaults]`
- **Pins:** rmcp `=3.8.0` (fleet pin, D-113), tokio `=1.54.1`, serde `=1.0.230`, serde_json `=1.0.157`.
- **Source of record:** modelcontextprotocol/ext-tasks @ `09781e83a0ff0367b7df591ceb21ad9562d0e229` (Apache-2.0, read 2026-12-09) + the estate audit `~/workspace/mcp-extensions-audit-20261209/AUDIT.md` §4.

## Decision tree — is this shape the right tool here?

1. **The tool finishes in well under a second and never waits
   on a human.** Check: time the handler; if it is subsecond and
   hold-free, a task handle is pure overhead. → **Plain tool
   call** (the comparison harness in this cell records exactly
   this cost: 1 round-trip vs 3).
2. **The run is long, or pauses for an operator decision**
   (approval gates, external job systems, call-now/fetch-later).
   Check: name the hold or the minute-scale runtime. →
   **Tasks — this cell**, with the hold surfaced as
   `input_required`.
3. **You are waiting on work you did not start** (an upstream
   system emits occurrences). Check: who initiated the work?
   If nobody here did, that is Events, not Tasks. → **The
   events-poll-server cell.**

**Recommendation:** Tasks wherever a tool's runtime is genuinely long or approval-gated (the phlow shape); plain calls everywhere else. Per-tool, never blanket.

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
6. Conformance mapping: `tasks-lifecycle` (conformance @ 96a6f94; named in the baseline example in its README) plus core `server-initialize`, `tools-list`, `tools-call-*` mapped onto the payload tests.
7. Docs pack complete: this README (decision tree above),
   `docs/ARCHITECTURE.md` (Mermaid), `docs/SNIPPETS.md`,
   `docs/LINKS.md` (dated evidence), `docs/COMPARISON.md`, and
   the `frameworks/` entry.

## Publish cues

Dry-run only (wannier never publishes): `cargo publish --dry-run`.

## Experimental-domain notes (track-only, no templates)

- **Interceptors** (experimental-ext-interceptors @
  `b488d14e34564dbe4e325632bd73d5f29b25af78`, Apache-2.0,
  SEP-2624, read 2026-12-09): middleware intercepting MCP
  operations is phlowgard's shape — `decide()` is the estate's
  authorisation interceptor, and a task's `input_required` hold
  is where an interceptor's question reaches the operator.
  Pattern awareness only; nothing built. If interceptors reach
  Beta, phlowgard is the candidate implementation.
- **Variants** (experimental-ext-variants @
  `cfc05d6f5eb8829f9896d44a6d47360bd15c3b5c`, Apache-2.0,
  SEP-2053, read 2026-12-09): track-only estate-wide; see the
  skills-server cell for the family note.
