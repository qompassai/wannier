# Framework choice — Relm4 for the desktop app

Why this cell is Relm4, and when to pick it.

- **Native GTK4, Elm-shaped.** Relm4 0.11.0 (programme census:
  `~/workspace/rust-framework-templates-20261212/CENSUS.md` row 17
  — crates.io `"max_stable_version": "0.11.0"`, stable release
  dated 2026-04-08) is an idiomatic GUI library inspired by Elm
  and based on gtk4-rs: model / message / update / update_view,
  with data and UI separated (the UI reads the model, never the
  message).
- **Headless boundary, stated honestly.** Relm4 documents no
  in-process test route (its examples run against a display), so
  the template gates the component's message logic directly —
  `update` delegates to a plain `apply` method the tests drive —
  and compile-gates widget construction. A framework with a
  documented headless render route (the Slint or Sycamore cells)
  gates further; this cell names its boundary instead of faking
  one.
- **Licence.** Apache-2.0 OR MIT (census row 17) — the estate
  relies on Apache-2.0; estate payload code is Apache-2.0.
- **Feature discipline.** Default features only (`macros` +
  `gnome_42`); the manual component shape needs no optional
  feature, and `libadwaita` stays off until a surface adopts
  Adwaita widgets.
- **System prerequisite.** GTK4 must be installed to build the
  surface (pkg-config `gtk4`); the core builds anywhere.
- **Not this cell:** a web app (the Leptos/Yew/Sycamore cells);
  a game shell (the Slint cell); an HTTP service (the Axum/Warp
  cells); an MCP server (the rmcp cells).
