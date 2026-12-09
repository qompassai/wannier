# Rust × Slint — android-app

A wannier template cell: the same Slint hello surface as the
desktop cell, packaged as an Android `cdylib` on the estate's
Android build route (`cargo-apk` layout, per
`cells/android-template`).

- **Taxonomy (PLAN §2 vocabulary):** `mobile-companion` (Android
  application).
- **Render:**
  `wannier copy <wannier-repo>//cells/rust/templates/slint/android-app <dst> [--ref <branch>] [--defaults | --data project_name=...]`
- **Pin of record:** `slint = "=1.19.1"` with feature
  `backend-android-activity-06`, `slint-build = "=1.19.1"`
  (verified on crates.io 2026-12-09; 1.19.1 released 2026-11-24).
- **Entry point (per Slint 1.19's own Android guide):**
  `#[unsafe(no_mangle)] fn android_main(app: slint::android::AndroidApp)`
  in a `cdylib` crate; `slint::android::init(app)` installs the
  backend, then the generated window runs. The activity is
  `android.app.NativeActivity`, declared in
  `[package.metadata.android]` for cargo-apk.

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

## Android route (estate)

The payload carries `scripts/build-android.sh` from the estate's
`cells/android-template` (the build route of record): it detects
the cargo-apk layout from `[package.metadata.android]`, installs
`cargo-apk` if missing, and runs
`cargo apk build --release`. Minimum proven gate for this cell:
`cargo check --target aarch64-linux-android` with the NDK wired
(`ANDROID_NDK_HOME`); the full APK build is attempted wherever the
tooling exists and its result is recorded in the cell's landing
record — never claimed beyond what ran.

## Gates (template-done, CELL-SHAPE §7)

1. Renders with `--defaults` and with a named `--data` set.
2. Rendered project: `cargo check --target aarch64-linux-android`
   green with the NDK wired; full APK via the estate route where
   tooling exists (result recorded, boundary stated exactly).
3. Host-side `cargo test` green (pure-core tests; no window is
   constructed off-device), `cargo clippy -- -D warnings`,
   `cargo fmt --check`.
4. `wannier verify` on the render exits 0.
5. Every `docs/snippets/` file compiles against `=1.19.1` for
   `aarch64-linux-android`.
6. Docs pack complete: this README (decision tree),
   `docs/ARCHITECTURE.md`, `docs/SNIPPETS.md`, `docs/LINKS.md`, and
   the `cells/rust/template/frameworks/slint/` entry.

## Publish cues

Dry-run only (wannier never publishes):
`scripts/build-android.sh apk --dry-run`.
