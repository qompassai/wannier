//! Snippet: keyboard movement — read `ButtonInput<KeyCode>`, build a
//! direction, normalise it (diagonals are not faster), integrate
//! with a clamped frame delta, and clamp the result inside bounds.

use bevy::prelude::*;

/// Movement speed, world units per second.
pub const SPEED: f32 = 240.0;
/// Frame-delta ceiling, seconds — a stalled frame steps no further.
pub const MAX_FRAME_DELTA_SECONDS: f32 = 0.05;
/// Playfield half-extents.
pub const HALF_WIDTH: f32 = 400.0;
pub const HALF_HEIGHT: f32 = 300.0;

/// The steered entity.
#[derive(Component)]
pub struct Player;

/// Steer the player with the arrow keys or WASD.
pub fn move_player(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mut query: Query<&mut Transform, With<Player>>,
) {
    let mut direction = Vec2::ZERO;
    if keys.pressed(KeyCode::ArrowLeft) || keys.pressed(KeyCode::KeyA) {
        direction.x -= 1.0;
    }
    if keys.pressed(KeyCode::ArrowRight) || keys.pressed(KeyCode::KeyD) {
        direction.x += 1.0;
    }
    if keys.pressed(KeyCode::ArrowUp) || keys.pressed(KeyCode::KeyW) {
        direction.y += 1.0;
    }
    if keys.pressed(KeyCode::ArrowDown) || keys.pressed(KeyCode::KeyS) {
        direction.y -= 1.0;
    }
    let delta = time.delta_secs().min(MAX_FRAME_DELTA_SECONDS);
    let step = direction.normalize_or_zero() * SPEED * delta;
    for mut transform in &mut query {
        transform.translation.x =
            (transform.translation.x + step.x).clamp(-HALF_WIDTH, HALF_WIDTH);
        transform.translation.y =
            (transform.translation.y + step.y).clamp(-HALF_HEIGHT, HALF_HEIGHT);
    }
}

/// Register the system: `app.add_systems(Update, move_player)`.
pub fn register(app: &mut App) {
    app.add_systems(Update, move_player);
}
