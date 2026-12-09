# Wannier catalogue law

Wannier's catalogue is the fold programme's cell registry, served two
ways over one core (`src/catalogue.rs`): the MCP tools of `wannier
serve` (the code surface) and the `wannier catalogue` CLI verbs (the
hand surface). Neither is a stub for the other; both execute the law
below. The pattern mirrors boudoir's registry on the SFW side —
mechanism parity by design, with no content crossing the Bloch line:
boudoir's catalogue content is NSFW-side and never enrols here.

## The manifest

`catalogue.yml` at the catalogue root is the manifest of record. Each
entry in `cells:` carries:

| field            | meaning                                                        |
|------------------|----------------------------------------------------------------|
| `path`           | the entry id: the cell's path (`cells/<name>`)                 |
| `ref`            | the wannier commit that introduced the cell (fold pin)         |
| `source`         | the cell's origin (repo@commit, or the authoring record)       |
| `family`         | one of the closed family set (below)                           |
| `freeze`         | the freeze pin (below); enrolled entries always carry one      |
| `status`         | `enrolled` (default) or `pending`                              |
| `pending_source` | for pending slots: the exact source that will fulfil the slot  |
| `provenance`     | for MCP-enrolled entries: `{source_workflow, record, date}`    |

## Families

The closed taxonomy, stated per entry in the manifest:

- `language` — bare language cells (`cells/rust`, `cells/python`, …).
- `template` — `*-template` cells and template packs
  (`cells/game_templates`, …).
- `harness` — Harness Programme template cells
  (`cells/witness-ledger`, `cells/sfw-media-presets`).
- `instrument` — cells whose payload is a tool to run, not a scaffold
  to render. No instrument is enrolled yet: `cells/vrm-census` is in
  the tree on the harness branch line and enrols through
  `template_enrol` when that line lands. `template_resolve` refuses
  the family by name (`WNR-RESOLVE-UNSUPPORTED`) — instruments
  resolve in their own tooling.

## The freeze

A cell's freeze is a SHA-256 over its canonical file manifest: every
file under the cell directory (`.git` excluded), sorted by relative
path bytes, one line per file as `path \0 sha256(content)`. Symlinks
pin the hash of `link:` + their target path string, so retargeting a
link changes the freeze. File modes are not pinned (the render law
owns modes at scaffold time). A document's freeze recomputes from its
own `files[]` manifest under the same definition, so a
`wannier-cell/1` document validates standalone and against the tree
with one hash law.

Reads are freeze-verified: `catalogue_get` recomputes the live freeze
and compares it to the manifest pin. A mismatch is a refusal
(`WNR-FREEZE`), never a warning.

## Documents

`wannier-cell/1` — the cell document `catalogue_get` returns and
`template_enrol` consumes. Field-strict (unknown fields refuse):
`{format, id, version, family, content_label, provenance, sha256,
wannier_yml, files[]}` where `files[]` entries are `{path, sha256,
size}`, sorted by path with no duplicates, and `wannier_yml` is the
cell's parsed `wannier.yml`, which must itself parse under the
scaffolder's config law.

`resolved-scaffold/1` — the output of `template_resolve`:
`{format, id, version, cell_sha256, freeze_sha256, files[]}` where
`files[]` entries are `{path, sha256, exec}` for the in-memory render
and `freeze_sha256` is `render::tree_hash` of the plan. Resolve is
pure: the same cell + answers resolve to the same freeze, byte for
byte.

## The five tools

| tool                | law                                                                 |
|---------------------|---------------------------------------------------------------------|
| `catalogue_list`    | summaries (id, family, format, freeze, provenance, label, status); optional `family` filter; pending slots list with their named source |
| `catalogue_get`     | one document, freeze-verified; pending → `WNR-PENDING`, tampered → `WNR-FREEZE` |
| `template_validate` | a document or an enrolled id under this law; reports the freeze hash |
| `template_resolve`  | bind a cell to `answers` (+ `assignment` overlay) → `resolved-scaffold/1`; unanswered-without-default → `WNR-ANSWERS`; instrument family → `WNR-RESOLVE-UNSUPPORTED` |
| `template_enrol`    | governed enrolment (below)                                          |

Malformed arguments are params failures (`-32602`); domain refusals
travel as `isError` content carrying their `WNR-*` code.

## Enrolment

`template_enrol(document, content_label, provenance)`:

1. The Bloch label must be `sfw` — the only label admissible on this
   side; anything else refuses `WNR-LABEL`.
2. Provenance must be manifest-grade: `source_workflow`, `record`,
   and `date`, all non-empty, or `WNR-PROVENANCE`.
3. The document must validate, and its freeze must equal the live
   freeze of a cell already present in the tree — enrolment pins the
   tree as it stands; it does not import content.
4. An enrolled id refuses `WNR-DUPLICATE`; a pending slot of the
   same id is fulfilled only by a document of its own family.
5. The manifest write commits only after a whole-catalogue census —
   every enrolled entry's live freeze against its pin — passes. On
   any failure the manifest is restored byte for byte (rollback) and
   the census refusal is the enrolment's answer.

The entry's `ref` is the catalogue root's git HEAD at enrolment time
(the commit the enrolment rides on), or `working-tree` outside a git
checkout.

## Refusal codes

`WNR-FIELD` (unknown/missing/ill-typed field) · `WNR-FORMAT` ·
`WNR-PROVENANCE` · `WNR-FREEZE` · `WNR-PENDING` · `WNR-NOTFOUND` ·
`WNR-MANIFEST` (the manifest itself is malformed) · `WNR-DUPLICATE` ·
`WNR-LABEL` · `WNR-INVALID` (the cell breaks its own law) ·
`WNR-ANSWERS` · `WNR-RESOLVE-UNSUPPORTED` · `WNR-IO` ·
`WNR-PARAMS` (malformed tool arguments; `-32602` on the wire).

## Era posture

Modern era only (2026-07-28), per the fleet standard (D-113): rmcp
`=3.8.0`, the handler's supported versions pinned to 2026-07-28, and
the stdio era guard answering any `initialize` with the designed
`-32022` refusal naming the supported version — sessions open with
`server/discover`.
