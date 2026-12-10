//! The game itself: components, systems, and the plugin that wires
//! them into an [`App`]. Everything here is plain ECS — systems take
//! queries and resources, mutate components, and hold no hidden
//! state — so the whole surface runs headless in tests with no
//! window and no renderer (see the `tests` module at the bottom).

use bevy::prelude::*;

/// Player movement speed, world units per second.
pub const PLAYER_SPEED: f32 = 240.0;
/// Player sprite edge length, world units.
pub const PLAYER_SIZE: f32 = 48.0;
/// Orb sprite edge length, world units.
pub const ORB_SIZE: f32 = 24.0;
/// Orb spawn velocity, world units per second (x, then y = 0.6 * x).
pub const ORB_SPEED: f32 = 120.0;
/// Playfield half-extent on x. Entities clamp / bounce inside it.
pub const WORLD_HALF_WIDTH: f32 = 400.0;
/// Playfield half-extent on y. Entities clamp / bounce inside it.
pub const WORLD_HALF_HEIGHT: f32 = 300.0;
/// Frame-delta ceiling, seconds. A stalled frame (debugger pause,
/// window drag) can never teleport an entity further than one
/// clamped step.
pub const MAX_FRAME_DELTA_SECONDS: f32 = 0.05;

/// The keyboard-steered sprite.
#[derive(Component)]
pub struct Player;

/// The free-moving sprite that bounces around the playfield.
#[derive(Component)]
pub struct Orb;

/// Linear velocity, world units per second.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct Velocity(pub Vec2);

/// This game's plugin: startup spawning plus the per-frame systems.
pub struct GamePlugin;

impl Plugin for GamePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup)
            .add_systems(Update, (move_player, move_orb, bounce_orb));
    }
}

/// Spawn the camera, the player, and the orb. Sprites are solid
/// colours — the hello-surface needs no asset files.
fn setup(mut commands: Commands) {
    commands.spawn(Camera2d);
    commands.spawn((
        Player,
        Sprite::from_color(Color::srgb(0.25, 0.55, 0.95), Vec2::splat(PLAYER_SIZE)),
        Transform::from_xyz(-WORLD_HALF_WIDTH / 2.0, 0.0, 0.0),
    ));
    commands.spawn((
        Orb,
        Velocity(Vec2::new(ORB_SPEED, ORB_SPEED * 0.6)),
        Sprite::from_color(Color::srgb(0.95, 0.60, 0.25), Vec2::splat(ORB_SIZE)),
        Transform::from_xyz(WORLD_HALF_WIDTH / 2.0, WORLD_HALF_HEIGHT / 2.0, 0.0),
    ));
}

/// The frame delta every system integrates with: the real delta,
/// clamped to [`MAX_FRAME_DELTA_SECONDS`].
pub fn frame_delta(time: &Time) -> f32 {
    time.delta_secs().min(MAX_FRAME_DELTA_SECONDS)
}

/// One player step: direction normalised (diagonals are not faster),
/// scaled by speed and the clamped delta. Pure — the movement math
/// is testable without an app.
pub fn player_step(direction: Vec2, delta_seconds: f32) -> Vec2 {
    let delta = delta_seconds.clamp(0.0, MAX_FRAME_DELTA_SECONDS);
    direction.normalize_or_zero() * PLAYER_SPEED * delta
}

/// Reflect one axis of a position/velocity pair off a symmetric
/// bound. Returns the clamped position and a velocity pointing
/// back inside; a pair already inside passes through unchanged.
pub fn bounce_axis(position: f32, velocity: f32, limit: f32) -> (f32, f32) {
    if position > limit {
        (limit, -velocity.abs())
    } else if position < -limit {
        (-limit, velocity.abs())
    } else {
        (position, velocity)
    }
}

/// Steer the player with the arrow keys or WASD, clamped inside
/// the playfield.
fn move_player(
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
    let step = player_step(direction, frame_delta(&time));
    for mut transform in &mut query {
        transform.translation.x =
            (transform.translation.x + step.x).clamp(-WORLD_HALF_WIDTH, WORLD_HALF_WIDTH);
        transform.translation.y =
            (transform.translation.y + step.y).clamp(-WORLD_HALF_HEIGHT, WORLD_HALF_HEIGHT);
    }
}

/// Integrate the orb's velocity.
fn move_orb(time: Res<Time>, mut query: Query<(&mut Transform, &Velocity), With<Orb>>) {
    let delta = frame_delta(&time);
    for (mut transform, velocity) in &mut query {
        transform.translation.x += velocity.0.x * delta;
        transform.translation.y += velocity.0.y * delta;
    }
}

