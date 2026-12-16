# Pairing — PyScript cell × Django (class (c): same language both sides)

The contract between this cell's browser-side Python and the Python
server behind it. The sketch of record is `pairing/server.py` in
the render (Django); this document states what it implements.

## The runtime model

- The browser loads the page, the vendored PyScript core
  (`assets/pyscript/core.js` + `core.css`, local, pinned — see
  FRAMEWORK-CHOICE.md), and `main.py`, all from the same origin.
- PyScript then fetches the Python interpreter at page runtime from
  the pinned URL in `pyscript.toml`:
  `https://cdn.jsdelivr.net/pyodide/v314.0.2/full/pyodide.mjs`
  (Pyodide 314.0.2 — the release `@pyscript/core` 0.7.31 pairs with
  by default via polyscript 0.20.16; provenance in
  FRAMEWORK-CHOICE.md). That fetch is PyScript's design: the core is
  vendored and pinned, the interpreter is version-pinned but
  CDN-served.
- Once the interpreter boots, `main.py` runs in it: it fetches
  `/api/items` (same origin), maps the payload, and renders.

## Who owns what

- **Server Python owns the data.** `GET /api/items` answers a JSON
  list of `{"name": str, "stock": str}` objects (`JsonResponse`,
  `safe=False` because the top level is a list). The sketch's
  `ITEMS` constant stands in for the real data source.
- **Browser Python owns presentation.** `main.py` validates and
  maps the payload (`items_from_payload` — a contract breach raises
  `ValueError`, it is never rendered around), builds the DOM nodes,
  and wires the refresh button (`@when("click", "#refresh")`). It
  holds no data of its own and computes nothing the server should
  own.
- **The page itself is static.** `GET /` renders `index.html` as a
  template with no context — in production it can equally be served
  by the platform's static layer alongside `main.py`,
  `pyscript.toml`, and `assets/`.

## Serve topology / CORS posture

Same-origin only, by construction: page, Python module, config,
vendored assets, and the JSON endpoint all come from one origin, so
there is no CORS posture to state and no cross-origin endpoint in
the contract. The one cross-origin fetch is the pinned interpreter
URL, which jsDelivr serves with `access-control-allow-origin: *`.

## MicroPython variant (one section, for completeness)

Swap `<script type="py" ...>` for `<script type="mpy" ...>` and the
same `main.py` + config shape runs on MicroPython instead of
Pyodide — polyscript 0.20.16 pairs it at version `1.28.0-6`, a far
smaller download with a subset standard library. The `pyscript`
module (`fetch`, `document`, `when`) exists on both interpreters,
and this cell's `main.py` deliberately uses nothing beyond it plus
`asyncio`/`typing`, so the variant is real. The cell pins Pyodide
because the full CPython standard library is the safer default for
data-shaped pages; a MicroPython render would pin its interpreter
in `pyscript.toml` the same way.
