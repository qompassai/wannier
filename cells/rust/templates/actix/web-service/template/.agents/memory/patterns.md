# Patterns

Conventions, recipes, gotchas for this repo.

- **Handlers are adapters:** extract, call the core, map the result.
  Domain rules never live in a handler.
- **One error mapping:** every core error variant gets its HTTP
  status in the single `ResponseError` impl on the surface-owned
  `ApiError` newtype; response bodies carry curated text only.
- **Lock, copy, drop:** the store mutex guard is never held across an
  await point.