/// Bounce the orb off the playfield walls, sprite edge included,
/// so it never leaves the field.
fn bounce_orb(mut query: Query<(&mut Transform, &mut Velocity), With<Orb>>) {
    let limit_x = WORLD_HALF_WIDTH - ORB_SIZE / 2.0;
    let limit_y = WORLD_HALF_HEIGHT - ORB_SIZE / 2.0;
    for (mut transform, mut velocity) in &mut query {
        let (x, vx) = bounce_axis(transform.translation.x, velocity.0.x, limit_x);
        let (y, vy) = bounce_axis(transform.translation.y, velocity.0.y, limit_y);
        transform.translation.x = x;
        transform.translation.y = y;
        velocity.0.x = vx;
        velocity.0.y = vy;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Headless app: `MinimalPlugins` (task pools + time, no window,
    /// no renderer) plus the game plugin and a manual keyboard
    /// resource. This is the headless smoke mechanism — the ECS
    /// surface runs real schedules; no window is claimed.
    fn headless_app() -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_plugins(GamePlugin)
            .insert_resource(ButtonInput::<KeyCode>::default());
        app
    }

    // --- validation ---

    #[test]
    fn headless_smoke_spawns_camera_player_and_orb() {
        let mut app = headless_app();
        for _ in 0..10 {
            app.update();
        }
        let world = app.world_mut();
        let mut players = world.query_filtered::<Entity, With<Player>>();
        assert_eq!(players.iter(world).count(), 1, "exactly one player");
        let mut orbs = world.query_filtered::<Entity, With<Orb>>();
        assert_eq!(orbs.iter(world).count(), 1, "exactly one orb");
        let mut cameras = world.query_filtered::<Entity, With<Camera2d>>();
        assert_eq!(cameras.iter(world).count(), 1, "exactly one camera");
    }

    #[test]
    fn player_step_moves_at_speed_for_one_clamped_frame() {
        let step = player_step(Vec2::X, MAX_FRAME_DELTA_SECONDS);
        assert!((step.x - PLAYER_SPEED * MAX_FRAME_DELTA_SECONDS).abs() < 1e-4);
        assert_eq!(step.y, 0.0);
    }

    #[test]
    fn diagonal_step_is_not_faster_than_cardinal() {
        let cardinal = player_step(Vec2::X, MAX_FRAME_DELTA_SECONDS).length();
        let diagonal = player_step(Vec2::ONE, MAX_FRAME_DELTA_SECONDS).length();
        assert!((diagonal - cardinal).abs() < 1e-4);
    }

    #[test]
    fn bounce_axis_passes_an_inside_pair_through() {
        assert_eq!(bounce_axis(10.0, -50.0, 100.0), (10.0, -50.0));
    }

    // --- adversarial ---

    #[test]
    fn oversized_delta_is_clamped_no_teleport() {
        let huge = player_step(Vec2::X, 60.0);
        let clamped = player_step(Vec2::X, MAX_FRAME_DELTA_SECONDS);
        assert_eq!(huge, clamped, "a 60 s frame steps like a clamped frame");
    }

    #[test]
    fn zero_and_negative_deltas_move_nothing() {
        assert_eq!(player_step(Vec2::X, 0.0), Vec2::ZERO);
        assert_eq!(player_step(Vec2::X, -1.0), Vec2::ZERO);
        assert_eq!(player_step(Vec2::ZERO, MAX_FRAME_DELTA_SECONDS), Vec2::ZERO);
    }

    #[test]
    fn bounce_axis_reflects_and_points_back_inside() {
        // Arriving at the wall still moving outward (sign must flip
        // to inward) and arriving already moving inward (sign kept).
        assert_eq!(bounce_axis(150.0, 80.0, 100.0), (100.0, -80.0));
        assert_eq!(bounce_axis(150.0, -80.0, 100.0), (100.0, -80.0));
        assert_eq!(bounce_axis(-150.0, -80.0, 100.0), (-100.0, 80.0));
        assert_eq!(bounce_axis(-150.0, 80.0, 100.0), (-100.0, 80.0));
    }

    #[test]
    fn orb_forced_outside_is_bounced_back_inside_by_the_app() {
        let mut app = headless_app();
        app.update(); // Startup: spawn.
        let world = app.world_mut();
        let mut orbs = world.query_filtered::<Entity, With<Orb>>();
        let orb = orbs.iter(world).next().expect("orb spawned");
        let mut transform = *world.get_mut::<Transform>(orb).expect("orb transform");
        transform.translation.x = WORLD_HALF_WIDTH + 500.0;
        *world.get_mut::<Transform>(orb).expect("orb transform") = transform;
        app.update();
        let world = app.world_mut();
        let after = *world.get::<Transform>(orb).expect("orb transform");
        let limit_x = WORLD_HALF_WIDTH - ORB_SIZE / 2.0;
        assert!(
            after.translation.x <= limit_x + ORB_SPEED * MAX_FRAME_DELTA_SECONDS,
            "orb escaped: x = {}",
            after.translation.x
        );
        let velocity = *world.get::<Velocity>(orb).expect("orb velocity");
        assert!(velocity.0.x < 0.0, "orb velocity must point back inside");
    }
}
