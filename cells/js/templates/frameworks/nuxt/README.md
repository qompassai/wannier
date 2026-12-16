# nuxt — JavaScript × Nuxt meta-framework template

A wannier cell that renders a Nuxt 4 + Vue 3 + TypeScript
full-stack app: an "items browser" whose index page
(`app/pages/index.vue`) server-renders items fetched from
`GET /api/items` and validated by the pure parser in
`app/utils/items.ts`. The Python pairing is a Flask sketch
(`pairing/server.py` in the payload) serving that endpoint; in
dev, Nitro's dev proxy forwards `/api` to it, and in production
the built Nitro server fronts it as a BFF.

## Decision tree

- **Use when:** the app wants Vue with server rendering, file-based
  routing, and a Node server tier (Nitro) in front of the Python
  API — SSR/SSG, server routes for presentation-shaped duties,
  and one origin in production.
- **Use instead:** a purely client-rendered Vue SPA → the Vue
  cell; a React meta-framework app → the Next.js cell; a
  no-build progressive-enhancement page → the htmx or Alpine
  cells; a compiled-to-JS component app → the Svelte cell.

## Pins

| Package | Version |
| --- | --- |
| nuxt | 4.7.1 |
| vue (resolved by Nuxt, range ^3.5.46) | 3.5.47 |
| typescript | 6.0.3 |
| vue-tsc | 3.4.2 |
| vitest | 5.1.2 |
| @biomejs/biome | 2.6.11 |

Runtime: Node.js >=22 <23; package manager `pnpm@12.29.0`
(`packageManager` pin + shipped `pnpm-lock.yaml`). LSP of record:
ts_ls plus vue_ls (the Vue language server, carried in Diver's
live config alongside ts_ls).

- **Questions:** `project_name`, `project_description`, `account`
  (qompassai | ntranch).
- **Gates:** wannier copy (defaults + named render) and verify;
  `pnpm install --frozen-lockfile` in both renders; `pnpm build`
  (`nuxt build`); `pnpm typecheck` (`nuxt typecheck`);
  `pnpm test` (Vitest, the `parseItems` behaviour suite);
  `pnpm lint` (`biome check .`); scip-typescript index over the
  default render.
- **Licence:** payload code Apache-2.0; Nuxt and Vue are MIT
  (evidence: `docs/FRAMEWORK-CHOICE.md`).

Framework-choice note: `docs/FRAMEWORK-CHOICE.md`. Pairing
contract: `docs/PAIRING.md`.
