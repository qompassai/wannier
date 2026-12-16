# Pairing — Vue frontend × Flask (Python) API

Class (a) pairing: a separately served Python API tier. Flask is
Vue's most prevalent Python pairing (Phase 1 tracker), so the
sketch is Flask: `pairing/server.py` in the payload, headed as a
sketch — documentation-grade code, not a second app.

## Contract

- **Endpoint:** `GET /api/items`
- **Response:** `200 application/json`, a JSON array of items:
  `{ "id": number, "name": string, "detail": string }[]`
- **Consumer:** `src/api.ts` (`fetchItems(): Promise<Item[]>`)
  fetches exactly that shape and throws on a non-2xx status;
  `src/App.vue` renders the array and shows the error path as an
  alert.

## Dev topology

Two processes on loopback:

- Vite dev server (`pnpm dev`) serves the app.
- Flask sketch on `http://127.0.0.1:8000` serves `/api/items`.
- `vite.config.ts` proxies `/api` → `http://127.0.0.1:8000`, so
  the browser only ever talks to the Vite origin — no CORS in
  dev.

## Production topology

- `pnpm build` emits static assets to `dist/`.
- The Python tier (or a static host in front of it) serves the
  built assets and answers `/api` on the **same origin**. The
  client uses the relative path `/api/items`, so no origin is
  baked into the bundle.
- **CORS:** same-origin needs none. Only the cross-origin variant
  (assets and API on different origins) needs `flask-cors` on the
  API tier, with an explicit origin allowlist — never a wildcard
  on a credentialed route.

## Progressive-enhancement variant

The other documented Vue + Python topology: the Python tier
server-renders the page (e.g. a Flask/Jinja template) and Vue is
mounted onto one element of that page (`createApp(...).mount('#items')`)
to make a single region interactive, instead of owning the whole
document as an SPA. Choose it when most of the page is static and
only one widget needs reactivity; choose this cell's SPA shape
when the frontend owns routing and most of the screen.
