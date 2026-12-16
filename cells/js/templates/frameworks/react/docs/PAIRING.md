# Pairing — React frontend × Python API tier

The contract between the rendered React app and its Python pairing
sketch (`template/pairing/server.py`, a FastAPI sketch —
documentation-grade code, not a second app).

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

`template/src/api.ts` is the typed client for exactly this shape
(`Item` interface + a runtime shape check before the data reaches
the UI); `template/src/App.tsx` renders the loading state, then the
list, or an error line naming the failure. The sketch returns the
same shape from an in-memory seed list; a real service replaces the
seed with its store without changing the schema.

## Dev topology (no CORS in dev)

- Vite dev server serves the app; FastAPI runs on
  `http://127.0.0.1:8000`.
- `vite.config.ts` proxies `/api` → `http://127.0.0.1:8000`, so
  the browser only ever talks to the Vite origin: same-origin, no
  CORS headers needed, and the client code uses the relative path
  `/api/items` in every topology.

## Production topology

- `pnpm build` emits static assets (`dist/`). The Python tier (or a
  static host) serves those assets, and `/api` is routed to the API
  service **on the same origin** — the relative client paths keep
  working unchanged and there is still no CORS surface.
- **Cross-origin variant only:** if the API is deliberately served
  from a different origin, enable CORS on the Python side —
  FastAPI's `CORSMiddleware` (or `django-cors-headers` for a Django
  tier) — with an explicit origin allowlist naming the app's
  origin. Never `allow_origins=["*"]` on a credentialed API.

## Versioning note

The schema above is v1 of the pairing contract. Additive changes
(new optional fields) are compatible — the client ignores fields
it does not read. Renaming or removing a field, or changing a
field's type, is a breaking change: it lands as `/api/v2/items`
with both versions served until the client migrates, and this
document records the new schema before the code ships.
