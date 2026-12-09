# AGENTS.md

Agent-facing pointer for this project (rendered from the wannier
Rust × Slint `desktop-app` cell).

- **Stack:** Rust + Slint `=1.19.1` (exact pin; a version move is a
  deliberate act). Toolchain: `rust-toolchain` in this directory.
- **State split:** document state and logic live in the Rust core
  (`src/lib.rs`); `ui/*.slint` declares structure/presentation and
  reports intent via callbacks. Never park document state in markup
  or in a Slint `global` (globals are for app-wide settings only).
- **Property discipline:** declare direction (`in` / `out` /
  `in-out`) on every property and mean it; callbacks carry named
  intent, never whole documents for the host to diff.
- **Gates before done:** `cargo build`, `cargo test` (includes the
  headless testing-backend smoke in `tests/smoke.rs`),
  `cargo clippy -- -D warnings`, `cargo fmt --check`.
- **Platform:** Wayland-first on Linux (Slint/winit native Wayland
  path; verified target compositor: Hyprland). OS services go
  through the XDG desktop portal, never toolkit-private dialogs.
- **Dual usability:** every surface must be drivable by hand and to
  surgical precision through code (headless modes / testing backend),
  with parity between the two.
