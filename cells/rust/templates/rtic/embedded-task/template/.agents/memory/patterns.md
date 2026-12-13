# Patterns

Conventions, recipes, gotchas for this repo.

- **The core decides, the tasks move data:** every domain rule
  (validation, bounds, ordering) lives in the core and returns its
  typed error; tasks only lock the shared store, call the core,
  and report.
- **Locks are short and synchronous:** `.lock()` closures never
  `.await` and never spawn; spawning happens after the closure
  returns (SRP LIFO discipline).
- **Tested path = shipped path:** the surface lib's produce/consume
  helpers are exactly what the tasks call, so the host tests cover
  the app's logic; the QEMU run covers the wiring.
