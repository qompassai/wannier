//! Snippet: a custom plugin — the unit of composition in Bevy.
//! A plugin owns its resource initialisation and system
//! registration, so `main` stays a list of plugin names and each
//! feature can be added or removed in one line.

use bevy::prelude::*;

/// Plugin-owned state: how many whole seconds the game has run.
#[derive(Resource, Default)]
pub struct ElapsedSeconds {
    pub whole_seconds: u64,
    remainder: f32,
}

/// Accumulate frame time into whole seconds.
pub fn count_seconds(time: Res<Time>, mut elapsed: ResMut<ElapsedSeconds>) {
    elapsed.remainder += time.delta_secs();
    while elapsed.remainder >= 1.0 {
        elapsed.remainder -= 1.0;
        elapsed.whole_seconds += 1;
    }
}

/// The plugin: initialise the resource, register the system.
pub struct ClockPlugin;

impl Plugin for ClockPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ElapsedSeconds>()
            .add_systems(Update, count_seconds);
    }
}

/// Use it from the composition root: `app.add_plugins(ClockPlugin)`.
pub fn register(app: &mut App) {
    app.add_plugins(ClockPlugin);
}
