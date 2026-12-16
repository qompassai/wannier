//! Surface binding test: the core walk the window's two
//! callbacks drive (tap, tap, reset), exercised headlessly.
//! The Android half of the surface (the cdylib entry point)
//! cannot run on a host; what this template's contract pins is
//! that the callbacks' core sequence is the real one, and the
//! APK gate (scripts/build-android.sh + apksigner verify)
//! covers the packaging.

use slint_android_app_core::{AppState, Input, StepOutcome};

#[test]
fn core_walk_the_surface_callbacks_drive() {
    let mut state = AppState::new();
    assert_eq!(state.apply(Input::Tap), StepOutcome::Applied);
    assert_eq!(state.apply(Input::Tap), StepOutcome::Applied);
    assert_eq!(state.count(), 2);
    assert_eq!(state.message(), "Getting warm.");
    assert_eq!(state.apply(Input::Reset), StepOutcome::Applied);
    assert_eq!(state, AppState::new());
}
