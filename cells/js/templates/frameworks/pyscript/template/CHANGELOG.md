# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.0] - 2026-12-15

### Added

- Items browser whose frontend is Python: `index.html` loading the
  vendored PyScript core, `main.py` (in-browser Python fetching
  `/api/items` and rendering the list), `pyscript.toml` (pinned
  Pyodide interpreter), the vendored `@pyscript/core` 0.7.31 dist at
  `assets/pyscript/`, Vitest + jsdom wiring tests, a CPython unit
  test of `main.py`'s payload mapping, and the Django pairing sketch
  (`pairing/server.py`).
