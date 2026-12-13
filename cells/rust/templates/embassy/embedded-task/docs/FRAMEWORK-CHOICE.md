# Framework choice — Embassy for the embedded task

Why this cell is Embassy, and when to pick it.

- **Async/await on bare metal, no heap.** embassy-executor 0.10.0
  (programme census: `~/workspace/rust-framework-templates-20261212/CENSUS.md`
  row 24 — crates.io `"max_stable_version": "0.10.0"`, stable
  release dated 2026-03-20) is an executor designed for embedded
  usage: tasks are statically allocated, there are no
  fixed-capacity data structures to tune, the timer queue is
  integrated, and a wake polls only the woken task.
- **Host-testable by construction.** The executor's documented
  std platform (`platform-std` + `executor-thread`) runs the real
  executor on std threads, so the estate's headless gate exercises
  the actual tasks with no embedded target and no simulated
  hardware. An embedded deployment swaps exactly the platform
  feature (its HAL's) and keeps the tasks and the core.
- **The crate set is pinned as a set.** Census row 24 names
  embassy-executor as the crate of record for this multi-crate
  framework; the companions are pinned from their own crates.io
  records: embassy-sync 0.9.0 (the `Mutex`/`Signal` statics) and
  embassy-time 0.5.2 (the `Timer`, std driver on the host), both
  released 2026-12-07, both MIT OR Apache-2.0. The host link also
  needs a critical-section implementation:
  critical-section 1.2.0 with its `std` feature.
- **Licence.** MIT OR Apache-2.0 (census row 24) — the estate
  relies on the Apache-2.0 option; estate payload code is
  Apache-2.0.
- **Version traps of record.** 0.10.0 has no `arch-*` feature
  (the host route is `platform-std`); the `#[task]` call returns
  `Result<SpawnToken, SpawnError>` and `Spawner::spawn` returns
  `()`; a `#[task]`'s default pool size is 1, so one process runs
  one executor test.
- **Not this cell:** an interrupt-driven single-shot firmware
  loop with no task model (a raw HAL binary); an RTOS-threaded
  design (RTIC's cell); a desktop or web app (the egui / Leptos
  cells); an HTTP service (the Axum/Warp cells).
