# Architecture — the rendered project

The rendered project is deliberately small: a composition root that
assembles plugins, and one game module holding all ECS code. Bevy's
engine plugins own the window, renderer, and schedules; the game
owns components and systems only.

```mermaid
flowchart TD
    MAIN[src/main.rs<br/>composition root] --> DP[DefaultPlugins<br/>window · renderer · input · assets]
    MAIN --> GP[GamePlugin<br/>src/game.rs]
    GP --> SETUP[setup · Startup<br/>spawn Camera2d · Player · Orb]
    GP --> MOVE[move_player · Update<br/>ButtonInput → clamped step]
    GP --> ORB[move_orb + bounce_orb · Update<br/>integrate → bounce_axis]
    SETUP --> WORLD[(World<br/>components: Transform · Sprite · Velocity)]
    MOVE --> WORLD
    ORB --> WORLD
    TEST[tests · game.rs<br/>MinimalPlugins + GamePlugin] -. headless, no window .-> GP
```

```mermaid
sequenceDiagram
    participant App
    participant Startup
    participant Update
    participant World
    App->>Startup: first update
    Startup->>World: spawn Camera2d, Player, Orb(Velocity)
    loop each frame
        App->>Update: run systems
        Update->>World: move_player (input, clamped delta)
        Update->>World: move_orb (integrate)
        Update->>World: bounce_orb (reflect at walls)
    end
```

## Notes

- **Module structure:** `src/main.rs` is the composition root only;
  all game code is `src/game.rs`. Diagram nodes map to payload paths
  one-to-one: `src/main.rs` → `template/src/main.rs.jinja`,
  `src/game.rs` → `template/src/game.rs`.
- **Ownership:** the `App` owns the world; `GamePlugin` owns system
  registration; entities own their components. There is no global
  or static game state — everything testable lives in the world.
- **Frame discipline:** every integration reads the delta through
  `frame_delta`, clamped to `MAX_FRAME_DELTA_SECONDS` (0.05 s), and
  the movement math itself (`player_step`, `bounce_axis`) is pure
  functions, so the systems are thin adapters over tested math.
- **Headless surface:** the same `GamePlugin` runs under
  `MinimalPlugins` in tests — real schedules, no window, no
  renderer. The windowed run and the headless run share every
  system; only the plugin group differs.
- **Feature surface:** the payload compiles only Bevy's 2D stack
  (`default_app` + `default_platform` + `2d_bevy_render`); the
  diagram's engine nodes are exactly those plugin groups.
