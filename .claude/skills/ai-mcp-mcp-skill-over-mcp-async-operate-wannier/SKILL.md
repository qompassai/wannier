---
name: ai-mcp-mcp-skill-over-mcp-async-operate-wannier
description: >-
  Work with wannier, the Qompass sibling of boudoir: a
  deterministic CLI scaffolder over the Qompass template catalogue
  AND an rmcp MCP server (the boudoir-pattern five tools over
  wannier's own catalogue; the CLI stays whole as the hand
  surface). Installed at /opt/wannier (0.4.0, verified
  2026-12-19). Use when scaffolding from the Qompass catalogue,
  checking wannier's surface state, or citing the Bloch split
  (Qompass scaffolds and catalogue here; the other lane's
  templates live in boudoir). Trigger keywords: wannier, Qompass scaffolder,
  catalogue, template, boudoir sibling, flake.
compatibility: Requires wannier 0.4.0 installed at /opt/wannier on primo with its Qompass template catalogue resolvable.
metadata:
  origin_lane: qompassai
  content_label: sfw
---

# Wannier — Qompass scaffolder + MCP (installed, verified 2026-12-19)

## Install status (/opt) — INSTALLED, verified 2026-12-19

~~Superseded state struck 2026-12-19 by the GQ-05 refresh:
"0.2.0, verified 2026-12-08", branch
`pax/wannier-mcp-20261208` @ `3432001`, catalogue "83
entries, 3,191 files" at `/opt/wannier/specs/catalogue`.
None of that is current.~~ The live state, read firsthand
from primo in the refresh act (see
references/live-census-20261219.md):

