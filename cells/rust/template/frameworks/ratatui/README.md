# ratatui — Rust

- **Verdict:** CURRENT (2026-12-10, after re-check — see below)
- **What it is:** A Rust library for terminal user interfaces:
  immediate-mode rendering of widgets (lists, tables, gauges,
  charts, paragraphs) into a cell buffer, with layout constraints,
  styling, and pluggable terminal backends (crossterm, termion,
  termwiz). It is a rendering library, not an application
  framework: the event loop, state, and update logic are the
  project's own.
- **Use-case fit:** The right tool for full-screen, keyboard-driven
  terminal interfaces in Rust — operator dashboards, agent TUIs,
  queue/board tools — that must run over SSH, in tmux, and on a
  plain console. It is the estate's TUI standard (two shipping
  consumers: phlow, bosun). Not the right tool for a one-line
  prompt (a line-editor pays less), a pointer-first GUI (use the
  Slint cells), or a Python codebase (Textual, build-on-need).
- **Wannier cell:** `cells/rust/templates/ratatui/tui` in
  qompassai/wannier — crossterm backend, exact pins, committed
  lockfile, a status-board hello surface whose state machine and
  rendering live in the library, gated headlessly against
  `TestBackend`.
- **STACK-FIT:** Tier A, workflow W8 (PLAN §2; FOLLOW-ON-CENSUS
  row 2 — phlow TUI and bosun TUI are the consumers).

## Maintenance evidence (re-checked 2026-12-10)

The follow-on census marked ratatui CURRENT; the checks were
re-run firsthand on 2026-12-10 before this cell pinned:

- Latest release: ratatui **0.30.2** — crates.io
  `max_stable_version` 0.30.2 (crate record updated
  2026-06-19T08:56:46Z). Passes the 12-month release-recency
  check.
- Default-branch activity: repository `pushed_at`
  2026-12-10T04:00:33Z (GitHub API, queried 2026-12-10) — passes
  the 6-month activity check.
- Death flags: none found — repository not archived, no
  deprecated / EOL / unmaintained notice (2026-12-10).
- Governance: the ratatui organisation (community project,
  originated as a maintained fork of tui-rs), MIT-licensed —
  https://github.com/ratatui/ratatui/graphs/contributors

## Links

- Official documentation: https://docs.rs/ratatui
- Book / guides: https://ratatui.rs
- Repository: https://github.com/ratatui/ratatui
- Changelog / releases: https://github.com/ratatui/ratatui/releases
- crates.io: https://crates.io/crates/ratatui
