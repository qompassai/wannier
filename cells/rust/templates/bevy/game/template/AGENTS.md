# AGENTS.md

Agent configuration for this project (rendered from the wannier
`game` Bevy cell).

- **Stack:** Rust (toolchain pinned by `rust-toolchain`, copied from
  the wannier rust language cell) + Bevy `=0.20.1`. The pin is exact
  in `Cargo.toml` and `Cargo.lock` is the install of record — build
  with `cargo build --locked`, never a floating update.
- **Feature trim:** Bevy is depended on with
  `default-features = false` plus `default_app`, `default_platform`,
  `2d_bevy_render` — no 3D, UI, or audio stack. Do not re-enable the
  `default` bundle to grab one subsystem; add the single named
  feature the work needs and say so in the commit.
- **Shape:** `src/main.rs` is the composition root only (default
  plugins + window + `GamePlugin`). Game logic is ECS in
  `src/game.rs`: components are data, systems are functions over
  queries/resources, movement math is pure functions the systems
  call. No hidden state outside the world.
- **Gates before claiming done:** `cargo fmt --check`,
  `cargo clippy --all-targets -- -D warnings`,
  `cargo build --locked`, `cargo test --locked` — all green. The
  tests are the headless smoke: `MinimalPlugins` + `GamePlugin`
  stepping real schedules with no window; never claim a windowed
  run you did not do.
- **Style:** Tiger Style Rust — named bounds for every extent,
  speed, and delta (`game.rs` constants), frame delta always
  clamped (`MAX_FRAME_DELTA_SECONDS`), explicit errors over
  panics in game code.
- **Dev environment:** `flake.nix` (Rust toolchain + the window /
  render system libraries Bevy links) or any system with the
  pinned toolchain installed.
