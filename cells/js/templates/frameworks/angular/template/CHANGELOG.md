# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.0] - 2026-12-15

### Added

- Angular 22 + TypeScript items browser: standalone root component
  rendering `GET /api/items`, injectable `ItemsService` with a
  validating payload mapper, unit tests through the
  `@angular/build:unit-test` builder (Vitest +
  `HttpTestingController`), and the Django REST framework pairing
  sketch (`pairing/server.py`), rendered from the wannier angular
  cell.