- Binary: `/opt/wannier/bin/wannier`, `--version` =
  `wannier 0.4.0`, sha256
  `675b78c01d4e54fae2571a5c2459bfbcfed5da72b34ace676177e7a68cedc056`.
  0.4.0 is the development register (server.json: "two-register
  versioning: no 1.0 claim"); it adds the MCP Apps catalogue
  browser (see Surface).
- Specs pair: `/opt/wannier/specs/agent-card.json` and
  `/opt/wannier/specs/server.json`, both generated
  2026-12-15 by gunsmith 0.7.0 from sourceCommit `619c7be`,
  registry name `io.github.qompassai/wannier`, version 0.4.0.
  The card's sourceCommit matches the primo mirror HEAD
  `619c7be36e20507174981718ecb995e8ab8bde90` (see Repo state).
- Catalogue: **127 entries**, live count from
  `wannier catalogue list`. The catalogue of record NO
  LONGER lives under /opt: it moved 2026-12-16 (XDG tranche
  T2) to primo `~/.local/share/wannier/catalogue`
  (`catalogue.yml` + `cells/`, 4,705 files). The old path
  `/opt/wannier/specs/catalogue` is now a tombstone FILE —
  a stale `--root` / `$WANNIER_ROOT` pointing there fails
  loudly on purpose; do not cite it as the catalogue home.
- Resolution: `wannier serve` and the `wannier catalogue`
  hand surface read the server config at
  primo `~/.config/wannier/wannier.toml`, which pins
  `catalogue_root` to the XDG data home above; `--root` /
  `$WANNIER_ROOT` override it. Without a config pin,
  resolution falls through to the nearest ancestor of the
  working directory carrying `catalogue.yml`.
- History that explains the jump: the 2026-12-15 refresh
  (hatch `~/workspace/wannier-refresh-20261215/RECORD.md`)
  took the installed catalogue 90 → 116 entries at 0.4.0
  and freeze-verified the `gpui/dual-app` cell; the
  2026-12-16 XDG move and later enrolments took it to the
  live 127.

## Surface of record today

MCP face = `wannier serve` (stdio, rmcp, protocol era
2026-07-28), five tools at boudoir parity over wannier's
own catalogue — the card's tool list, in card order:
catalogue_get, catalogue_list, template_enrol,
template_resolve, template_validate.

- catalogue_list: list catalogue entries (index view;
  full summaries carry id, family, format, Bloch label,
  status).
- catalogue_get: fetch one enrolled cell document,
  freeze-verified against the manifest pin.
- template_validate: validate a wannier-cell/1 document
  (or an enrolled id, freeze-verified first) under the
  catalogue law.
- template_resolve: bind an enrolled cell to an answers
  document and render it in memory → resolved-scaffold/1
  plan (per-file hashes + plan freeze). Pure; generates
  nothing.
- template_enrol: governed enrolment — manifest-grade
  provenance required, the document must match a cell
  already in the tree byte for byte, the Bloch label must
  be `sfw`, and the whole-catalogue census re-runs with
  rollback on failure. Enrolment pins a cell already
  present; it does not import content into the tree.

MCP Apps surface (0.4.0, per server.json): the server
advertises `io.modelcontextprotocol/ui` and serves one
`ui://` surface — `ui://wannier/catalogue-browser`,
rendered at read time from catalogue_list full summaries
and linked from catalogue_list's `_meta.ui.resourceUri`.
Tool text results are byte-identical with and without
Apps negotiation.

CLI face — the deterministic scaffolder, the system's
original purpose; the CLI stays whole as the hand surface.
Top-level verbs (live `--help`, 2026-12-19):

| Verb | What it does |
|---|---|
| `copy` | Copy a template into a new project |
| `update` | Smart-update a generated project (3-way merge, .rej conflicts) |
| `recopy` | Re-render over a project, discarding local edits on templated paths |
| `check-update` | Report whether a newer template version exists |
| `verify` | Drift gate: re-render the recorded template and tree-diff |
| `scaffold` | Scaffold an estate cell by address: `<lang>` or `<lang>/<framework>/<use-case>` |
| `serve` | Serve the cell catalogue as an MCP server (stdio, era 2026-07-28) |
| `catalogue` | Catalogue operations — the hand surface over the same store the MCP tools serve |

The `catalogue` subcommands mirror the MCP tools:
list, get, validate, resolve, enrol (each takes
`--root <ROOT>` at the `catalogue` level).

## Repo state (primo mirror, read 2026-12-19)

Mirror primo `~/.GH/Qompass/wannier` (github.com/qompassai/wannier):
HEAD `619c7be36e20507174981718ecb995e8ab8bde90` on branch
`pax/agents-cutover-phase2-20261211`, with a DIRTY worktree
(modified flake.nix and src/*.rs files; untracked
`.well-known/`, `cells/rust/templates/`, `server.json`) —
report that state as-is; do not treat the mirror tree as
clean or its untracked server.json as the /opt record
(the /opt specs pair is the record). The mirror's
Cargo.toml carries `version = "0.1.0"`; the shipped
register is the binary/card/server.json 0.4.0 — cite
0.4.0 for the installed surface and name the Cargo.toml
figure only as this residual. No push of any wannier
branch happens without a fresh Owner ruling naming it.

## Bloch split

Absolute: wannier carries Qompass catalogue and scaffolds
only; the other lane's templates are boudoir's catalogue of record
(see ai-mcp-mcp-skill-over-mcp-async-enrol-boudoir-templates), and executable build
scaffolds for NSFW work live in ardor. Enrolment enforces
it: template_enrol refuses any document whose Bloch label
is not `sfw`.

## Posture

Estate servers are idle-off: do not start `wannier serve`
to check state — the specs pair, `--version`, `--help`,
and the read-only `catalogue list` probe establish the
surface. A short-lived stdio probe (initialize +
tools/list, then exit) is acceptable only when the card
is insufficient.

## Guardrails

- Preconditions: the template in hand is a Qompass catalogue entry the task names — the Bloch split governs: Qompass scaffolds and catalogue live here, the other lane's templates live in boudoir, and the two are never crossed.
- Forbidden: scaffolding from a boudoir template through wannier, or the reverse; hand-editing generated scaffold output and presenting it as the template's own output; inventing a catalogue entry — entries come from the live catalogue read.
- Stop conditions: the catalogue does not resolve, or the named template is not in it — stop and name it rather than substituting a near-match silently.
- Owner-escalation acts: admitting new templates to the catalogue is an Owner act; this skill scaffolds from the catalogue as it stands.

## Outputs

- Artefacts: the wannier acts of record — catalogue readings and the scaffolded project trees the CLI or MCP face produces from the named template, with the template's identity carried in the result.
- Homes: the destination directory the scaffold call names; catalogue readings land in the calling lane's record home.
- Formats: wannier's own result shapes across its CLI and MCP faces, quoted exactly as returned.
- Verification: a scaffold reconciles file by file against the template it was generated from; the catalogue state a claim rests on is read live in the same session.
- Failure output: the refusal verbatim, naming the template or catalogue state it failed on.
