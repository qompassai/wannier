# Pairing — Angular frontend × Django REST framework (Python) API

Class (a) pairing: a separately served Python API tier. The
sketch is Django REST framework: `pairing/server.py` in the
payload, headed as a sketch — documentation-grade code, not a
second app. It serves the endpoint with a viewset-free `APIView`
(no router, no viewset machinery for one read-only route).

## Contract

- **Endpoint:** `GET /api/items`
- **Response:** `200 application/json`, a JSON array of items:
  `{ "id": number, "name": string, "detail": string }[]`
- **Consumer:** `src/app/items.service.ts` (`ItemsService`,
  injectable, `providedIn: 'root'`) issues the GET through
  `HttpClient`, and `mapItems` validates every entry against the
  shape — a malformed payload errors the observable instead of
  rendering garbage. `src/app/app.component.ts` renders the
  array and shows the error path as an alert.

## Dev topology

Two processes on loopback:

- Angular dev server (`pnpm dev` = `ng serve`) serves the app.
- Django REST framework sketch on `http://127.0.0.1:8000`
  serves `/api/items`.
- `proxy.conf.json` — referenced from the `serve` target in
  `angular.json` (`proxyConfig`) — proxies `/api` →
  `http://127.0.0.1:8000`, so the browser only ever talks to
  the `ng serve` origin — no CORS in dev.

## Production topology

- `pnpm build` (= `ng build`) emits static assets to
  `dist/<project_name>/browser/`.
- The Python tier (or a static host in front of it) serves the
  built assets and answers `/api` on the **same origin**. The
  client uses the relative path `/api/items`, so no origin is
  baked into the bundle.
- **CORS:** same-origin needs none. Only the cross-origin
  variant (assets and API on different origins) needs
  **django-cors-headers** on the API tier — the Phase 1
  tracker's named evidence for this pairing — with an explicit
  origin allowlist, never a wildcard on a credentialed route.
