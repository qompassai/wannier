# mcp-app-server — Rust × rmcp framework template (MCP Apps)

A wannier cell that renders an rmcp MCP server with one MCP Apps
dashboard (SEP-1865, `io.modelcontextprotocol/ui`): the extension
advertised with the Apps HTML MIME type, the resources capability
enabled, the dashboard served as a `ui://` resource rendered at
read time from live server data, the era guard forwarding the
resource methods, and the linked tool returning byte-identical
text with or without the extension negotiated. It generalises
the gunsmith pilot (gunsmith 0.4.0, `250f4a0` on
`pax/gunsmith-apps-pilot-20261209`; audit
`~/workspace/mcp-extensions-audit-20261209/AUDIT.md` §3 + §10
addendum) into a reusable template.

- **Taxonomy:** language `rust` · framework `rmcp` ·
  use-case `mcp-app-server` (PLAN vocabulary: `mcp-server` with
  an Apps surface).
- **Render address:**
  `wannier copy <wannier-repo>//cells/rust/templates/rmcp/mcp-app-server <dst> [--ref <ref>] [--data k=v]... [--defaults]`
- **Pins (checked 2026-12-09):** `rmcp` =3.8.0 (the fleet pin of
  record, D-113, and the pilot's proven version — see
  docs/LINKS.md for the sibling-cell divergence note),
  `tokio` =1.54.1, `serde` =1.0.230, `serde_json` =1.0.157.
  Toolchain: `rust-toolchain` from the base Rust cell.

## Placement decision — own use-case entry, not a variant

This cell is its **own framework entry** —
`cells/rust/templates/rmcp/mcp-app-server`, a second use-case
under the existing `rmcp` framework — not a variant of the
sibling `mcp-server` cell. Reasoning, on the census evidence:

1. **Apps is not a framework.** The SDK, pin family, transport,
   era guard, and handler shape are identical to `mcp-server`'s;
   a new framework directory would mint a distinction the code
   does not have. The framework stays `rmcp`.
2. **But it is a distinct use-case, and use-case cells are the
   wannier unit of landing.** Precedent in-tree: Slint carries
   `desktop-app` and `android-app` as separate use-case cells
   under one framework. An Apps server differs from a plain
   server in capability surface (extension + resources), in its
   gate (the two-session protocol proof), and in its docs pack —
   the three things a cell exists to carry.
