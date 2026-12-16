# Pairing — Next.js frontend × Python API tier (Django Ninja)

The contract between the rendered Next.js app and its Python
pairing sketch (`template/pairing/server.py`, a Django Ninja
sketch — documentation-grade code, not a second app). This is
pairing class (a) — a JS frontend over a Python API — with the
class (d) boundary noted below.

## Payload schema

`GET /api/items` → `200 application/json`, a JSON array of items:

```json
[
  { "id": 1, "name": "Alpha", "detail": "First seeded item" }
]
```

- `id`: integer, unique, stable for the item's lifetime.
- `name`: string, display name.
- `detail`: string, one-line description.

`template/src/lib/api.ts` is the typed client for exactly this
shape (`Item` interface + a runtime shape check before the data
reaches the UI); the sketch's `ItemOut` Ninja schema returns the
same shape from an in-memory seed list. A real service replaces
the seed with its store without changing the schema.

## Topology contract

- **Dev:** the Next dev server serves the app; Django runs on
  `http://127.0.0.1:8000`. `next.config.ts` `rewrites()` maps
  `/api/:path*` → `http://127.0.0.1:8000/api/:path*`, so any
  browser-side call to `/api/...` is same-origin — no CORS.
  The Server Component's fetch goes through `src/lib/api.ts`
  directly to the API base (`API_BASE` env, default
  `http://127.0.0.1:8000` — the rewrite origin) with
  `cache: 'no-store'`, so the list is always fresh and the page
  renders dynamically; a failed fetch throws into
  `app/error.tsx`, the App Router error boundary.
- **Production (the topology the example implements):** the
  Next server (`next start`) is the BFF in front of the Python
  API. The rewrites keep browser `/api` calls same-origin
  through the Next server to the Python tier, and the server
  fetch uses the same `API_BASE` contract. This is the
  implemented shape because the example's data flow is a
  dynamic, no-store server fetch — it needs the Next server at
  request time.
- **Static-export alternative (not implemented, and why):**
  `output: 'export'` + a same-origin `/api` served beside the
  static files would work only if the page's data flow allowed
  build-time or client-side fetching. It does not here: the
  example's contract is a per-request server fetch with
  `cache: 'no-store'`, so a static export would change the
  data-flow contract, not just the serve shape. Cells that
  want the static shape start from the React cell instead.

## The (d) boundary

Route handlers and server actions in the Next tier may absorb
**presentation duties** only: shaping view models, composing
API responses for the page, handling form posts that are pure
UI flow. The Python tier stays the **system of record**:
persistence, domain rules, and the canonical `/api/items`
payload live there, and the Next tier never grows a second
store or re-implements a domain rule for convenience. When a
need crosses the boundary, the endpoint lands in Python first
and the Next side consumes it through `src/lib/api.ts`.

## Versioning note

The schema above is v1 of the pairing contract. Additive
changes (new optional fields) are compatible — the client
ignores fields it does not read. Renaming or removing a field,
or changing a field's type, is a breaking change: it lands as
`/api/v2/items` with both versions served until the client
migrates, and this document records the new schema before the
code ships.
