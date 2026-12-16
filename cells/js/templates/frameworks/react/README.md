# react — JavaScript × React template

A wannier cell that renders the estate's default React frontend: a
Vite 8 + React 19 + TypeScript items browser — `src/api.ts` is a
typed client for `GET /api/items` (`{id, name, detail}[]`),
`src/App.tsx` renders the loading state then the fetched list, and
`src/App.test.tsx` proves the behaviour under Vitest + Testing
Library with a mocked `fetch`. `pairing/server.py` is the FastAPI
sketch that serves the same payload shape (see `docs/PAIRING.md`).

## Decision tree

- **Use when:** the frontend is a browser SPA with rich client-side
  interaction, its data comes from a JSON API (estate Python tier by
  default), and the team works TypeScript-first.
- **Use instead:** Vue / Svelte cells for the same SPA shape under
  those frameworks' reactivity models; the Next / Nuxt cells when
  SSR/SSG or file-based routing is a requirement, not an accessory;
  htmx/Alpine when the page is server-rendered and interactivity is
  local; Angular when a batteries-included enterprise framework is
  mandated.

## Pins (exact, no ranges)

| Package | Version |
| --- | --- |
| react | 19.3.1 |
| react-dom | 19.3.1 |
| vite | 8.4.4 |
| @vitejs/plugin-react | 6.3.1 |
| typescript | 7.0.2 |
| vitest | 5.1.2 |
| @biomejs/biome | 2.6.11 |
| @testing-library/react | 16.3.3 |
| @testing-library/dom | 10.4.2 |
| jsdom | 31.3.0 |
| @types/react | 19.3.4 |
| @types/react-dom | 19.3.0 |

Runtime: Node.js 22 LTS (`engines: >=22 <23`), pnpm 12.29.0
(`packageManager` pin). TS posture: `strict`,
`noUncheckedIndexedAccess`, `noImplicitOverride`,
`moduleResolution: "bundler"`. Lint/format: Biome (`pnpm lint` =
`biome check .`), 2-space indent, single quotes, semicolons always.

## Gates

- `wannier copy` renders with `--defaults` and with
  `account=ntranch` + `project_name=gate-probe`; `wannier verify`
  passes on both renders.
- In the default render: `pnpm install --frozen-lockfile`,
  `pnpm build`, `pnpm test`, `pnpm lint` all pass; in the named
  render `pnpm install --frozen-lockfile` passes (the lockfile
  survives re-render under a different project name).
- scip-typescript indexes the default render with no errors.

## Licence

Payload code Apache-2.0; React is MIT (see
`docs/FRAMEWORK-CHOICE.md` for the evidence).

Framework-choice note: `docs/FRAMEWORK-CHOICE.md`. Pairing contract:
`docs/PAIRING.md`.
