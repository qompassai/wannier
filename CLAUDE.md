# CLAUDE.md — wannier (wannier-flake-wt)

Read `AGENTS.md` first: it is the primary instruction file for this
repo. Do not assume another instruction file was auto-loaded. If
anything here conflicts with `AGENTS.md`, surface the conflict
instead of silently weakening the repo rules in `AGENTS.md`.

## Claude Code notes

- Skills discovery: `.claude/skills/` if present; the evidence pack
  lists no skills entries for this repo.
- Memory: repo memory, if present, lives under `.agents/memory/`.
- Preferred verification route: the gate suite in `tests/gates.rs`,
  and the tool's own `verify` / `check-update` operations with
  `--json` — that structured report is the contract agents consume.
- Determinism is a guarantee, not a hope: do not introduce clock,
  hostname, environment, randomness, or filesystem access into the
  render context, and never record a `secret: true` answer.
