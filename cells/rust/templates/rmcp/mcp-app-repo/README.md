# mcp-app-repo — Rust × rmcp consolidated fleet-shape template

A wannier cell that renders a complete MCP repo in the fleet
shape of record — not just a server: the identity layer, the
build spine, the front door, and the estate wiring, from birth.
It consolidates what the fleet-shape audit
(`~/workspace/fleet-shape-audit-20261211/AUDIT.md`) found scattered
or missing across 53 members into ONE stampable template,
assembled from proven parts:

- **Server surface** — the `mcp-app-server` cell's payload,
  generalised: rmcp `=3.8.0`, modern era only (2026-07-28), the
  era guard, one MCP Apps dashboard (SEP-1865) with the
  two-session protocol proof as its gate, the comparison harness.
- **Identity layer** — `server.json` named by the registry name
  (`io.github.qompassai/<name>` | `io.github.NTRanch/<name>`)
  and `.well-known/agent-card.json` whose invocation is the /opt
  path of record (`/opt/<name>/bin/<bin>`) — the audit's S1
  defect class designed out.
- **Client wiring (§8)** — a root `.mcp.json` in the spine:
  the rendered repo names its own server in the shared
  `mcpServers` shape, its invocation identical to the agent
  card's, so a fresh clone self-describes the server its own
  development uses. Self-only by convention — other fleet
  servers join a repo's file only where its development
  genuinely uses them, never by default.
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
  kind=mcp roadmap, memory tree, skills slot) and SCIP index generation
  (`scripts/scip-index.sh`, `nix run .#scip`, CI step) with the
  generated files gitignored. Wiring doc: the payload's
  `docs/INDEXING.md`.
- **README skeleton** — the NTRanch/Ache format exactly: hero
  slot, badge row, italic tagline, Quickstart, Install (nix
  first), Configure, Connect a client, Use it, About, Start
  here, Roadmap.
- **Tasks (SEP-2663)** — the extension WIRED and advertised:
  the handler advertises `io.modelcontextprotocol/tasks`, the
  guard forwards the three lifecycle methods, the lifecycle
  runs on rmcp's `TaskManager`, and `src/tasks.rs` carries the
  adoption policy plus the proof fixture (`--tasks-fixture`,
  gated by `tests/tasks.rs`). Adoption stays per-tool, for
  genuinely long or approval-gated tools, behind a recorded
  comparison: the shipped policy augments no tool, because the
  family's own decision tree forbids task handles on subsecond
  tools and this template's one tool is subsecond. Doctrine
  (incl. the broker seam): the payload's `docs/TASKS.md`.

- **Taxonomy:** language `rust` · framework `rmcp` ·
  use-case `mcp-app-repo`.
- **Render address:**
  `wannier copy <wannier-repo>//cells/rust/templates/rmcp/mcp-app-repo <dst> [--ref <ref>] [--data k=v]... [--defaults]`
- **Pins:** rmcp `=3.8.0` (fleet pin, D-113), tokio `=1.54.1`,
  serde `=1.0.230`, serde_json `=1.0.157`; nixpkgs
  `7a0f122f…` (estate pin), fenix `d30cd5c9…`; toolchain
  nightly-2026-10-30.

## Placement decision — own use-case entry

A sibling of `mcp-app-server`, not an edit to it: the base cell
stays the Apps-only stamp; this cell is the full-repo stamp.
Same reasoning as the base cell's own placement (cells are the
unit of landing; questions parameterise a render, they do not
fork a payload's shape). If the two are ever consolidated, that
is a supersession through the catalogue, not an edit in flight.

## Docs pack

`docs/` is carried from `mcp-app-server` (ARCHITECTURE,
EXTENSIONS, SNIPPETS, LINKS, COMPARISON) — it documents the
Apps surface this cell's payload generalises. The consolidated
shape itself is documented here and in the payload's AGENTS.md
+ docs/INDEXING.md.

## Gates (template-done, CELL-SHAPE §7 + TEMPLATE-STANDARD §3)

1. Renders via `wannier copy` with `--defaults` (qompassai) and
   with a named `--data` set (account=ntranch); `wannier verify`
   on each render exits 0.
2. Each rendered project builds green: `cargo test` (unit +
   two-session Apps proof + comparison harness + Tasks core),
   `clippy -D warnings`, `cargo fmt --check`.
3. Rendered LICENSE passes the canonical checksum gate modulo
   the appendix holder line, per account.
4. Rendered flake: `nix flake check` green and `nix build`
   produces the server binary, per variant.
5. Shape audit of the renders: identity files present, card
   invocation is the /opt path, server.json name is the
   registry name, spine complete, badges present.

## Standing rule — additive by default, conversions are trialled

Extension adoption is additive by default; converting an
existing tool call into a Task/App/extension mechanism requires
a trial-and-compare on the same workload recorded before the
conversion. The payload ships the comparison harness
(`tests/comparison.rs` + the cell's `docs/COMPARISON.md`).

## Publish cues

Dry-run only (wannier never publishes): `cargo publish --dry-run`.
