# slint/android-app — Rust × Slint Android application template

A wannier cell that renders the estate's Android application: a
Cargo workspace in the core/surface shape —
`slint-android-app-core`, a framework-free deterministic
app-state core, and `slint-android-app-surface`, the only crate
that depends on Slint (`slint = "=1.19.1"`,
`slint-build = "=1.19.1"`, compiled through `build.rs` from
`ui/app-window.slint`). The surface builds two ways from one
`run()`: a desktop preview binary, and the Android cdylib whose
`android_main` entry the stock NativeActivity loads (Slint's
`backend-android-activity-06` backend, android-activity 0.6).

- **Use-case:** `android-app` — the wizard's Mobile platform.
  Before this cell, wannier held no framework cell the wizard
  could offer for mobile (`cells/android-template` is a folded
  standalone repo template, not a framework cell, and never
  reaches the wizard's axes).
- **Questions:** `project_name`, `project_description`,
  `account` (qompassai | ntranch).
- **Gates:** the rendered workspace builds and tests headlessly
  (`cargo build --locked` + `cargo test --locked`); the core
  crate's manifest names no Slint dependency (grep gate); the
  Android gate is `scripts/build-android.sh` in the rendered
  project — plain cargo + the NDK clang compiles the cdylib
  for aarch64-linux-android, aapt2 packages it with the
  template manifest, and `apksigner verify` must pass. No
  Gradle and no cargo-ndk on the route (cargo-ndk's env
  breaks Slint's SDK discovery; see
  `docs/FRAMEWORK-CHOICE.md`).
- **Licence:** payload code Apache-2.0; Slint is relied on
  under LicenseRef-Slint-Royalty-free-2.0 (census of record:
  CENSUS.md row 1), whose grant covers mobile applications —
  attribution duty at distribution time, see
  `docs/FRAMEWORK-CHOICE.md`.

Framework-choice note: `docs/FRAMEWORK-CHOICE.md`.
