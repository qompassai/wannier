# nextjs — JavaScript × Next.js template

A wannier cell that renders the estate's Next.js frontend: a
Next 16.5.2 App Router + React 19 + TypeScript items browser —
`app/page.tsx` is an async Server Component that fetches through
`src/lib/api.ts` (typed `GET /api/items` → `{id, name, detail}[]`,
`cache: 'no-store'`), `app/error.tsx` is the error boundary, and
`next.config.ts` rewrites `/api/:path*` to the Python tier on
`127.0.0.1:8000`. `src/lib/api.test.ts` proves the client under
Vitest with a mocked `fetch`. `pairing/server.py` is the Django
Ninja sketch that serves the same payload shape (see
`docs/PAIRING.md`).

## Decision tree

- **Use when:** the frontend needs server rendering (SSR/SSG),
  file-based App Router routing, or a same-origin BFF in front of
  the estate Python API tier, and the team works TypeScript-first.
- **Use instead:** the React cell for a pure client SPA with no
  server component; the Nuxt cell for the same SSR shape in the
  Vue ecosystem; htmx/Alpine when the page is server-rendered by
  Python and interactivity is local; SvelteKit for the Svelte
  ecosystem's SSR shape.

## Pins (exact, no ranges)

| Package | Version |
| --- | --- |
| next | 16.5.2 |
| react | 19.3.1 |
| react-dom | 19.3.1 |
| typescript | 7.0.2 |
| vitest | 5.1.2 |
| @biomejs/biome | 2.6.11 |
| @testing-library/react | 16.3.3 |
| @testing-library/dom | 10.4.2 |
| jsdom | 31.3.0 |
| @types/node | 22.20.8 |
| @types/react | 19.3.4 |
| @types/react-dom | 19.3.0 |

Runtime: Node.js 22 LTS (`engines: >=22 <23`), pnpm 12.29.0
(`packageManager` pin). TS posture: `strict`,
`noUncheckedIndexedAccess`, `noImplicitOverride`,
`moduleResolution: "bundler"`, plus the values Next 16 mandates
(see `docs/FRAMEWORK-CHOICE.md`). Lint/format: Biome
(`pnpm lint` = `biome check .`), 2-space indent, single quotes,
semicolons always. The shipped `pnpm-workspace.yaml` carries the
`minimumReleaseAgeExclude` list pnpm 12 requires for the
freshly-published next 16.5.2 packages (see
`docs/FRAMEWORK-CHOICE.md`).

## Gates

- `wannier copy` renders with `--defaults` and with
  `account=ntranch` + `project_name=gate-probe`; `wannier verify`
  passes on both renders.
- In the default render: `pnpm install --frozen-lockfile`,
  `pnpm build` (`next build`, including its TypeScript check),
  `pnpm test`, `pnpm lint` all pass; in the named render
  `pnpm install --frozen-lockfile` passes (the lockfile survives
  re-render under a different project name).
- scip-typescript indexes the default render with no errors.

## Licence

Payload code Apache-2.0; Next.js is MIT (see
`docs/FRAMEWORK-CHOICE.md` for the evidence).

Framework-choice note: `docs/FRAMEWORK-CHOICE.md`. Pairing contract:
`docs/PAIRING.md`.
