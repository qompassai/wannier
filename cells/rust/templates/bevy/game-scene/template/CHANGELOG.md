# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.0] - 2026-12-13

### Added

- Bevy game scene: framework-free bounded item-store core crate and
  Bevy surface crate (`GameScenePlugin`, `StoreResource`, sync system
  spawning one entity per validated item, headless tests through
  `MinimalPlugins` and counted `App::update()` calls), rendered
  from the wannier bevy/game-scene cell.
