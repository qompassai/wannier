# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.0] - 2026-12-13

### Added

- ratatui TUI app: framework-free bounded item-store core crate and
  ratatui surface crate (`TuiApp` holding the core store, rendered
  as a list + status-bar widget tree, validated add interaction,
  headless tests through the `TestBackend`), rendered from the
  wannier ratatui/tui-app cell.
