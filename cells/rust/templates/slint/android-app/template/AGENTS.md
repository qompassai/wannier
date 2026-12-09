# AGENTS.md

Agent-facing pointer for this project (rendered from the wannier
Rust × Slint `android-app` cell).

- **Stack:** Rust + Slint `=1.19.1` (exact pin) with feature
  `backend-android-activity-06`; the crate is a `cdylib` entered
  through `android_main` (see `src/lib.rs`). Toolchain:
  `rust-toolchain` in this directory (includes the Android targets).
- **Build route:** the estate Android route —
  `scripts/build-android.sh` (cargo-apk layout, from
  `cells/android-template`). Minimum check:
  `cargo check --target aarch64-linux-android` with
  `ANDROID_NDK_HOME` wired to an installed NDK.
- **State split:** document state and logic live in the Rust core;
  `ui/*.slint` declares structure/presentation and reports intent
  via callbacks. Lifecycle persistence hooks belong in an
  `init_with_event_listener` handler (see the cell's
  `docs/snippets/`), not in markup.
- **Gates before done:** host `cargo test`, `cargo clippy -- -D warnings`,
  `cargo fmt --check`, and the Android-target check above. State the
  verification boundary exactly: a host check is not an on-device run.
