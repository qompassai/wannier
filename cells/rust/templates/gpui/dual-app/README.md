# gpui/dual-app — Rust × GPUI dual-surface app template

A wannier cell that renders the estate's GPUI dual-surface app: a
Cargo workspace in the core + N-surfaces shape —
`gpui-dual-app-core`, a framework-free validated, bounded
in-memory item store, and TWO surface crates over it:
`gpui-dual-app-surface-gpui` (the only crate that depends on GPUI:
`gpui` / `gpui_platform` `=0.3.0`, exact crates.io pins) and
`gpui-dual-app-surface-tui` (the only crate that depends on
ratatui: `ratatui = "=0.30.2"`, default features). Both surfaces
expose the same factored operations over the same core — the
template's parity gate fails by name when one surface is missing
an operation the other has.

- **Use-case:** `dual-app` — a desktop window (GPUI root view:
  item list, draft line, add/remove click targets, status line)
  and a terminal app (ratatui widget tree: item list + status
  bar, draft editing keys) presenting one shared domain, each
  exercised headlessly through its framework's documented test
  route (GPUI `TestAppContext` + window/`VisualTestContext`;
  ratatui `TestBackend` buffer assertions).
- **Questions:** `project_name`, `project_description`, `account`
  (qompassai | ntranch).
- **Gates:** the rendered workspace builds and tests headlessly
  (`cargo build --locked` + `cargo test --locked`, 17 tests at
  the cell's landing); clippy `--all-targets -- -D warnings` and
  `cargo fmt --check` clean; `scripts/check-parity.sh` PASS
  (planted-deletion control trips `PARITY-MISSING` by name);
  `scripts/check-gpui-pin.sh` PASS (planted floating-pin control
  trips `PIN-UNPINNED` by name); `wannier verify` exit 0. The
  payload is the ardor scaffold `ardor/scaffolds/gpui-dual-app/`
  rendered as a template — the scaffold is the proven tree, this
  cell is its renderable form.
- **Licence:** payload code Apache-2.0; GPUI is Apache-2.0,
  ratatui is MIT (census of record: this cell's landing record,
  GPUI 0.3.0 published 2026-12-09; CENSUS.md row 20 for ratatui)
  — see `docs/FRAMEWORK-CHOICE.md`.
- **Taxonomy:** PLAN §2 vocabulary — `gui` (desktop surface) +
  terminal companion; the path keeps the descriptive use-case
  name `dual-app` per CELL-SHAPE §1.

## Decision tree — is this cell the right starting point?

Work the branches in order; each condition is checkable before
you render.

1. **Must the app run where no desktop session exists — SSH
   sessions, servers, containers, recovery shells?**
   Check: name the deployment targets; if any has no
   Wayland/X11 session, the GPUI surface cannot open there.
   → Render this cell and ship the **TUI surface** as the
   primary (branch 6 prices the parity discipline); or, if no
   desktop surface will ever be wanted, the ratatui `tui-app`
   cell is the smaller start.
2. **Is the UI a document/text surface the user reads and edits
   for long stretches, with native-feeling windowing on Linux
   desktops?**
   Check: the app is a tool (editor, browser, console), not a
   game shell or a form.
   → **This cell (GPUI surface primary).** GPUI is the retained,
   GPU-accelerated UI framework the Zed editor is built on;
   state lives in entities, views re-render on notify.
3. **Is the app a game shell or a media-first surface with its
   own render loop?**
   Check: a frame loop and custom drawing dominate; widgets
   are secondary.
   → The **Slint cell** (game-shell) or a Bevy cell — GPUI is a
   UI framework, not a game engine.
4. **Is immediate-mode simplicity worth more than retained
   widget richness — small tools, debug consoles, overlays?**
   Check: the whole UI is a handful of panels redrawn each
   frame; no complex focus/text-editing story.
   → The **egui cell**. If the tool later grows long-lived
   document state, re-render from this cell and port the core
   (the core crate moves unchanged — that is what the split is
   for).
5. **Is an Elm-style unidirectional architecture a hard
   requirement (message-driven update, testable view logic)?**
   Check: the team wants `update`/`view` purity over entity
   ergonomics.
   → The **Iced cell**. GPUI's entity/context model is the
   retained-mode alternative, not an Elm clone.
6. **Do you need BOTH a desktop window and a terminal surface
   over one domain (the dual-surface case)?**
   Check: both audiences are named users of the same data, not
   a someday-maybe.
   → **This cell.** The cost, stated plainly: every operation
   is implemented twice (once per surface's idiom) and the
   parity battery + `check-parity.sh` are standing maintenance;
   the core and its tests are written once. If the second
   surface is speculative, start single-surface (branches 1–2)
   and add the second surface when it is real — the factored
   operations are the seam.
7. **Native toolkits (GTK/Qt via relm4 etc.)?**
   Check: a hard requirement for platform-native widgets or
   accessibility trees GPUI does not yet provide.
   → The **relm4 cell** (GTK4). GPUI draws its own widgets;
   that is the trade for its rendering model.
8. **Mobile (Android/iOS)?** **Not covered by this cell.**
   GPUI upstream targets desktop (Linux/macOS/Windows); the
   third-party `gpui-mobile` experiment is not an estate pin
   and not production-shaped. The estate's Android route is
   its own programme, not this template.
9. **Video or media elements?** **Not covered.** GPUI 0.3.0
   ships no video element; the known route is decode-to-texture
   (decode with mpv/ffmpeg outside GPUI, present frames as
   images/textures) — a named gap, designed per project, not a
   template feature.

**Recommendation:** for a Linux-desktop tool that also owes a
terminal face — the estate's recurring shape — render this
cell. For a desktop-only tool, render it and delete the TUI
surface crate (the core and GPUI surface stand alone); for a
terminal-only tool, take the ratatui cell instead.

Framework-choice note: `docs/FRAMEWORK-CHOICE.md`. Architecture:
`docs/ARCHITECTURE.md`. Snippets: `docs/SNIPPETS.md`. Links:
`docs/LINKS.md`.
