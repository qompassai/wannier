# rtic/embedded-task — Rust × RTIC embedded-task template

A wannier cell that renders the estate's RTIC embedded app: a Cargo
workspace in the core/surface shape — `rtic-embedded-task-core`, a
framework-free, `#![no_std]` validated, bounded item store, and
`rtic-embedded-task-surface`, the only crate that depends on RTIC
(`rtic = "=2.4.0"`, `thumbv7-backend`).

- **Use-case:** `embedded-task` — an `#[rtic::app]` application for
  the RTIC book's `lm3s6965` device class (Cortex-M3,
  `thumbv7m-none-eabi`) whose producer/consumer software tasks
  share the core store as an RTIC resource under the documented
  `.lock()` pattern.
- **Questions:** `project_name`, `project_description`, `account`
  (qompassai | ntranch).
- **Gates:** the core crate builds and tests on the host
  (`cargo test --locked`); the surface builds for the embedded
  target (`cargo build --locked --target thumbv7m-none-eabi`); the
  built ELF runs under QEMU (the book's documented route) and
  exits successfully via semihosting; the core crate's manifest
  names no dependency (grep gate). The payload is the ardor
  scaffold `ardor/scaffolds/rtic-embedded-task/` rendered as a
  template — the scaffold is the proven tree, this cell is its
  renderable form.
- **Licence:** payload code Apache-2.0; RTIC is MIT OR Apache-2.0
  (census of record: CENSUS.md row 25) — see
  `docs/FRAMEWORK-CHOICE.md`.

Framework-choice note: `docs/FRAMEWORK-CHOICE.md`.
