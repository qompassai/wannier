# Patterns

Conventions, recipes, gotchas for this repo.

- **The core decides, the surface translates:** every domain rule
  (validation, bounds, duplicates) lives in the core and returns its
  typed error; the surface only mirrors types and translates results
  across the boundary.
- **Mirrors are exhaustive:** Record/Error mirrors are translated
  with exhaustive `From` impls, so a core variant added without a
  mirror is a compile error, not a silent narrowing of the foreign
  API.
- **The binding is a checked artefact:** after any exported-API
  change, regenerate `bindings/python/` from the built cdylib
  (library mode) and grep it for the exported names before commit.
