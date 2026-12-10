# game — Rust × Bevy framework template

A wannier cell that renders a minimal-but-real Bevy 2D game:
a windowed scene with a keyboard-steered player sprite and a
free-moving orb that bounces off the playfield walls — real ECS
code (components, systems, a plugin), exact version pin, a
committed lockfile, and headless ECS tests. Codified from the
estate's shipping Bevy exemplar, light-show.

- **Taxonomy:** language `rust` · framework `bevy` · use-case
  `game` (PLAN vocabulary: `game`).
- **Render address:**
  `wannier copy <wannier-repo>//cells/rust/templates/bevy/game <dst> [--ref <ref>] [--data k=v]... [--defaults]`
- **Pins (crates.io, checked 2026-12-09):** `bevy` =0.20.1
  (current stable, published 2026-10-28; MSRV Rust 1.97.1).
  Toolchain: the rust language cell's `rust-toolchain`, copied
  into every render.
- **Feature trim:** `default-features = false` + `default_app`,
  `default_platform`, `2d_bevy_render`. Dropped from Bevy's
  `default` bundle: the 3D stack (`bevy_pbr`, `bevy_gltf`), UI
  (`bevy_ui`), audio (`bevy_audio` + codecs), and the `2d`
  bundle's `scene` and `picking` extras — the hello-surface uses
  none of them. The full rationale is a comment in the payload's
  `Cargo.toml`.

## Decision tree — is Bevy the right tool here?

Work the branches in order; each condition is checkable before you
write code.

1. **The deliverable must ship inside a web page** — the game is a
   surface inside a page the browser owns, and a multi-megabyte
   native/Wasm payload is not acceptable. Check: name the page
   that hosts it; if there is one, this is web work. →
   **Three.js** (the estate's `web-3d-app` cell) or a web engine
   export; not a native Bevy binary.
2. **You need a visual editor, an asset store, and a team-scale
   content pipeline more than you need code-first control.**
   Check: list who authors content; if non-programmers author
   most of it in an editor, an ECS code base is the wrong centre.
   → **Engine-class tools** (Godot, Unity) as study/tooling
   surfaces per estate rulings; Bevy has no bundled editor.
3. **The game is 2D UI-heavy** — menus, dialogue, inventory — with
   little simulated world. Check: count screens vs simulated
   entities; if screens dominate, a GUI toolkit carries it
   better. → **Slint** (the estate's Rust GUI cells) with the
   game logic behind it.
4. **The game is a visual novel** — branching text, sprites,
   rollback. Check: the core loop is reading and choosing. →
   **Ren'Py-class tooling** (estate tooling support exists);
   do not rebuild a VN engine on an ECS.
5. **You need a code-first game with a simulated world** —
   entities, systems, deterministic-ish stepping, Rust types end
   to end — and the estate's own shipping game (light-show) is
   the precedent. Check: the core loop is simulation, the team
   writes Rust, and shipping routes are desktop/store builds of
   a native binary. → **Bevy — this cell.**

**Recommendation:** for estate games whose centre is a simulated
world in Rust, Bevy via this cell is the default — it is the
stack light-show ships on. Escalate to branches 1–4 only when
their checkable condition is actually met.

## Gates (evidence of record, 2026-12-09)

1. Renders via `wannier copy` with `--defaults` and with a named
   `--data` set; both renders build green; `wannier verify` on a
   render exits 0.
2. In each render: `cargo build --locked`,
   `cargo test --locked` — the tests are the headless smoke:
   `MinimalPlugins` + `GamePlugin` stepping 10 real schedule
   updates with no window and no renderer, asserting the spawn
   contract (one camera, one player, one orb) and the bounce
   invariant (an orb forced 500 units outside the field is
   clamped back in with its velocity pointing inward). No real
   window was used or claimed.
3. `cargo clippy --all-targets --locked -- -D warnings` and
   `cargo fmt --check` clean in the renders.
4. Rendered `LICENSE` passes the TEMPLATE-STANDARD checksum gate:
   byte-identical to the estate canonical Apache-2.0 text
   (sha256 `76f61036…`, qompassai/phlow) modulo the appendix
   copyright line, which reads `Copyright 2026 Qompass AI`.
5. Snippet gate: every `docs/snippets/` file compiles against
   the pin (`cargo check` in a scratch crate sharing the
   payload's dependency pins).

## Publish cues

Dry-run only (wannier never publishes): `cargo publish --dry-run`.

## Docs pack

- `docs/ARCHITECTURE.md` — app/plugin structure and frame flow
  (Mermaid).
- `docs/SNIPPETS.md` + `docs/snippets/` — gated code fragments,
  written as severity-tagged rules (TEMPLATE-STANDARD §6 format).
- `docs/LINKS.md` — official links with dated currency evidence.
- Framework entry: `cells/rust/template/frameworks/bevy/README.md`.
