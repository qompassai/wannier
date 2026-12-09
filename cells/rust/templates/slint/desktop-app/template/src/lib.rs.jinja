//! {{ project_name }} — {{ project_description }}.
//!
//! Crate layout: this library owns the document state and all logic;
//! `ui/app-window.slint` declares structure and presentation only and
//! reports intent through callbacks. `src/main.rs` is a thin shell
//! that constructs the window and runs the event loop.
//!
//! Platform discipline (estate requirement): the app runs on Slint's
//! winit backend, which prefers Wayland on Linux — under Hyprland the
//! window is a native Wayland client, no XWayland requirement. OS
//! services (file chooser, sharing) go through the XDG desktop portal
//! in future work: use a portal-backed dialog crate rather than a
//! toolkit-private dialog, so the same code honours
//! xdg-desktop-portal-hyprland. No portal call exists in this hello
//! surface; nothing here fakes one.

// NOTE: no `#![forbid(unsafe_code)]` here — the code `slint-build`
// generates for the surface legitimately contains `unsafe` (vtable
// statics) and forbidding it at the crate root fails the build
// (E0453). Hand-written code in this crate contains no `unsafe`;
// that is the enforceable line, and it is grep-checkable.
slint::include_modules!();

/// Advance the counter by one, saturating at `i32::MAX`.
///
/// The counter is document state; this function is its only
/// transition. Saturation (not wrapping, not panic) is the contract:
/// a counter that cannot advance stays at its maximum.
pub fn next_counter(current: i32) -> i32 {
    current.saturating_add(1)
}

/// Construct the hello window and wire its callbacks to the core.
///
/// Failure is the typed `slint::PlatformError` from window
/// construction; the caller (`main`) owns reporting it.
pub fn create_app() -> Result<AppWindow, slint::PlatformError> {
    let ui = AppWindow::new()?;
    let weak = ui.as_weak();
    ui.on_increment(move || {
        let ui = weak.unwrap();
        ui.set_counter(next_counter(ui.get_counter()));
    });
    Ok(ui)
}

#[cfg(test)]
mod tests {
    use super::next_counter;

    // Validation half.
    #[test]
    fn counter_advances_by_one() {
        assert_eq!(next_counter(0), 1);
        assert_eq!(next_counter(41), 42);
    }

    // Adversarial half: the boundary must saturate, never wrap.
    #[test]
    fn counter_saturates_at_max() {
        assert_eq!(next_counter(i32::MAX), i32::MAX);
        assert_eq!(next_counter(-1), 0);
    }
}
