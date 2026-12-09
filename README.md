# wannier

The estate's own scaffolder — clean-room, built to
`~/workspace/qompass-templates-20261129/SCAFFOLDER-SPEC.md` (the SPEC
is the design record; this repo is its implementation).

A template is a **cell**: a directory in a git repo carrying a
`wannier.yml` (questions + settings) and template files (`.jinja`
files render; everything else copies verbatim). Generated projects
record a `.wannier-answers.yml` — the sole input update and verify
need beyond the project tree.

## Operations

```sh
wannier copy <src>[//<subdir>] <dst> [--ref <tag|sha>] [--data k=v]... [--answers f] [--defaults] [--json]
wannier update [<dst>] [--ref <ref>] [--data k=v]...   # 3-way merge; conflicts land as <path>.rej, exit 3
wannier recopy [<dst>]                                  # re-render over, discarding edits on templated paths
wannier check-update [<dst>] [--quiet] [--json]         # exit 0 current, 2 update available
wannier verify [<dst>] [--json]                         # exit 0 clean, 2 evolved, 1 broken
wannier scaffold <lang>[/<framework>/<use-case>] <dst> [--repo-root <dir>]
```

Exit codes (SPEC E-6.3): 0 success · 1 broken (verify) · 2 drift /
update available · 3 conflicts · 4 missing answers · 5 template or
config invalid · 6 other failure. `--json` emits one structured
report per operation; that report is the contract agents consume.

## Guarantees

- **Determinism (E-1):** same template commit + same answers + same
  tool version ⇒ byte-identical output tree. The render context is
  closed — answers and reserved values only; no clock, hostname,
  environment, randomness, or filesystem access from templates.
- **Secrets are never recorded:** `secret: true` answers are used at
  render time and never written to the answers file.
- **Cueing only (E-3.3):** publish cues from a cell's `_publish`
  block are surfaced in the report. wannier never publishes, pushes,
  tags, or uploads anything.
- **GAP-DOCUMENTED cells (E-5)** render exactly one `GAP.md` stub —
  a documented gap, never a fake skeleton.

## Layout of this repo (v1)

- `src/` — the tool (single Rust binary; git interaction shells out
  to the system `git`).
- `tests/gates.rs` — the gate suite: five operations on a fixture
  language-repo, byte-determinism, the verify positive control, the
  update-conflict control; half validation / half adversarial.
- `tests/fixture-lang/` — the fixture language-repo the gates build
  (a base cell, a GAP-DOCUMENTED cell, a `catalogue.yml`).

Deferred by name (SPEC §5.2): migrations, validator expressions, the
inline conflict mode, catalogue browsing. The bundled language-repo
meta-template cell and the production `catalogue.yml` land with the
templates migration programme, not with the tool build.

## License

This repository is licensed under the Apache License, Version 2.0. See [LICENSE](LICENSE) for the full text. Vendored third-party components in this repository remain under their own licences, as noted in their respective directories.

## The MCP face (0.2.0)

`wannier serve` exposes the fold catalogue as an rmcp MCP server
(modern era only, 2026-07-28; sessions open with `server/discover`,
legacy `initialize` gets the designed `-32022` refusal). Five tools
mirror boudoir's registry pattern on the SFW side:

| tool                | what it does                                                        |
|---------------------|---------------------------------------------------------------------|
| `catalogue_list`    | list catalogue entries (freeze pins, families, pending slots)       |
| `catalogue_get`     | one cell as a freeze-verified `wannier-cell/1` document             |
| `template_validate` | validate a document, or an enrolled id, under the catalogue law    |
| `template_resolve`  | render a cell against answers → `resolved-scaffold/1` plan          |
| `template_enrol`    | provenance-gated, census-checked enrolment of a tree-standing cell  |

The same catalogue core serves the hand surface:
`wannier catalogue list|get|validate|resolve|enrol`. The full law —
freeze definition, families, enrolment, refusal codes — is
[docs/CATALOGUE.md](docs/CATALOGUE.md). The catalogue root is the
directory holding `catalogue.yml` + `cells/`: `--root <dir>`,
`$WANNIER_ROOT`, or the nearest ancestor that carries one.
