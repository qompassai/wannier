# Bevy — Rust

- **Verdict:** CURRENT (2026-12-09)
- **What it is:** A data-driven game engine written in Rust, built
  on an entity-component-system (ECS) architecture: components are
  data, systems are functions over queries, plugins are the unit
  of composition. It ships no bundled editor; games are code-first
  native binaries (desktop first, with mobile/Wasm routes).
- **Use-case fit:** The right tool for estate games whose centre
  is a simulated world in Rust — the shipping precedent is
  light-show, which publishes through the Play / F-Droid /
  Windows routes. Not the right tool for a game surface inside a
  web page (use the Three.js cell), for editor-authored content
  pipelines (engine-class tools), or for UI-heavy 2D with little
  simulation (use the Slint cells).
- **Wannier cell:** `cells/rust/templates/bevy/game` in
  qompassai/wannier — a minimal-but-real 2D game (windowed scene,
  keyboard-steered player, bouncing orb), Bevy pinned `=0.20.1`
  with the feature surface trimmed to the 2D stack, a committed
  lockfile, gated snippets, and a headless ECS smoke (no window
  claimed). The cell's own docs pack lives with the cell; this
  entry cross-links it and does not copy it.
- **Guides in this directory:** the learning/migration guides
  below predate the cell and remain the study track.

## Maintenance evidence (checked 2026-12-09)

- Latest release: 0.20.1, published 2026-10-28 — the crates.io
  API (`max_stable_version` 0.20.1, created 2026-10-28T22:25:23Z)
  and the GitHub release `v0.20.1` (2026-10-28T22:05:06Z) agree.
  Passes the 12-month release-recency check. MSRV for 0.20.1 is
  Rust 1.97.1 (crates.io version record).
- Default-branch activity: commit `89f4851647` on 2026-12-10
  (UTC), repository API queried 2026-12-09 — passes the 6-month
  activity check.
- Death flags: none found — repository not archived, no
  deprecated / EOL / unmaintained notice in the repo or docs
  (2026-12-09).
- Governance: stewarded by the Bevy Foundation with an active
  maintainer/contributor community —
  https://github.com/bevyengine/bevy/graphs/contributors
- Licence: MIT OR Apache-2.0 (crates.io / repository record).

## Guides

| Guide | Targets | Status |
|---|---|---|
| [bevy-0.19-competency-guide.md](./bevy-0.19-competency-guide.md) | Bevy 0.19, Rust stable, Arch Linux | Stable track. A competency-based course: Rust fundamentals → Bevy ECS → example archaeology → Breakout-style capstone. Advance by passing each phase's gate, not by time spent. |
| [bevy-0.20-rc2-migration.md](./bevy-0.20-rc2-migration.md) | Bevy 0.20.0-rc.2 | **Pre-release snapshot.** Impact map, subsystem-by-subsystem migration notes (BSN, ECS, WESL shaders, sprites, UI/text, pointer input, rendering, assets), and a migration workflow. Verify every item against the final 0.20 release notes before upgrading production code. Note (2026-12-09): 0.20 final has shipped (0.20.1, above) and the wannier cell pins it; the guide's RC2 notes are a migration input, not the pin of record. |

## Recommended path

1. Work the 0.19 competency guide as the stable track.
2. Tag the capstone baseline before touching 0.20.
3. Use the RC2 migration guide as a post-capstone lab on a
   separate branch — do not merge into the main line until the
   migration notes are re-verified against the 0.20 final
   release notes.
4. For a new game, render the wannier cell
   (`cells/rust/templates/bevy/game`) instead of starting from a
   blank crate.

## Links

- Official documentation / learn hub: https://bevy.org/learn/
- Reference / API: https://docs.rs/bevy/0.20.1/bevy/
- Repository: https://github.com/bevyengine/bevy
- Changelog / releases: https://github.com/bevyengine/bevy/releases
- Community / support: https://bevyengine.org/community/

## License

All guides in this directory are Apache-2.0, like the rest of
this repository. See the [LICENSE](../../LICENSE).
