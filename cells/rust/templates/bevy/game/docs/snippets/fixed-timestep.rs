//! Snippet: fixed-timestep simulation — gameplay physics that must
//! not depend on the render rate goes in `FixedUpdate`, which Bevy
//! steps at a fixed interval (64 Hz by default) and interpolates
//! the remainder. The system reads `Time<Fixed>`, whose delta is
//! the fixed step by construction.

use bevy::prelude::*;

/// Gravity, world units per second squared.
pub const GRAVITY: f32 = -980.0;
/// Floor height (the world's y=0 plane is the floor here).
pub const FLOOR_Y: f32 = 0.0;

/// Vertical velocity for the falling body.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct FallSpeed(pub f32);

/// The falling body.
#[derive(Component)]
pub struct Crate;

/// One fixed step of falling: accelerate, integrate, land.
pub fn fall(time: Res<Time<Fixed>>, mut query: Query<(&mut Transform, &mut FallSpeed), With<Crate>>) {
    let delta = time.delta_secs();
    for (mut transform, mut speed) in &mut query {
        speed.0 += GRAVITY * delta;
        transform.translation.y += speed.0 * delta;
        if transform.translation.y <= FLOOR_Y {
            transform.translation.y = FLOOR_Y;
            speed.0 = 0.0;
        }
    }
}

/// Register the system on the fixed schedule, not `Update`:
/// `app.add_systems(FixedUpdate, fall)`.
pub fn register(app: &mut App) {
    app.add_systems(FixedUpdate, fall);
}
