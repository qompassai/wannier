# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.0] - 2026-12-13

### Added

- clap CLI tool: framework-free bounded item-store core crate and
  clap surface crate (`Cli` deriving `Parser`, `list` / `add`
  subcommands delegating to the core, headless tests through
  `try_parse_from` + `debug_assert()`), rendered from the wannier
  clap/cli-tool cell.
