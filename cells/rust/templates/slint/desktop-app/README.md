# Rust × Slint — desktop-app

A wannier template cell: a real, minimal Slint desktop application
in Rust — window, bound property, interactive element, headless
smoke test — with the estate's strict gates wired in.

- **Taxonomy (PLAN §2 vocabulary):** `gui` (desktop application).
- **Render:**
  `wannier copy <wannier-repo>//cells/rust/templates/slint/desktop-app <dst> [--ref <branch>] [--defaults | --data project_name=...]`
  (The `wannier scaffold` sugar does not reach cells under `cells/`
  in wannier 0.2.0 — a pre-existing tool gap; the `copy //` address
  is the address of record.)
- **Pin of record:** `slint = "=1.19.1"`, `slint-build = "=1.19.1"`
  (verified on crates.io 2026-12-09; 1.19.1 released 2026-11-24).

## Decision tree — should this project use Slint?

Work the branches in order; each condition is checkable before you
commit.

1. **The UI must run inside a web page, or the team ships web tech
   (HTML/CSS/JS) as its primary skill.** Check: the deliverable is a
   URL, or the hiring/design pipeline is web-based.
   → **Tauri** (webview shell over a Rust core) or a web framework.
   Slint renders its own surface; it is not a web stack.
2. **The surface is an internal tool where immediate-mode drawing and
   zero design ceremony beat any designed look.** Check: no designer,
   no brand surface, users are the developers themselves.
   → **egui**. Slint's markup/compiler step is overhead you will
   never recoup there.
3. **The team refuses a separate markup language and wants one pure
   Rust codebase with an Elm-style architecture.** Check: `.slint`
   files in the repo are a stated non-goal.
   → **iced**. You give up Slint's visual tooling and live preview.
4. **The surface is an editor-class app needing a fully custom,
   GPU-driven design system and the team accepts a younger,
   faster-moving API.** Check: custom chrome everywhere, no native
   widget expectations.
   → **GPUI** is the candidate to evaluate. Slint is the safer
   default until GPUI's API settles for your horizon.
5. **The app must present the operating system's own native widgets
   (platform accessibility tree, native menus/dialogs as widgets).**
   Check: a requirements document names native-widget behaviour.
   → **Native toolkit** (GTK / Qt / WinUI). Slint draws its own
   widgets and exposes them through its accessibility layer, which
   is not the same contract.
6. **None of the above, and:** the UI is a designed surface (game
   face, app shell, control panel), the core is Rust, no webview
   runtime may ship, and desktop + mobile/embedded reach from one
   markup is worth more than native widgets.
   → **Slint — this cell.**

**Recommendation:** for estate Rust surfaces — game faces, app
shells, editor tooling — Slint is the default (it is the estate's
one game face, pinned at 1.19.1). Reach for the alternatives only
when a branch above fires on a checkable condition, and record
which branch fired in the project's decision log.

## Platform discipline (estate requirement)

- **Wayland-first:** the payload runs on Slint's winit backend,
  which prefers Wayland on Linux; under Hyprland the rendered app
  is a native Wayland client. Nothing in the payload forces X11.
- **XDG desktop portal:** OS services (file chooser, sharing) are
  portal services on this estate. The hello surface calls none; the
  payload's `src/lib.rs` and `AGENTS.md` state the rule for the
  first dialog a project adds — portal-backed, never
  toolkit-private — so the contract is in force before the code
  exists. No portal behaviour is faked in the template.

## Gates (template-done, CELL-SHAPE §7)

1. Renders with `--defaults` and with a named `--data` set.
2. Rendered project: `cargo build` green; `cargo test` green,
   including the testing-backend smoke in `tests/smoke.rs`
   (headless: no real window, no display, no pixels — the test
   asserts the greeting property and one button activation).
3. `cargo clippy -- -D warnings` and `cargo fmt --check` green.
4. `wannier verify` on the render exits 0.
5. Every `docs/snippets/` file compiles against `=1.19.1`.
6. Docs pack complete: this README (decision tree),
   `docs/ARCHITECTURE.md`, `docs/SNIPPETS.md`, `docs/LINKS.md`, and
   the `cells/rust/template/frameworks/slint/` entry.

## Publish cues

Dry-run only (wannier never publishes): `cargo publish --dry-run`.
