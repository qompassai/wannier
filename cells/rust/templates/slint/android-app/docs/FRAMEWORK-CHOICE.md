# Framework choice — Slint for the Android application

Why this cell is Slint, and how the Android half is built.

- **The estate's one game face, on the phone too.** Slint
  1.19.1 is the UI framework of record for estate game/app
  surfaces (programme census:
  `~/workspace/rust-framework-templates-20261212/CENSUS.md`
  row 1 — crates.io `"max_stable_version": "1.19.1"`, stable
  release dated 2026-11-24). The mobile platform starts on the
  same stack as the desktop game shell, not on a second UI
  framework: one `.slint` language, one core/surface law.
- **The Android route is Slint's own.** Slint's
  `backend-android-activity-06` feature rides the
  android-activity crate (0.6 line): the app is a `cdylib`
  exporting `android_main`, loaded by the stock
  `android.app.NativeActivity`. The surface's `run()` is
  shared verbatim between the desktop preview binary and the
  Android entry, so host tests exercise the same binding the
  phone runs. This is the wiring ONTrack proved on primo
  (android-activity 0.6, jni 0.21, ndk-context 0.1 in its
  tree); the cell pins it to the estate Slint (1.19.1).
- **Packaging without Gradle — and without cargo-ndk.**
  `scripts/build-android.sh` compiles with plain cargo
  against the NDK's clang and packages with the SDK's own
  aapt2/zipalign/apksigner against the template's
  hand-written `AndroidManifest.xml`, signed with the
  standard debug key. A Gradle wrapper would be a second
  build system to keep honest for a manifest, one library,
  and no Java code. cargo-ndk (the estate's usual Android
  driver, ONTrack / light-show) is excluded by evidence:
  its injected environment breaks the Slint backend build
  script's SDK discovery — `i-slint-backend-android-activity`
  dies with "No Android platforms found" under cargo-ndk
  4.1.2 while the same tree builds clean under plain cargo
  with the same `ANDROID_HOME` (reproduced 2026-12-15).
  ONTrack never hit this because its packaging is Gradle.
  cargo-apk-class tooling remains compatible via the
  surface's `[package.metadata.android]`.
- **Renderer.** The android-activity backend renders through
  Slint's femtovg renderer (OpenGL ES) by default — the same
  renderer family the desktop surface uses, so a design
  proven in the preview carries to the device.
- **Licence.** Tri-licence of record: `GPL-3.0-only OR
  LicenseRef-Slint-Royalty-free-2.0 OR
  LicenseRef-Slint-Software-3.0`. The estate relies on the
  Royalty-free-2.0 option, whose grant expressly covers
  desktop and mobile applications, with the attribution duty
  (AboutSlint widget or the Slint badge on the download
  page). Embedded systems are outside that grant — an
  embedded target re-opens the licence question before it
  starts, it does not inherit this cell's posture.
- **Not this cell:** a desktop-only app (the egui/relm4/tauri
  desktop cells, or the gpui dual-app); a game shell (the
  slint game-shell cell — this cell's sibling, minus the
  Android half); anything iOS — no estate cell targets iOS,
  and this one does not pretend to.
