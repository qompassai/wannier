# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.0] - 2026-12-13

### Added

- Iced desktop app: framework-free bounded item-store core crate and
  Iced surface crate (application state, Message enum, and the
  new/update/view triplet over the store; headless tests driving
  `update` directly and through the `iced_test` Simulator), rendered
  from the wannier iced/desktop-app cell.
