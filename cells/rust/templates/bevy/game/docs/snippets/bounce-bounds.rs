//! Snippet: velocity integration with wall bounce — integrate in
//! one system, reflect in another. The reflect math is a pure
//! function of one axis, so it is unit-testable without an app.

use bevy::prelude::*;

/// Playfield half-extents and the mover's edge length.
pub const HALF_WIDTH: f32 = 400.0;
pub const HALF_HEIGHT: f32 = 300.0;
pub const SIZE: f32 = 24.0;
/// Frame-delta ceiling, seconds.
pub const MAX_FRAME_DELTA_SECONDS: f32 = 0.05;

/// Linear velocity, world units per second.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct Velocity(pub Vec2);

/// The bouncing entity.
#[derive(Component)]
pub struct Ball;

/// Reflect one axis off a symmetric bound: returns the clamped
/// position and a velocity pointing back inside.
pub fn bounce_axis(position: f32, velocity: f32, limit: f32) -> (f32, f32) {
    if position > limit {
        (limit, -velocity.abs())
    } else if position < -limit {
        (-limit, velocity.abs())
    } else {
        (position, velocity)
    }
}

/// Integrate velocity into position.
pub fn integrate(time: Res<Time>, mut query: Query<(&mut Transform, &Velocity), With<Ball>>) {
    let delta = time.delta_secs().min(MAX_FRAME_DELTA_SECONDS);
    for (mut transform, velocity) in &mut query {
        transform.translation.x += velocity.0.x * delta;
        transform.translation.y += velocity.0.y * delta;
    }
}

/// Bounce the ball off the walls, sprite edge included.
pub fn bounce(mut query: Query<(&mut Transform, &mut Velocity), With<Ball>>) {
    let limit_x = HALF_WIDTH - SIZE / 2.0;
    let limit_y = HALF_HEIGHT - SIZE / 2.0;
    for (mut transform, mut velocity) in &mut query {
        let (x, vx) = bounce_axis(transform.translation.x, velocity.0.x, limit_x);
        let (y, vy) = bounce_axis(transform.translation.y, velocity.0.y, limit_y);
        transform.translation.x = x;
        transform.translation.y = y;
        velocity.0.x = vx;
        velocity.0.y = vy;
    }
}

/// Register both systems: `app.add_systems(Update, (integrate, bounce))`.
pub fn register(app: &mut App) {
    app.add_systems(Update, (integrate, bounce));
}
