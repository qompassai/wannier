# Snippets — Rust × Slint android-app

Each snippet is a file under `snippets/` and is reproduced
verbatim below. Gate: every snippet compiles against the
cell's pinned Slint (`=1.19.1`) — see each file's header
for the exact check command and target.

## The android_main entry point

The platform entry: install the backend, then construct and run the same window the desktop cell builds.

```rust
//! Snippet (Android): the `android_main` entry point.
//!
//! The crate is a `cdylib`; the Android backend
//! (`backend-android-activity-06`) calls `android_main` with the
//! activity handle. `slint::android::init` installs the backend
//! before any window exists. Checked with
//! `cargo check --target aarch64-linux-android` against
//! slint = "=1.19.1".

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
fn android_main(app: slint::android::AndroidApp) {
    slint::android::init(app).expect("android backend initialises");
    // Construct the generated window type here and call .run().
}
```

## Lifecycle events with init_with_event_listener

Pause/Resume are where Android apps persist and reload state; the listener is the hook.

```rust
//! Snippet (Android): observing lifecycle/input events.
//!
//! `init_with_event_listener` receives every
//! `android_activity::PollEvent` — lifecycle transitions, input,
//! window focus — before the backend processes it. Use it to pause
//! work on `MainEvent::Destroy` / save state on `MainEvent::Pause`,
//! never to bypass the backend's own handling.
//! Checked with `cargo check --target aarch64-linux-android`
//! against slint = "=1.19.1".

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
fn android_main(app: slint::android::AndroidApp) {
    use slint::android::android_activity::{MainEvent, PollEvent};

    slint::android::init_with_event_listener(app, |event| match event {
        PollEvent::Main(MainEvent::Pause) => {
            // Persist document state here: Android may reclaim the
            // process after Pause without further notice.
        }
        PollEvent::Main(MainEvent::Resume { .. }) => {
            // Reload anything the system may have invalidated.
        }
        _ => {}
    })
    .expect("android backend initialises");
    // Construct the generated window type here and call .run().
}
```

## One UI core, two entry points

The factoring that keeps desktop and Android on one `.slint` surface with platform code confined to entry points.

```rust
//! Snippet (Android): shared UI core, platform entry points.
//!
//! One `.slint` surface serves desktop and Android. The platform
//! difference lives only in the entry point: `main` on desktop,
//! `android_main` on Android. This file is the Android half of that
//! split, factored so the window-construction call is identical on
//! both platforms.
//! Checked with `cargo check --target aarch64-linux-android`
//! against slint = "=1.19.1".

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
fn android_main(app: slint::android::AndroidApp) {
    slint::android::init(app).expect("android backend initialises");
    // e.g. crate::create_app().expect("window").run().expect("loop");
}
```
