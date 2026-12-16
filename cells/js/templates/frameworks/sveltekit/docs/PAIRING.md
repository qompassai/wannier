# Pairing — SvelteKit BFF × Django (Python) API

Class (a) + (d) pairing: SvelteKit's server is a BFF
(backend-for-frontend) tier in front of a separately served
Python API. The Python sketch is plain Django
(`pairing/server.py` in the payload — `JsonResponse` views +
`urls`, deliberately NOT DRF; the Angular cell owns the DRF
sketch), headed as a sketch: documentation-grade code, not a
second app.

## Contract

- **Endpoint:** `GET /api/items` on the Python API.
- **Response:** `200 application/json`, a JSON array of items:
  `{ "id": number, "name": string, "detail": string }[]`
- **Consumer:** `src/lib/server/api.ts` (`fetchItems(fetch)`)
  requests `{API_BASE}/api/items`, throws on a non-2xx status,
  and returns the array typed as `Item[]`;
  `src/routes/+page.server.ts` (server load) calls it with
  the load event's `fetch`; `src/routes/+page.svelte` renders the
  items or the load's error as an alert.

## Topology — the BFF contract

- The **Python API is the system of record** and is not
  exposed on the public internet: it binds loopback (or a
  private network) and only the kit server calls it.
- **Server loads** (the initial render, and every
  client-side navigation, which re-runs the load on the
  kit server) call the Python API directly:
  `src/lib/server/api.ts` reads `API_BASE` from
  `$app/env/private` — a server-only env module, so the
  value never reaches the browser bundle — defaulting to
  `http://127.0.0.1:8000`.
- **Browser calls go to kit's own origin.** The load is a
  server load, so it never runs in the browser at all;
  anything a page needs from the browser goes through a kit
  endpoint (`src/routes/api/.../+server.ts`), never directly
  to the Python API. No CORS configuration ships in this
  cell: no cross-origin traffic exists in the topology.

## The (d) boundary

Kit endpoints may absorb **presentation-tier duties** —
response shaping for one screen, aggregation of two API
calls into one page payload, session-cookie handling for the
browser. They may not absorb the system of record: domain
rules, persistence, and the canonical `/api/items` payload
stay in the Python tier. If a kit endpoint starts owning
data, it has crossed the boundary and the work belongs in
Django.

## Configuration

- `API_BASE` — base URL of the Python API, read server-side
  from `$app/env/private`. Default
  `http://127.0.0.1:8000`. Set it in the kit server's
  environment (e.g. `API_BASE=http://127.0.0.1:8000 node
  build`); it is not a `PUBLIC_` variable and must never be
  renamed into one.
- Kit server: `HOST` / `PORT` for the adapter-node listener
  (defaults `0.0.0.0` / `3000`).
