# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.0] - 2026-12-13

### Added

- Embassy embedded-task app: framework-free bounded item-store core
  crate and Embassy surface crate (executor bootstrap, `#[task]`
  producer/consumer pair over embassy-sync statics, host test
  running the real executor on the std platform), rendered from
  the wannier embassy/embedded-task cell.
