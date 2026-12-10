# Links — ratatui

Official sources first. Currency evidence checked against primary
sources on **2026-12-10** — the follow-on census (row 2) marked
ratatui CURRENT on the strength of two shipping estate TUIs
(phlow, bosun); the release and activity checks were re-run
firsthand before pinning, per the tranche discipline.

## Official

- Documentation: https://docs.rs/ratatui
- Book / guides: https://ratatui.rs
- Repository: https://github.com/ratatui/ratatui
- Changelog / releases: https://github.com/ratatui/ratatui/releases
- crates.io: https://crates.io/crates/ratatui
- crossterm (backend + events): https://docs.rs/crossterm
- crossterm repository: https://github.com/crossterm-rs/crossterm
- Community / support: https://github.com/ratatui/ratatui/discussions
  and the project's Discord (linked from ratatui.rs)

## Currency evidence (re-check, 2026-12-10)

- Latest release: **ratatui 0.30.2** — crates.io reports
  `max_stable_version` 0.30.2 (crate record updated
  2026-06-19T08:56:46Z; 0.30.2 is the newest of 87 versions).
  Passes the 12-month release-recency check. **This cell pins
  `=0.30.2`.** Note the 0.30 restructure: the framework now ships
  as `ratatui` over `ratatui-core` / `ratatui-widgets` /
  `ratatui-crossterm`; the default feature set (crossterm backend,
  all widgets, layout cache) is what this cell renders against.
- Backend pairing: ratatui 0.30's crossterm line is **0.29**
  (ratatui-crossterm's `crossterm_0_29` alignment; ratatui's own
  dev-dependencies require `crossterm ^0.29`), and crates.io
  reports crossterm `max_stable_version` **0.29.0**
  (2025-04-05). **This cell pins `crossterm = "=0.29.0"`** for the
  event loop, so the app and the backend share one event stack.
- Default-branch activity: repository `pushed_at`
  2026-12-10T04:00:33Z — GitHub API, queried 2026-12-10. Passes
  the 6-month activity check by a wide margin.
- Death flags: none — repository is not archived, no deprecation
  or EOL notice in the repo or docs (checked 2026-12-10).
- Governance: the ratatui organisation (community project,
  originated as a maintained fork of tui-rs), MIT-licensed;
  23,556 stars and 846 forks at the check date.
- Verdict after re-check: **CURRENT** (confirms the census
  verdict for pinning purposes).

## Estate exemplars (codification sources)

- phlow — the estate agent runtime's TUI face: a shipping
  ratatui application whose event-loop and state discipline this
  cell codifies (PLAN §2; FOLLOW-ON-CENSUS row 2).
- bosun — the estate's second shipping ratatui TUI (census
  row 2). Two independent consumers are why the cell exists:
  the shape is proven, not speculative.
- The estate UI-motion review discipline (local-improve-ui-motion)
  is written around ratatui surfaces; the cell's
  render-as-function-of-state shape is what that discipline
  assumes.
