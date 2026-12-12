# mcp-salvo-server — Rust × rmcp fleet-shape template, Salvo-hosted HTTP face

A wannier cell that renders the complete MCP repo in the fleet
shape of record — the same consolidated shape as
`mcp-app-repo` — with one deliberate difference: the transport.
Where `mcp-app-repo` serves stdio behind an era guard, this
cell serves **streamable HTTP on Salvo**, for the servers whose
named need is an HTTP face (remote or browser-reachable
clients, a served agent card, webhooks, WS/SSE surfaces). The
framework-choice note that governs when to pick this cell over
the stdio cell or axum lives in `docs/FRAMEWORK-CHOICE.md`.

- **Server surface** — rmcp `=3.8.0`, modern era only
  (2026-07-28), hosted on Salvo `=1.3.0` through Salvo's
  tower-compat adapter (`src/http.rs`): the MCP endpoint is
  rmcp's `StreamableHttpService` mounted behind hoops — CORS
  deny-by-default, an optional bearer gate (`MCP_AUTH_TOKEN`,
  a deployment stub), and a named request-body bound. Era
  discipline is carried by rmcp's negotiating transport
  (`server/discover` opens sessions; legacy `initialize` is
  refused) — there is no stdio guard on this face. One MCP
  Apps dashboard (SEP-1865) with the wire proof as its gate,
  the two-shape comparison harness re-driven over HTTP.
- **Identity layer** — `server.json` named by the registry
  name (`io.github.qompassai/<name>` |
  `io.github.NTRanch/<name>`) with a streamable-http transport
  naming the endpoint of record, and
  `.well-known/agent-card.json` whose invocation is that same
  endpoint. The running server serves the card at
  `/.well-known/agent-card.json`, byte-identical to the filed
  copy — the served bytes and the identity record cannot drift.
- **Account parameterisation** — one `account` question
  (qompassai | ntranch) drives the copyright holder (Qompass AI
  | Nice Thoughts Ranch), registry name, provider, and
  repository URLs. Parameterised, never duplicated.
- **Licence** — the canonical Apache-2.0 text (checksum gate:
  sha256 `76f61036…` modulo the appendix copyright line). No
  licence choice: the fleet shape mandates it.
- **Maximal flake** — one root `flake.nix` carrying the fenix
  toolchain (from `rust-toolchain.toml`, the estate pin
  nightly-2026-10-30), a buildRustPackage package (gate battery
  as its check), apps (serve + scip), checks, a devShell, and
  the alphabetical 11-field `metadata` output.
- **Bloch + SCIP wiring** — the `.agents/` skeleton (lane label,
  kind=mcp roadmap, memory tree, skills slot) and SCIP index
  generation (`scripts/scip-index.sh`, `nix run .#scip`, CI
  step) with the generated files gitignored. Wiring doc: the
  payload's `docs/INDEXING.md`.
- **README skeleton** — the NTRanch/Ache format exactly: hero
  slot, badge row, italic tagline, Quickstart, Install (nix
  first), Configure, Connect a client, Use it, About, Start
  here, Roadmap.
- **Tasks (SEP-2663)** — the extension WIRED and advertised:
  the handler advertises `io.modelcontextprotocol/tasks`, the
  lifecycle runs on rmcp's `TaskManager`, and `src/tasks.rs`
  carries the adoption policy plus the proof fixture
  (`--tasks-fixture`, gated by `tests/http.rs` — whose header
  legs also carry the `tasks-request-headers` scenario the
  stdio cell names as binding the first HTTP-serving lane).
  Adoption stays per-tool, for genuinely long or
  approval-gated tools, behind a recorded comparison: the
  shipped policy augments no tool. Doctrine (incl. the broker
  seam and the HTTP-face addendum): the payload's
  `docs/TASKS.md`.

- **Taxonomy:** language `rust` · framework `rmcp` ·
  use-case `mcp-salvo-server`.
- **Render address:**
  `wannier copy <wannier-repo>//cells/rust/templates/rmcp/mcp-salvo-server <dst> [--ref <ref>] [--data k=v]... [--defaults]`
- **Pins:** rmcp `=3.8.0` (fleet pin, D-113), Salvo `=1.3.0`
  (the version the tower-compat seam was proven against,
  2026-12-12), tokio `=1.54.1`, serde `=1.0.230`, serde_json
  `=1.0.157`; nixpkgs `7a0f122f…` (estate pin), fenix
  `d30cd5c9…`; toolchain nightly-2026-10-30.

## Placement decision — own use-case entry

A sibling of `mcp-app-repo`, not an edit to it: the stdio cell
stays the default stamp (the estate default is no web
framework); this cell is the HTTP stamp, chosen when a named
need exists. Same reasoning as the consolidated cell's own
placement (cells are the unit of landing; questions
parameterise a render, they do not fork a payload's shape). If
the two are ever consolidated, that is a supersession through
the catalogue, not an edit in flight.

## Docs pack

`docs/` carries the Apps docs pack (ARCHITECTURE, EXTENSIONS,
SNIPPETS, LINKS, COMPARISON) adapted to the HTTP face, plus
`docs/FRAMEWORK-CHOICE.md` — the estate's framework
decision-support note (Salvo vs axum vs stdio-default vs the
edge, and the surfacing rule for when two or more fit). The
Salvo review of record:
`~/workspace/salvo-templates-20261212/RECORD.md`.

## Gates (template-done, CELL-SHAPE §7 + TEMPLATE-STANDARD §3)

1. Renders via `wannier copy` with `--defaults` (qompassai) and
   with a named `--data` set (account=ntranch); `wannier verify`
   on each render exits 0.
2. Each rendered project builds green: `cargo test` (unit +
   `tests/http.rs` wire proof + comparison harness),
   `clippy -D warnings`, `cargo fmt --check`.
3. Rendered LICENSE passes the canonical checksum gate modulo
   the appendix holder line, per account.
4. Rendered flake: `nix flake check` green and `nix build`
   produces the server binary, per variant.
5. Shape audit of the renders: identity files present, card
   endpoint is the bind of record, server.json name is the
   registry name, spine complete, badges present.

## Standing rule — additive by default, conversions are trialled

Extension adoption is additive by default; converting an
existing tool call into a Task/App/extension mechanism requires
a trial-and-compare on the same workload recorded before the
conversion. The payload ships the comparison harness
(`tests/comparison.rs` + the cell's `docs/COMPARISON.md`).

## Publish cues

Dry-run only (wannier never publishes): `cargo publish --dry-run`.
