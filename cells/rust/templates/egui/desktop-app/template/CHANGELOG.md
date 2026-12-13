# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.0] - 2026-12-13

### Added

- egui desktop app: framework-free bounded item-store core crate and
  egui surface crate (`DesktopApp` implementing `eframe::App`,
  central panel presenting the store's items, validated add
  interaction, headless tests through `Context::run_ui`), rendered
  from the wannier egui/desktop-app cell.
