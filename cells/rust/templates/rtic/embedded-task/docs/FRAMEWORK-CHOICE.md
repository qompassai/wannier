# Framework choice — RTIC for the embedded task

Why this cell is RTIC, and when to pick it.

- **Hardware-accelerated real-time concurrency.** RTIC 2.4.0
  (programme census:
  `~/workspace/rust-framework-templates-20261212/CENSUS.md` row 25 —
  crates.io `"max_stable_version": "2.4.0"`, licence
  `"MIT OR Apache-2.0"`) is a hardware-accelerated RTOS: the
  Cortex-M NVIC performs scheduling, and Stack Resource Policy
  analysis at compile time guarantees race-free resource access
  and deadlock-free execution on a single shared stack.
- **The book's device class, QEMU-testable.** The template targets
  the RTIC book's own example device, the `lm3s6965` PAC
  (`=0.2.0`, MIT OR Apache-2.0), Cortex-M3 /
  `thumbv7m-none-eabi` — so the documented headless route (build
  for the target, run under `qemu-system-arm` on the lm3s6965evb
  machine, exit via semihosting) needs no hardware.
- **Licence.** MIT OR Apache-2.0 (census row 25) — estate payload
  code is Apache-2.0.
- **Feature discipline.** `rtic` enables none of its 8 features by
  default; the surface selects exactly one backend,
  `thumbv7-backend`, target-gated so host builds never pull it.
- **Not this cell:** a host async runtime or web service (the
  Axum/Actix cells); an Embassy async embedded app (the Embassy
  cell); a GUI shell (the Slint/Iced cells).
