# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.0] - 2026-12-13

### Added

- RTIC embedded app: framework-free bounded item-store core crate
  and RTIC surface crate (the `#[rtic::app]` application for the
  lm3s6965 device class; producer/consumer tasks sharing the core
  store under `.lock()`; host tests for the core and the task
  logic; target build + QEMU run gates), rendered from the
  wannier rtic/embedded-task cell.
