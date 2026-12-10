# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.0] - 2026-12-10

### Added

- Ratatui status board: header with spinner, state-driven item
  list (j/k navigation, space toggles done), progress gauge
  (+/- in named steps), details pane, key-hint footer.
- Pure state machine in the library with named bounds
  (`MAX_ITEMS`, `PROGRESS_STEP`, `PROGRESS_MAX`), clamped
  selection, and whole refusal of oversize boards.
- Headless render smoke (`tests/smoke.rs`) asserting the drawn
  screen against ratatui's `TestBackend`, including tiny-size
  geometry cases.
