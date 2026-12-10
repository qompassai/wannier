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
