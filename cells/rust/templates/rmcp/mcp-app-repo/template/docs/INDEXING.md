# Indexing — bloch + SCIP wiring

This repo is born bloch-registered and scip-indexed. What that
means, concretely:

## bloch

- **Memory lives in `.agents/`.** `.agents/memory/` is the repo's agent
  memory (index at `.agents/memory/INDEX.md`); `.agents/roadmap.md` is
  the bloch roadmap (`bloch task start/done/fail` work it;
  `verify:` lines are the only path to green).
- **Lane label:** `.agents/lane` carries this repo's content lane
  (`general` at birth). Lane assignment is enforced from the
  operator's bloch policy configuration; the repo-side duty is
  that the label is TRUE. Labels never change at transfer time,
  and defaults fail closed — if this repo's content is not
  general-lane, relabel at birth, before any content lands.
- **Generated files are not committed:** `bloch-last.json` and
  `bloch-summary.md` (the memory index bloch writes) are
  gitignored; regenerate with `bloch . --update-memory`.
- **Attempts are evidence:** `.agents/memory/attempts.jsonl` is
  append-only. Failures auto-file inbox entries; lessons promote
  from the inbox into `.agents/memory/lessons.md`.
- **Skills:** `.agents/skills/` is the cross-tool Agent Skills
  discovery path. Repo-scoped skills live there, one directory
  per skill (`<skill-name>/SKILL.md`); estate-wide skills stay
  central, in the estate custom-skills tree, censused by
  gunsmith (qompassai) / bespoke (NTRanch) - they do not move
  into repos. The slot ships empty by design (see
  `.agents/skills/README.md`).

## SCIP

- **bloch reads a SCIP index** for symbol-accurate maps:
  `.scip/index.scip` first, then `./index.scip`. This template
  generates the former.
- **Generate:** `./scripts/scip-index.sh`, or `nix run .#scip`.
  Both run `rust-analyzer scip . --output .scip/index.scip` with
  the toolchain of record (`rust-toolchain.toml` carries the
  rust-analyzer + rust-src components for exactly this).
- **The index is generated, never committed** (`.scip/` is
  gitignored). Regenerate after structural changes; CI generates
  it on every push so a tree that cannot index fails loudly.
- **Consume:** `bloch . --scip` (or `bloch serve` with this repo
  as a root) builds its map from the index where present.
