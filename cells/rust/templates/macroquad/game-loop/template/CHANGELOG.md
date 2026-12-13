# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.0] - 2026-12-13

### Added

- macroquad game loop: framework-free bounded sprite-store core
  crate (spawn/step/cull with typed errors) and macroquad surface
  crate (`GameApp` with the factored `step_frame` transition,
  `window_conf`, the `#[macroquad::main]` loop, headless step
  tests), rendered from the wannier macroquad/game-loop cell.