3. **A variant was not landable.** Wannier cells have no variant
   mechanism in the shape of record (CELL-SHAPE §2–§3: a cell is
   a directory + `wannier.yml` + payload; questions parameterise
   a render, they do not fork the payload's protocol surface).
   Encoding Apps as a question on `mcp-server` would mean the
   base cell's payload conditionally grows a second protocol
   surface and a second gate battery — and, decisively, at
   landing time the `mcp-server` cell existed only as
   uncommitted files in its own tranche-2 lane's worktree
   (`pax/wannier-t2-rmcp-20261209`), so editing it from this lane
   would have swept another lane's in-flight work. This cell is
   self-contained and lands independently; if the two cells are
   ever consolidated, that is a supersession through the
   catalogue, not an edit in flight.

## Standing rule — additive by default, conversions are trialled

Extension adoption is ADDITIVE by default (Owner, 2026-12-09
21:07 PT): a tool that works as a plain tool call stays a plain
tool call unless a comparison justifies converting it. The
template ships the **comparison harness** for exactly that
judgement — a two-shape runner (`tests/comparison.rs` in the
payload) that executes the same workload through the plain
tool-call shape and through the App shape and records
correctness, latency/round-trips, payload bytes, client-visible
behaviour, and failure modes in a record table
(`docs/COMPARISON.md`). The harness exists to judge
conversions, not to presume them; a conversion proposal
carries a fresh comparison record or it is not a proposal.

## Decision tree — is an MCP Apps surface right here?

Work the branches in order; each condition is checkable.

1. **No tool's data benefits from a rendered view** — every
   result is short text a model consumes directly. Check: name
   the surface a human would look at; if there is none, an App
   is decoration. → **The sibling `mcp-server` cell** (plain
   rmcp, no Apps surface).
2. **The data must be usable by clients that cannot render
   Apps, as the only path.** Check: is the text result complete
   without the App? In this cell it always is (structural
   degradation) — if your design needs the App to carry data
   the text result lacks, the design violates SEP-1865's
   fallback rule. → **Redesign the tool so the text is complete;
   then this cell.**
3. **The dashboard needs external origins or host
   permissions** (remote fonts, APIs, frames). Check: list the
   origins; this cell's CSP allows none and that is the estate
   default. → **Stop and rule it deliberately** — a wider CSP is
   a security decision, not a template default.
4. **A read-only dashboard over live server data, with a
   complete text fallback.** Check: the data is servable as one
   document the server already produces as text. → **This cell.**

**Recommendation:** for an estate MCP server whose data a human
reviews (censuses, drift, queues, verdicts), this cell is the
Apps shape of record — the gunsmith pilot generalised. For a
plain tool server, use `mcp-server`.

## The pattern (what the payload carries)

- **(a) Advertisement:** capabilities carry
  `io.modelcontextprotocol/ui` with settings
  `mimeTypes: ["text/html;profile=mcp-app"]` (`src/app.rs`).
- **(b) Resources capability** enabled alongside tools.
- **(c) Era-guard handling:** `resources/list` forwarded (with
  params normalisation); `resources/read` shape-validated like
  `tools/call` — a missing/non-string `uri` refuses at the guard
  with `-32602` (`src/guard.rs`, the pilot's enabling fix;
  before it the guard answered both methods `-32601`).
- **(d) One example dashboard** at
  `ui://<project>/dashboard`, rendered at read time from the
  live data document (re-read per read; `--data` file or the
  embedded sample).
- **(e) SEP-1865 bridge as enhancement:** the page speaks
  `ui/initialize` → host `tools/call` refresh over postMessage;
  the embedded snapshot stands if no host answers.
- **(f) CSP:** resource `_meta.ui` allows **no** external
  origins (all four domain lists empty) and requests **no**
  host permissions (`permissions: {}`).
- **(g) Structural degradation:** `dashboard_data` never
  inspects the negotiated extensions; one code path, identical
  bytes for every client.
- **(h) The gate:** `tests/apps.rs`, the two-session protocol
  proof (below).
- **(i) Client wiring (§8):** the payload carries a root
  `.mcp.json` (spine-required) naming the rendered repo's own
  server in the shared `mcpServers` shape, its invocation
  identical to the agent card's — a fresh clone self-describes
  its server. Self-only by convention.

## Template flake

`flake.nix` at this cell root carries the canonical
wannier-cell metadata set (census of record:
`~/workspace/template-flakes-20261209/RECORD.md` section 2) —
11 fields, alphabetical, in a `metadata` + `packages` idiom:
copyrightHolder, description, format (`wannier-cell/1`),
framework, language, license, name, path, revision (this
cell's catalogue ref), source, useCase. Top-level
description/inputs/outputs are alphabetical; `inputs.nixpkgs`
is pinned to the estate rev
`7a0f122f5090cf4c2ade2a13a0e229d4e19ba71f`; `flake.lock` is
byte-identical to the wannier root lock;
`packages.x86_64-linux.default` is a stdenvNoCC derivation
copying `./template` to `$out`. Gates: `nix flake check`
(all checks passed) and `nix eval --json .#metadata` (the 11
keys, alphabetical). An earlier draft of this flake carried a
19-field `templateMetadata`/`templates` idiom; it was
reconciled to the census set before this cell's first commit,
so the family is uniform.

## Gates (evidence of record, 2026-12-09)

1. Renders via `wannier copy` with `--defaults` and with a named
   `--data` set; both renders build; `wannier verify` on a
   render exits 0 (this also runs the catalogue check).
2. In each render: `cargo build`, `cargo test` — lib unit tests
   (validation + adversarial), app unit tests, guard unit tests,
   and the `tests/apps.rs` two-session protocol proof (session A
   negotiates the extension: advertisement, resource list/read
   with live fixture data, tool `_meta.ui` link; session B
   withholds it: byte-identical text; adversarial: unknown-URI
   read → typed `-32602`, URI-less read refused at the guard,
   markup-carrying payload cannot break the embedded block) —
   plus `cargo clippy -- -D warnings` and `cargo fmt --check`,
   all green.
3. Snippet gate: every `docs/snippets/` file compiles against
   the pin (`=3.8.0`) as an example target in a scratch crate
   sharing the payload's dependency pins.
4. Rendered LICENSE passes the TEMPLATE-STANDARD checksum gate
   for the chosen `license_kind` (byte-identical to the
   canonical Apache-2.0 text — phlow's published LICENSE,
   sha256 `76f610361c92a105857f055f0e6d79fea5b532ac097b03b81e4694a3775feb4b`
   — modulo the appendix copyright line: `Copyright 2026
   Qompass AI`). The cell root carries the same LICENSE.
   The payload README carries the Variant B header kit.
5. Smoke mechanism, stated plainly: the protocol proof is a
   scripted stdio client driving the real binary. No rendering
   host was driven; host-side rendering is not claimed.

## Publish cues

Dry-run only (wannier never publishes): `cargo publish --dry-run`.

## Docs pack

- `docs/ARCHITECTURE.md` — project structure and data flow (Mermaid).
- `docs/SNIPPETS.md` + `docs/snippets/` — severity-tagged rule
  entries (TEMPLATE-STANDARD §6 format) with gated snippets.
- `docs/LINKS.md` — official links with dated currency evidence.
- `docs/EXTENSIONS.md` — the neighbour-extension map (Tasks,
  Server Cards, Skills, auth, tool-annotations, interceptors,
  variants, mcpb, reference servers, conformance): what this
  template names, takes, and deliberately does not build, with
  per-repo licences checked 2026-12-09.
- Framework entry: `cells/rust/template/frameworks/mcp-apps/README.md`.
