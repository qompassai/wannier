# Links — GPUI + ratatui, official sources

Checked 2026-12-15 against the primary sources (the cell's
landing record carries the census evidence).

## GPUI

- Documentation: https://www.gpui.rs/ — the introduction
  (standalone bootstrap via `gpui_platform::application()`),
  the test-support guide (headless `TestAppContext` /
  `VisualTestContext` route), and the context/entity guides
  the template's idioms follow.
- API reference: https://docs.rs/gpui/0.3.0/gpui/ and
  https://docs.rs/gpui_platform/0.3.0/gpui_platform/ —
  `App`, `Context`, `Entity`, `Render`, `WindowOptions`,
  `TestAppContext`, `application()`.
- Repository: https://github.com/zed-industries/gpui —
  split out of the Zed monorepo; tag `v0.3.0` =
  `531fd5df2f7fb9c6c8406f885c5254dfa5755ba9`.
- Releases / currency: crates.io `gpui` 0.3.0 and
  `gpui_platform` 0.3.0, both published 2026-12-09
  (crates.io API, checked 2026-12-15); licence Apache-2.0.
  The pre-split crates.io `gpui` 0.2.2 is the stale monolith
  and is not the pin.
- Examples in the crate source (`examples/hello_world.rs`):
  the bootstrap and `cx.new(...)` shape of record — note the
  `gpui::prelude::*` import (it brings `AppContext` into
  scope anonymously).

## ratatui

- Documentation: https://ratatui.rs/ — installation, the
  `TestBackend` integration-testing guide, widget docs.
- API reference: https://docs.rs/ratatui/0.30.2/ratatui/ —
  `ratatui::run`, `Terminal`, `TestBackend`, `List`,
  `Paragraph`.
- Repository: https://github.com/ratatui/ratatui
- Currency: CENSUS.md row 20
  (`~/workspace/rust-framework-templates-20261212/CENSUS.md`)
  — 0.30.2, MIT, stable release dated 2026-06-19.
