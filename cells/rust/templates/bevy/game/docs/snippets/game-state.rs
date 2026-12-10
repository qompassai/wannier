//! Snippet: game states — a `States` enum drives schedule-level
//! flow (menu → playing → paused). Systems run only in their state
//! via `run_if(in_state(..))`; transitions fire `OnEnter` /
//! `OnExit` systems. State machinery ships in Bevy's
//! `default_app` feature group — no extra dependency.

use bevy::prelude::*;

/// Top-level flow. `#[derive(States)]` requires `Default` (the
/// starting state), `Hash`, `PartialEq`, `Eq`, `Clone`, `Debug`.
#[derive(States, Default, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum GameState {
    #[default]
    Menu,
    Playing,
    Paused,
}

/// Runs once when the game enters `Playing` (from any other state).
pub fn on_enter_playing() {
    info!("entering Playing");
}

/// A system that should only tick while playing.
pub fn play_tick() {}

/// Register the state: `app.init_state::<GameState>()`, the enter
/// hook, and the gated system.
pub fn register(app: &mut App) {
    app.init_state::<GameState>()
        .add_systems(OnEnter(GameState::Playing), on_enter_playing)
        .add_systems(Update, play_tick.run_if(in_state(GameState::Playing)));
}

/// Request a transition from any system:
/// `next_state.set(GameState::Paused)` on a
/// `ResMut<NextState<GameState>>` parameter.
pub fn pause_game(mut next_state: ResMut<NextState<GameState>>) {
    next_state.set(GameState::Paused);
}
