# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.0] - 2026-12-09

### Added

- Islands-mode Leptos site: two prerendered routes (`/`, `/about`),
  one `#[island]` counter on the home page, the split
  `[profile.wasm-release]`, the CSP-hash discipline in
  `src/main.rs`, and the 250,000-byte WASM budget gate
  (`scripts/check-wasm-budget.sh`).
