# AGENTS.md — wannier (wannier-flake-wt)

## What this repo is

wannier is the estate's own scaffolder — clean-room, built to
`~/workspace/qompass-templates-20261129/SCAFFOLDER-SPEC.md` (the SPEC
is the design record; this repo is its implementation).

A template is a **cell**: a directory in a git repo carrying a
`wannier.yml` (questions + settings) and template files (`.jinja`
files render; everything else copies verbatim). Generated projects
record a `.wannier-answers.yml` — the sole input update and verify
need beyond the project tree.

Single Rust binary (root `Cargo.toml`: name `wannier`, version
0.1.0, edition 2021); git interaction shells out to the system
`git`. Licence: Apache-2.0.

## Operations (evidence: README)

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

## Layout

- `src/` — the tool.
- `tests/gates.rs` — the gate suite: five operations on a fixture
  language-repo, byte-determinism, the verify positive control, the
  update-conflict control; half validation / half adversarial.
- `tests/fixture-lang/` — the fixture language-repo the gates build.
- `cells/`, `templates/`, `lib/`, `catalogue.yml`, `docs/`
  (`FOLD-RECORD.md` in the evidence pack).

## Build notes (evidence: flake.nix)

`nix build`, `nix flake check`, and `nix develop` are the flake
routes described in `flake.nix`. Standing crane blocker (from the
2026-12-03 rollout note recorded there): a crane package build
remains blocked because cells ship Jinja template manifests that
are invalid TOML at scan time by design; the package therefore uses
`rustPlatform.buildRustPackage` over a source that excludes
`cells/` entirely. Cargo remains the fast dev loop on the host.

## Agent memory and skills

- Repo memory, if present, lives under `.agents/memory/`; check it
  before starting.
- Skills slots, if present, are `.claude/skills/` for Claude Code;
  the evidence pack lists no skills entries for this repo.
