//! Framework-free deterministic app-state core for the Slint
//! Android app template.
//!
//! One job: own the app's state and its transitions, with no
//! dependency on any UI framework or on Android, so the state
//! machine can be tested headlessly on any host and driven
//! identically by the Slint surface (desktop preview or the
//! Android activity). The surface reads this state after every
//! applied input and pushes it into Slint properties; user
//! intent enters as [`Input`] values through callbacks.
//!
//! Contracts: every transition is a pure function of the
//! current state and one input; the tap count is bounded by
//! [`COUNT_MAX`]; an input at the bound is reported as
//! [`StepOutcome::Rejected`] and leaves the state unchanged,
//! never a panic.

#![forbid(unsafe_code)]

/// Maximum taps the counter will accept before refusing to
/// advance further. A bound, not a target: a real app sets its
/// own.
pub const COUNT_MAX: u32 = 10_000;

/// One unit of user intent, as delivered by a surface callback.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Input {
    /// One tap on the counter button.
    Tap,
    /// Reset the counter to zero (legal in any state).
    Reset,
}

/// What one call to [`AppState::apply`] did.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum StepOutcome {
    /// The input was legal and the state advanced.
    Applied,
    /// The input is not legal in the current state (the counter
    /// is at its bound); state unchanged.
    Rejected,
}

/// The app's deterministic state.
///
/// Invariant (asserted in `apply`): `count <= COUNT_MAX`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct AppState {
    count: u32,
}

impl AppState {
    /// A fresh state with a zero count.
    pub fn new() -> Self {
        Self { count: 0 }
    }

    /// Taps applied so far (bounded by [`COUNT_MAX`]).
    pub fn count(&self) -> u32 {
        self.count
    }

    /// The encouragement line for the current count, as shown
    /// by the surface's `message` property. Presentation text
    /// is a core concern here because every surface must show
    /// the same words for the same state.
    pub fn message(&self) -> &'static str {
        match self.count {
            0 => "Tap the button to begin.",
            1..=9 => "Getting warm.",
            10..=99 => "On a roll.",
            _ => "Unstoppable.",
        }
    }

    /// Apply one input. `Tap` advances the count by one until
    /// [`COUNT_MAX`], where it is [`StepOutcome::Rejected`] and
    /// changes nothing. `Reset` always applies and zeroes the
    /// count.
    pub fn apply(&mut self, input: Input) -> StepOutcome {
        match input {
            Input::Tap => {
                if self.count >= COUNT_MAX {
                    return StepOutcome::Rejected;
                }
                self.count += 1;
                debug_assert!(self.count <= COUNT_MAX);
                StepOutcome::Applied
            }
            Input::Reset => {
                self.count = 0;
                StepOutcome::Applied
            }
        }
    }
}

impl Default for AppState {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fresh_state_is_zero_with_the_opening_message() {
        let state = AppState::new();
        assert_eq!(state.count(), 0);
        assert_eq!(state.message(), "Tap the button to begin.");
    }

    #[test]
    fn taps_advance_and_the_message_follows_the_count() {
        let mut state = AppState::new();
        assert_eq!(state.apply(Input::Tap), StepOutcome::Applied);
        assert_eq!(state.count(), 1);
        assert_eq!(state.message(), "Getting warm.");
        for _ in 0..9 {
            assert_eq!(state.apply(Input::Tap), StepOutcome::Applied);
        }
        assert_eq!(state.count(), 10);
        assert_eq!(state.message(), "On a roll.");
        for _ in 10..100 {
            assert_eq!(state.apply(Input::Tap), StepOutcome::Applied);
        }
        assert_eq!(state.count(), 100);
        assert_eq!(state.message(), "Unstoppable.");
    }

    #[test]
    fn reset_zeroes_from_any_count() {
        let mut state = AppState::new();
        for _ in 0..42 {
            assert_eq!(state.apply(Input::Tap), StepOutcome::Applied);
        }
        assert_eq!(state.apply(Input::Reset), StepOutcome::Applied);
        assert_eq!(state, AppState::new());
    }
}
