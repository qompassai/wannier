# Snippets — rules

Idiomatic fragments for this template, pinned to the same version as
the payload (`bevy` `=0.20.1`, feature trim as in the payload's
`Cargo.toml`). The pack is written as rules (TEMPLATE-STANDARD §6
format): each entry is small, individually referenceable, and
severity-tagged. Each rule's code is a file under `docs/snippets/`
with identical contents, and every file compiles against the pin in
a scratch crate sharing the payload's dependency pins (`cargo
check`) — that is the snippet gate. A snippet that does not compile
against the pin is a defect.

## BEVY-R01 — hello-surface.rs

- **Severity:** must
- **Group:** The tasks the template's own hello-surface touches (1 of 3).
- **Rule:** The hello surface is a Startup system that spawns a Camera2d and one coloured sprite — no asset files, no renderer setup by hand.
- **File:** `docs/snippets/hello-surface.rs`

```rust
//! Snippet: the hello surface — a camera and one coloured sprite,
//! spawned by a Startup system. No asset files: `Sprite::from_color`
//! is the whole content pipeline at this size.

use bevy::prelude::*;

/// Marker for the sprite this surface spawns.
#[derive(Component)]
pub struct Hero;

/// Spawn the 2D camera and the hero sprite at the origin.
pub fn setup(mut commands: Commands) {
    commands.spawn(Camera2d);
    commands.spawn((
        Hero,
        Sprite::from_color(Color::srgb(0.25, 0.55, 0.95), Vec2::splat(48.0)),
        Transform::from_xyz(0.0, 0.0, 0.0),
    ));
}

/// Register the surface: `app.add_systems(Startup, setup)`.
pub fn register(app: &mut App) {
    app.add_systems(Startup, setup);
}
```

## BEVY-R02 — keyboard-movement.rs

- **Severity:** must
- **Group:** The tasks the template's own hello-surface touches (2 of 3).
- **Rule:** Steer by building a direction from ButtonInput<KeyCode>, normalising it, and integrating with a frame delta clamped to a named ceiling; clamp the result inside named bounds.
- **File:** `docs/snippets/keyboard-movement.rs`

```rust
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
```

## BEVY-R03 — bounce-bounds.rs

- **Severity:** must
- **Group:** The tasks the template's own hello-surface touches (3 of 3).
- **Rule:** Integrate velocity and reflect it in separate systems; the reflect math is a pure per-axis function so it is unit-testable without an app.
- **File:** `docs/snippets/bounce-bounds.rs`

```rust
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
```

## BEVY-R04 — fixed-timestep.rs

- **Severity:** should
- **Group:** The next three things every project does next (1 of 3).
- **Rule:** Rate-independent simulation (physics, falling, timers that gate gameplay) runs in FixedUpdate and reads Time<Fixed>, never the render-rate Update delta.
- **File:** `docs/snippets/fixed-timestep.rs`

```rust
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
```

## BEVY-R05 — game-state.rs

- **Severity:** should
- **Group:** The next three things every project does next (2 of 3).
- **Rule:** Flow between menu / playing / paused is a States enum with OnEnter/OnExit hooks and run_if(in_state(..)) gating, not boolean flags scattered through systems.
- **File:** `docs/snippets/game-state.rs`

```rust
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
```

## BEVY-R06 — custom-plugin.rs

- **Severity:** must
- **Group:** The next three things every project does next (3 of 3).
- **Rule:** Every feature beyond the hello surface ships as a Plugin that owns its resource initialisation and system registration; main stays a list of plugin names.
- **File:** `docs/snippets/custom-plugin.rs`

```rust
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
```
