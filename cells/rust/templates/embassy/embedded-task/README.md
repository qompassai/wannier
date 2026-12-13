# embassy/embedded-task — Rust × Embassy embedded-task template

A wannier cell that renders the estate's Embassy embedded-task app:
a Cargo workspace in the core/surface shape —
`embassy-embedded-task-core`, a framework-free validated, bounded
in-memory item store, and `embassy-embedded-task-surface`, the only
crate that depends on Embassy (`embassy-executor = "=0.10.0"` with
the host features `platform-std` + `executor-thread`, companion
pins `embassy-sync = "=0.9.0"` and `embassy-time = "=0.5.2"`).

- **Use-case:** `embedded-task` — a producer `#[task]` adds seed
  items to a shared store (paced by `embassy-time`, behind an
  embassy-sync `Mutex`) and signals readiness (`Signal`); a
  consumer `#[task]` waits, snapshots the store, and delivers a
  `Report` out of the executor over an mpsc sender passed as a
  task argument.
- **Questions:** `project_name`, `project_description`, `account`
  (qompassai | ntranch).
- **Gates:** the rendered workspace builds and tests headlessly
  (`cargo build --locked` + `cargo test --locked`); the surface
  test runs the real executor on its std platform (leaked
  `Executor` on a std thread) and asserts on the consumer's
  report — no embedded target, no simulated hardware; the core
  crate's manifest names no framework dependency (grep gate). The
  payload is the ardor scaffold
  `ardor/scaffolds/embassy-embedded-task/` rendered as a template —
  the scaffold is the proven tree, this cell is its renderable form.
- **Licence:** payload code Apache-2.0; Embassy is MIT OR
  Apache-2.0 (census of record: CENSUS.md row 24) — see
  `docs/FRAMEWORK-CHOICE.md`.

Framework-choice note: `docs/FRAMEWORK-CHOICE.md`.
