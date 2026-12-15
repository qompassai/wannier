# GPUI

Research entry for the [GPUI](https://www.gpui.rs/) UI
framework (Zed Industries), following the frameworks-research
doc template. Evidence refreshed to the cell's landing date,
2026-12-15.

## Verdict

**Adopted as an estate framework template** — the dual-surface
cell `cells/rust/templates/gpui/dual-app` (GPUI desktop surface
+ ratatui TUI surface over one framework-free core). GPUI is
the estate's retained-mode, GPU-accelerated desktop UI route
for tool-class apps; the cell's parity gate is the price and
the guarantee of the second surface.

## What it is

GPUI is the Rust UI framework the Zed editor is built on:
state held in entities, views as entities implementing
`Render`, re-render on `notify`, a `div` element builder with
web-like flex styling, and a platform layer
(`gpui_platform::application()`) owning windows, input, and
the event loop. Rendering is GPU-accelerated (Vulkan/wgpu on
Linux; Wayland and X11 backends). On 2026-12-09 the framework
split out of the Zed monorepo into `zed-industries/gpui` and
published to crates.io as 0.3.0 (`gpui` + `gpui_platform`,
Apache-2.0) — the estate consumes those exact crates.io pins.

## Use-case fit

- **Fits:** Linux-desktop tools with long-lived document state
  (editors, browsers, consoles), where a retained widget model
  and editor-grade text/input behaviour matter, and where the
  estate's dual-surface ruling also owes a terminal face over
  the same domain.
- **Does not fit:** game shells (Slint/Bevy cells), immediate-
  mode debug tools (egui cell), Elm-architecture mandates
  (Iced cell), native-widget requirements (relm4 cell),
  mobile (no upstream target; the third-party gpui-mobile
  experiment is not an estate pin), video surfaces (no video
  element upstream; decode-to-texture is a per-project design,
  not a template feature).

## Wannier cell

`cells/rust/templates/gpui/dual-app` — renders the ardor
scaffold `ardor/scaffolds/gpui-dual-app/`: framework-free core
crate (`gpui-dual-app-core`), GPUI surface crate (the only
`gpui`/`gpui_platform` dependent, `=0.3.0`), ratatui surface
crate (the only `ratatui` dependent, `=0.30.2`), parity
batteries + `scripts/check-parity.sh` + `scripts/check-gpui-pin.sh`.
Skill of record: `local-gpui`. Boudoir link-record: `fw-gpui`.

## Maintenance evidence

- crates.io API, checked 2026-12-15: `gpui` max stable 0.3.0,
  created 2026-12-09T17:39:16Z, licence Apache-2.0;
  `gpui_platform` 0.3.0 likewise. Git tag `v0.3.0` =
  `531fd5df2f7fb9c6c8406f885c5254dfa5755ba9` in
  `zed-industries/gpui`.
- Pin evidence: a git-rev pin against that tag's commit is
  refused by GitHub upload-pack ("not our ref" — the release
  commit is not reachable from an advertised ref; reproduced
  2026-12-15), so the estate's exact crates.io pin form is the
  consumption route, with the committed `Cargo.lock` carrying
  the resolved tree.
- Upstream cadence: the framework is Zed's production UI
  layer, under active development; the 0.3.0 split changed the
  bootstrap and crate layout, so version moves are deliberate
  pin-change events with the full battery re-run.

## Links

- Documentation: https://www.gpui.rs/
- API: https://docs.rs/gpui/0.3.0/gpui/ ·
  https://docs.rs/gpui_platform/0.3.0/gpui_platform/
- Repository: https://github.com/zed-industries/gpui
- Cell docs pack: `cells/rust/templates/gpui/dual-app/docs/`
  (decision tree in the cell README; `LINKS.md` carries the
  dated link set).
