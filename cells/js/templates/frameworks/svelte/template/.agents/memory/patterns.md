# Patterns

Conventions, recipes, gotchas for this repo.

- **Typed client only:** components never call `fetch` directly —
  all API access goes through `src/api.ts`, whose types are the
  contract with the Python tier (`docs` pairing note in the cell).
- **Runes idiom:** component state lives in `$state`; loading is
  kicked off in `$effect` with a cancellation flag; the template
  renders items or the `role="alert"` error, never both.
- **Type-check is the build:** `pnpm build` runs `svelte-check`
  first — a red type-check is a red build.
