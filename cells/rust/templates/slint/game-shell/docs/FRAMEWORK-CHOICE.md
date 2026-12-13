# Framework choice — Slint for the game shell

Why this cell is Slint, and when to pick it.

- **The estate's one game face.** Slint 1.19.1 is the UI framework of
  record for estate game/app surfaces (programme census:
  `~/workspace/rust-framework-templates-20261212/CENSUS.md` row 1 —
  crates.io `"max_stable_version": "1.19.1"`, stable release dated
  2026-11-24). A new game shell starts here, not on a second UI stack.
- **Compiled, declarative UI.** Designs are `.slint` files compiled by
  `slint-build` into generated Rust structs: properties and callbacks
  are typed at the boundary, and markup errors are build errors. That
  is what makes the core/surface split mechanical — the surface crate
  is the only place generated code, properties, and callbacks exist.
- **Licence.** Tri-licence of record: `GPL-3.0-only OR
  LicenseRef-Slint-Royalty-free-2.0 OR LicenseRef-Slint-Software-3.0`.
  The estate relies on the Royalty-free-2.0 option (coordinator ruling
  in the programme record): desktop/mobile/web applications, any
  application licence, with the attribution duty (AboutSlint widget or
  the Slint badge on the download page). Embedded systems are outside
  that grant — an embedded target re-opens the licence question before
  it starts, it does not inherit this cell's posture.
- **Not this cell:** a headless tool or server (no window — use a
  plain Rust template); an MCP server (the rmcp cells); a web-frontend
  SSG (the Leptos cell).
