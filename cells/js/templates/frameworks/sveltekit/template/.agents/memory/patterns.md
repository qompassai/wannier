# Patterns

Conventions, recipes, gotchas for this repo.

- **Typed client only:** pages never call the Python API
  directly — all API access goes through `src/lib/server/api.ts`,
  whose types are the contract with the Python tier.
- **Load, don't fetch in components:** data arrives via the
  server load in `src/routes/+page.server.ts`; the page renders
  `data.items` or the `role="alert"` error, never both.
- **Server-only env:** `API_BASE` is read from
  `$app/env/private` in `src/lib/server/api.ts` (declared in `src/env.ts`); never import a
  private env module from a `.svelte` component.
- **Type-check is the build:** `pnpm build` runs
  `svelte-check` first — a red type-check is a red build.
