# Changelog

All notable changes to this project are documented here.
The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.0] - 2026-12-09

### Added

- Initial render from the wannier `contract` gRPC + Buf template:
  the `example.core.v1` contract package (one service, four
  messages, reserved-field discipline documented in
  `proto/README.md`), Buf lint/build/breaking configuration,
  pinned Go code generation, a bufconn-tested server implementation,
  and the `contractcheck` smoke.
