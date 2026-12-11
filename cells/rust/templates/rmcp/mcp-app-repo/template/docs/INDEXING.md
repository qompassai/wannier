# Indexing — bloch + SCIP wiring

This repo is born bloch-registered and scip-indexed. What that
means, concretely:

## bloch

- **Memory lives in `.ai/`.** `.ai/memory/` is the repo's agent
  memory (index at `.ai/memory/INDEX.md`); `.ai/roadmap.md` is
  the bloch roadmap (`bloch task start/done/fail` work it;
  `verify:` lines are the only path to green).
- **Lane label:** `.ai/lane` carries this repo's content lane
  (`general` at birth). Lane assignment is enforced from the
  operator's bloch policy configuration; the repo-side duty is
  that the label is TRUE. Labels never change at transfer time,
  and defaults fail closed — if this repo's content is not
  general-lane, relabel at birth, before any content lands.
- **Generated files are not committed:** `bloch-last.json` and
  `bloch-summary.md` (the memory index bloch writes) are
  gitignored; regenerate with `bloch . --update-memory`.
- **Attempts are evidence:** `.ai/memory/attempts.jsonl` is
  append-only. Failures auto-file inbox entries; lessons promote
  from the inbox into `.ai/memory/lessons.md`.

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
