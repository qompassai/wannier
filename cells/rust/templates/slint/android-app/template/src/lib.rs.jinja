//! {{ project_name }} — {{ project_description }}.
//!
//! One Slint surface (`ui/app-window.slint`), one Rust core, two
//! entry points across the estate's cells: this Android cell enters
//! through `android_main` below; the desktop cell enters through
//! `main`. Document state and logic live here, never in markup.

// NOTE: no `#![forbid(unsafe_code)]` here — the code `slint-build`
// generates for the surface legitimately contains `unsafe` (vtable
// statics) and forbidding it at the crate root fails the build
// (E0453). The only hand-written `unsafe` in this crate is the
// `#[unsafe(no_mangle)]` attribute the Android entry point requires.
slint::include_modules!();

/// Advance the counter by one, saturating at `i32::MAX`.
/// The counter's only transition; saturation is the contract.
pub fn next_counter(current: i32) -> i32 {
    current.saturating_add(1)
}

/// Construct the hello window and wire its callbacks to the core.
pub fn create_app() -> Result<AppWindow, slint::PlatformError> {
    let ui = AppWindow::new()?;
    let weak = ui.as_weak();
    ui.on_increment(move || {
        let ui = weak.unwrap();
        ui.set_counter(next_counter(ui.get_counter()));
    });
    Ok(ui)
}

/// Android entry point (Slint 1.19 Android guide pattern).
///
/// `NativeActivity` loads this cdylib and calls `android_main`.
/// `slint::android::init` installs the Android backend and must run
/// before any window exists; then the same `create_app` the desktop
/// cell uses constructs the window and runs the event loop.
#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
fn android_main(app: slint::android::AndroidApp) {
    slint::android::init(app).expect("slint android backend initialises");
    let ui = create_app().expect("hello window constructs");
    ui.run().expect("event loop runs");
}

#[cfg(test)]
mod tests {
    use super::next_counter;

    // Validation half. (Pure-core tests only: no window is
    // constructed off-device.)
    #[test]
    fn counter_advances_by_one() {
        assert_eq!(next_counter(0), 1);
        assert_eq!(next_counter(41), 42);
    }

    // Adversarial half.
    #[test]
    fn counter_saturates_at_max() {
        assert_eq!(next_counter(i32::MAX), i32::MAX);
        assert_eq!(next_counter(-1), 0);
    }
}
