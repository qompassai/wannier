# sveltekit — JavaScript × SvelteKit full-stack template

A wannier cell that renders a SvelteKit + TypeScript "items
browser": a server load (`src/routes/+page.server.ts`) fetches
items through the typed client (`src/lib/server/api.ts`) from a Python API tier,
and `src/routes/+page.svelte` renders them. The kit server is a
BFF tier in front of the Python API (plain Django sketch in
`pairing/server.py` in the payload) and is served in production
by the Node adapter (`node build`).

## Decision tree

- **Use when:** the app wants server-side rendering / universal
  loads with a Node server of its own — SEO-sensitive pages,
  server-side data loading that keeps a backend API off the
  public internet, or presentation-tier endpoints in the kit
  server itself.
- **Use instead:** a client-only SPA → the Svelte / Vue / React
  cells; a statically exported site → the kit static adapter is
  a different cell's shape, not this one; the Python tier owning
  the pages with only an interactive island → the pairing doc's
  BFF boundary notes say when kit is too much.

## Pins

| Package | Version |
| --- | --- |
| @sveltejs/kit | 3.5.3 |
| svelte | 5.61.1 |
| @sveltejs/adapter-node | 6.0.7 |
| @sveltejs/vite-plugin-svelte | 7.3.3 |
| vite | 8.4.4 |
| typescript | 6.0.3 |
| svelte-check | 4.8.1 |
| vitest | 5.1.2 |
| @biomejs/biome | 2.6.11 |

Runtime: Node.js >=22 <23; package manager `pnpm@12.29.0`
(`packageManager` pin + shipped `pnpm-lock.yaml`). LSP of record:
ts_ls plus svelte_ls (the Svelte language server, carried in
Diver's live config alongside ts_ls).

- **Questions:** `project_name`, `project_description`, `account`
  (qompassai | ntranch).
- **Gates:** wannier copy (defaults + named render) and verify;
  `pnpm install --frozen-lockfile` in both renders; `pnpm build`
  (`svelte-kit sync` + `svelte-check` + `vite build`);
  `pnpm test` (Vitest, fetch mocked); `pnpm lint`
  (`biome check .`); scip-typescript index over the default
  render.
- **Licence:** payload code Apache-2.0; SvelteKit and Svelte
  are MIT (evidence: `docs/FRAMEWORK-CHOICE.md`).

Framework-choice note: `docs/FRAMEWORK-CHOICE.md`. Pairing
contract: `docs/PAIRING.md`.
