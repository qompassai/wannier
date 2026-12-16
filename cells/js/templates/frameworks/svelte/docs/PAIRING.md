# Pairing — Svelte frontend × FastAPI (Python) API

Class (a) pairing: a separately served Python API tier. The
sketch is FastAPI: `pairing/server.py` in the payload, headed
as a sketch — documentation-grade code, not a second app.

## Contract

- **Endpoint:** `GET /api/items`
- **Response:** `200 application/json`, a JSON array of items:
  `{ "id": number, "name": string, "detail": string }[]`
- **Consumer:** `src/api.ts` (`fetchItems(): Promise<Item[]>`)
  fetches exactly that shape and throws on a non-2xx status;
  `src/App.svelte` renders the array and shows the error path
  as an alert.

## Dev topology

Two processes on loopback:

- Vite dev server (`pnpm dev`) serves the app.
- FastAPI sketch on `http://127.0.0.1:8000` serves
  `/api/items` (`uvicorn pairing.server:app --port 8000`).
- `vite.config.ts` proxies `/api` → `http://127.0.0.1:8000`,
  so the browser only ever talks to the Vite origin — no CORS
  in dev.

## Production topology

- `pnpm build` emits static assets to `dist/`.
- The Python tier (or a static host in front of it) serves the
  built assets and answers `/api` on the **same origin**. The
  client uses the relative path `/api/items`, so no origin is
  baked into the bundle.
- **CORS:** same-origin needs none. Only the cross-origin
  variant (assets and API on different origins) needs
  FastAPI's `CORSMiddleware` on the API tier, with an explicit
  origin allowlist — never a wildcard on a credentialed route.
  The sketch ships without it on purpose: same-origin is the
  default topology.

## The SvelteKit sibling

This cell is a client-rendered SPA: Vite owns the build and a
static `dist/` is the whole deployable frontend. When the
frontend grows routing, server-side rendering, form actions,
or per-route data loading, that is no longer this cell's
shape — the step-up is the **sveltekit** cell (SvelteKit on
the same Svelte 5 + TypeScript pins), not a hand-rolled router
bolted onto the SPA.
