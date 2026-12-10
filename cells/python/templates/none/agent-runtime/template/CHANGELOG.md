# Changelog

All notable changes to this project are documented here.
The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to Semantic Versioning.

## [Unreleased]

## [0.1.0] - 2026-12-09

### Added

- Bounded planner -> coder -> reviewer loop (`agent_runtime.loop`)
  over a shared safe runtime, in the shape of phlow's legacy Python
  runtime (flow).
- `ModelBackend` protocol with a deterministic, network-free
  `FakeBackend`, so the loop runs end-to-end in tests.
- `SafeRuntime`: operator-approved check allowlist (argv arrays,
  `shell=False`, timeout, bounded output) and a bounded in-memory
  artifact store.
- CLI (`python -m agent_runtime "<task>"`) and a PEP 723
  single-file smoke script (`scripts/smoke.py`).
- pytest suite split validation/adversarial; ruff at strict
  settings; Nix flake as the environment of record.
