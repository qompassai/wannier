# Framework choice — macroquad for the game loop

Why this cell is macroquad, and when to pick it.

- **The beginner-simple 2D game library.** macroquad 0.4.16
  (programme census:
  `~/workspace/rust-framework-templates-20261212/CENSUS.md` row 22
  — crates.io `"max_stable_version": "0.4.16"`) "attempts to avoid
  any rust-specific programming concepts like lifetimes/borrowing",
  runs the same code on PC/HTML5/Android/iOS, and batches 2D
  geometry automatically (docs.rs macroquad 0.4.16 crate root).
- **Headless boundary, stated honestly.** macroquad documents no
  in-process test route: the only documented run mode is the
  `#[macroquad::main]` loop over a miniquad window/GL context, so
  the template factors the per-frame transition into a surface
  method that delegates to the framework-free core and gates that
  method in tests — window creation is compile-gated. A framework
  with a documented headless render route (the Slint or Sycamore
  cells) gates further; this cell names its boundary instead of
  faking one.
- **Licence.** MIT OR Apache-2.0 (census row 22) — the estate
  relies on Apache-2.0; estate payload code is Apache-2.0.
- **Feature discipline.** No optional features: 0.4.16 has 6 flags
  (audio, backtrace, glam-serde, log, log-rs, quad-snd), 0 on by
  default, and `default` enables nothing; the loop needs none of
  the gated surface.
- **System prerequisite.** The surface links miniquad's native
  backends (X11/GL class libraries on Linux); the core builds
  anywhere.
- **Not this cell:** a retained-mode game engine with an editor
  (the Fyrox cell); a component UI (the Slint/egui cells); a web
  app (the Leptos/Yew/Sycamore cells); an HTTP service (the
  Axum/Warp cells).
