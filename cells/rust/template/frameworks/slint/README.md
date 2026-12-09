# Slint — Rust

- **Verdict:** CURRENT (2026-12-09) — refreshes the 2026-11-29
  UNVERIFIED verdict in the frameworks-research set; all four
  maintenance checks now evidenced from primary sources.
- **What it is:** Declarative GUI toolkit used from Rust (`.slint`
  markup compiled by `slint-build`, Rust core owns logic and state)
  — the estate's one game face, pinned at Slint 1.19.1. Also usable
  from C++, JavaScript/TypeScript, and Python.
- **Use-case fit:** Right tool for estate desktop GUI, game
  runtime faces, and Android/mobile-companion surfaces: designed
  surfaces with a Rust core, no webview runtime, one markup across
  desktop + mobile + embedded. Not the tool for in-web-page UI
  (Tauri/web), throwaway internal tools (egui), or apps that must
  present OS-native widgets (native toolkits) — see the cells'
  decision trees.
- **Wannier cell:**
  `cells/rust/templates/slint/desktop-app/` (taxonomy: `gui`) and
  `cells/rust/templates/slint/android-app/` (taxonomy:
  `mobile-companion`) in qompassai/wannier — render with
  `wannier copy <repo>//cells/rust/templates/slint/<use-case> <dst>`.

## Maintenance evidence (checked 2026-12-09)

- Latest release: **v1.19.1 — 2026-11-24** (patch release; v1.19.0
  on 2026-11-16) — project CHANGELOG,
  https://github.com/slint-ui/slint/blob/master/CHANGELOG.md ;
  releases at https://github.com/slint-ui/slint/releases
- Default-branch activity: active — the project's master CHANGELOG
  carries the 2026-11-24 release and the repository shows updates
  through 2026-12-09 — https://github.com/slint-ui/slint
- Death flags: none found — repository not archived, no
  deprecated / EOL / unmaintained notice in repo or docs.
- Governance: Slint Software (SixtyFPS GmbH), `slint-ui` GitHub
  organisation — https://github.com/slint-ui/slint

## Links

- Official documentation: https://docs.slint.dev/latest/docs/slint/
- Reference / API: https://docs.rs/slint/1.19.1/slint/
- Repository: https://github.com/slint-ui/slint
- Changelog / releases: https://github.com/slint-ui/slint/releases
- Community / support: https://github.com/slint-ui/slint/discussions
