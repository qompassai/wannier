//! Adversarial tests for the app-state core: the count bound
//! is a hard stop that never mutates state, and reset at the
//! bound still applies.

use slint_android_app_core::{AppState, COUNT_MAX, Input, StepOutcome};

#[test]
fn count_bound_is_a_hard_stop() {
    let mut state = AppState::new();
    for _ in 0..COUNT_MAX {
        assert_eq!(state.apply(Input::Tap), StepOutcome::Applied);
    }
    assert_eq!(state.count(), COUNT_MAX);
    let before = state;
    assert_eq!(state.apply(Input::Tap), StepOutcome::Rejected);
    assert_eq!(state, before, "rejected tap at the bound mutated state");
}

#[test]
fn reset_applies_at_the_bound() {
    let mut state = AppState::new();
    for _ in 0..COUNT_MAX {
        assert_eq!(state.apply(Input::Tap), StepOutcome::Applied);
    }
    assert_eq!(state.apply(Input::Reset), StepOutcome::Applied);
    assert_eq!(state, AppState::new());
    // And the counter accepts taps again afterwards.
    assert_eq!(state.apply(Input::Tap), StepOutcome::Applied);
    assert_eq!(state.count(), 1);
}
