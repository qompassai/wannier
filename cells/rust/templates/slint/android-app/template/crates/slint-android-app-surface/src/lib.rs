//! Slint Android app — surface library.
//!
//! One job: bind the framework-free app-state core
//! (`slint-android-app-core`) to the Slint window generated
//! from `ui/app-window.slint`. Properties flow core -> surface
//! (re-pushed after every mutation); callbacks flow surface ->
//! core (each user intent becomes one core [`Input`]). This
//! crate is the only one in the workspace that depends on
//! Slint.
//!
//! Two entry points, one body: the desktop preview binary
//! (`src/main.rs`) calls [`run`] directly, and the Android
//! activity calls it after `slint::android::init`. The Android
//! cdylib is this crate's `cdylib` lib target; the APK route is
//! `scripts/build-android.sh` (plain cargo + NDK clang +
//! aapt2, no Gradle, no cargo-ndk).
//!
//! Census of record: `~/workspace/rust-framework-templates-20261212/CENSUS.md`
//! row 1 — Slint 1.19.1; licence GPL-3.0-only OR
//! LicenseRef-Slint-Royalty-free-2.0 OR LicenseRef-Slint-Software-3.0
//! (estate relies on LicenseRef-Slint-Royalty-free-2.0, whose
//! grant covers mobile applications; attribution duty at
//! distribution time — see the scaffold README).

// `deny`, not `forbid`: Slint's generated code carries
// `#[allow(unsafe_code)]` on its vtable statics, and an `allow`
// cannot override a crate-level `forbid` (E0453). `deny` keeps
// estate code unsafe-free while letting the generated module's
// own allow stand. The one estate unsafe item is the
// `#[unsafe(no_mangle)]` attribute on `android_main`, which the
// attribute itself names.
#![deny(unsafe_code)]

use std::cell::RefCell;
use std::rc::Rc;

use slint::ComponentHandle;
use slint_android_app_core::{AppState, Input};

slint::include_modules!();

/// Push the full core state into the window's properties.
/// Called once at startup and after every applied or rejected
/// input, so the UI can never drift from the core.
fn push_state(window: &AppWindow, state: &AppState) {
    // The count is u32 in the core and int (i32) in Slint; the
    // core bound (10_000) sits well inside i32, and the
    // conversion is checked, never cast blindly.
    let count = i32::try_from(state.count()).expect("count exceeds Slint int range");
    window.set_count(count);
    window.set_message(state.message().into());
}

/// Register one window callback so it steps the shared core
/// state with `input` and re-pushes the state afterwards.
fn bind_input(
    window: &AppWindow,
    state: &Rc<RefCell<AppState>>,
    input: Input,
    register: fn(&AppWindow, Box<dyn Fn()>),
) {
    let weak = window.as_weak();
    let state = Rc::clone(state);
    register(
        window,
        Box::new(move || {
            state.borrow_mut().apply(input);
            if let Some(window) = weak.upgrade() {
                push_state(&window, &state.borrow());
            }
        }),
    );
}

/// Build the window, bind the core, and run the event loop.
/// The desktop preview binary and the Android activity both
/// end here.
pub fn run() -> Result<(), slint::PlatformError> {
    let state = Rc::new(RefCell::new(AppState::new()));
    let window = AppWindow::new()?;

    bind_input(&window, &state, Input::Tap, |w, f| w.on_tap_requested(f));
    bind_input(&window, &state, Input::Reset, |w, f| {
        w.on_reset_requested(f)
    });

    push_state(&window, &state.borrow());
    window.run()
}

/// The Android entry point: the native activity loads the
/// cdylib and calls this with the application handle. Slint's
/// Android backend must be initialised before any other Slint
/// call. (Slint 1.19.1 `android` module docs are the source of
/// this shape.) The `allow` is scoped to this one item: the
/// `unsafe_code` lint also fires on the `#[unsafe(no_mangle)]`
/// attribute itself, and this export is the crate's single
/// sanctioned unsafe item.
#[cfg(target_os = "android")]
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
fn android_main(app: slint::android::AndroidApp) {
    slint::android::init(app).expect("slint android backend must initialise");
    run().expect("slint android app must run");
}
