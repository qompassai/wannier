# Pairing — Nuxt frontend × Flask (Python) API

Class (a) + (d) pairing: a separately served Python API tier
(class (a)) fronted by Nuxt's own server tier, Nitro, which may
absorb presentation-shaped duties (class (d)) while Python
stays the system of record. Flask is the sketch
(`pairing/server.py` in the payload), headed as a sketch —
documentation-grade code, not a second app.

## Contract

- **Endpoint:** `GET /api/items`
- **Response:** `200 application/json`, a JSON array of items:
  `{ "id": number, "name": string, "detail": string }[]`
- **Consumer:** `app/pages/index.vue` fetches the endpoint with
  `useFetch` against `runtimeConfig.apiBase` and passes the
  unknown payload through `parseItems` (`app/utils/items.ts`),
  which validates every entry against the `Item` type in
  `types/items.ts`, drops malformed entries, and drops extra
  fields. The page renders the typed array and shows the error
  path as an alert. The payload type is the contract: change it
  together with `pairing/server.py`.

## Dev topology

Two processes on loopback:

- Nuxt dev server (`pnpm dev`) serves and renders the app.
- Flask sketch on `http://127.0.0.1:8000` serves `/api/items`.
- `nuxt.config.ts` sets `nitro.devProxy` for `/api` →
  `http://127.0.0.1:8000`, so browser-side requests to `/api`
  reach the Python tier through the Nuxt origin — no CORS in
  dev. Server-side rendering fetches go directly to
  `runtimeConfig.apiBase` (default `http://127.0.0.1:8000`).

## Production topology

- `pnpm build` emits the Nitro server to `.output/`; run it
  with `node .output/server/index.mjs`. The Nitro server is
  the **BFF**: the browser only ever talks to the Nuxt origin,
  and Nitro reaches the Python tier server-to-server via
  `runtimeConfig.apiBase` (set per deployment with the
  `NUXT_API_BASE` environment variable). No origin is baked
  into the client bundle, and no CORS configuration is needed.
- **Static variant:** `nuxt generate` prerenders the pages to
  static assets; serve them same-origin with `/api` answered by
  the Python tier (or a static host in front of it), so the
  relative `/api/items` path still resolves. Choose it when no
  per-request rendering is needed; choose the Nitro server when
  SSR freshness or server routes matter.

## The (d) boundary — what Nitro may and may not absorb

Nitro server routes (`server/api/`) may absorb
**presentation-shaped** duties only: aggregating several Python
endpoints into one page-shaped response, reshaping payloads for
a specific view, and caching Python responses at the edge. The
Python tier stays the **system of record**: data ownership,
persistence, validation of record, and business rules never
move into Nitro. If a Nitro route would need to become the
authority for a fact, the endpoint belongs in Python instead.

## CORS posture

None in either shipped topology: dev goes through the Nitro
dev proxy, production is same-origin from the browser's point
of view (BFF) or literally same-origin (static variant). Only
a cross-origin deployment (Nuxt and Python on different public
origins, browser calling Python directly) would need
`flask-cors` on the Python tier with an explicit origin
allowlist — never a wildcard on a credentialed route — and that
topology is not this cell's shape.
