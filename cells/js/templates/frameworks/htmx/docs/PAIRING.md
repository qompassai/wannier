# Pairing — htmx cell × Python template stack (class (b), flagship)

The contract between this cell's page and the Python server that
renders it. The sketch of record is `pairing/server.py` in the
render (Django, django-htmx pattern); this document states what it
implements.

## Responses: full page vs fragment

- `GET /` returns the **full page** (`index.html`): the shell, the
  static assets (including the vendored `assets/htmx.min.js`), and
  the items region in its initial state.
- `GET /items/` is dual-mode. With the `HX-Request: true` header it
  returns the **fragment** (`partials/items.html` — a bare
  `<ul class="items">`, no `<html>`, no shell). Without it (a plain
  browser navigation) it returns the full page, so the URL is
  shareable and the page degrades to plain server rendering.

## HX-Request detection

htmx sets `HX-Request: true` on every request it issues (alongside
`HX-Target`, `HX-Trigger`, and friends). The server branches on that
one fact and nothing else: same URL, same view, two renderings. In
Django, django-htmx's `HtmxMiddleware` exposes it as `request.htmx`
(truthy for an htmx request, `None` otherwise); the sketch's `items`
view returns the partial template when `request.htmx` is set and the
full page otherwise.

## Target/swap conventions

- Every htmx element names its target and swap explicitly:
  `hx-target="#items"`, `hx-swap="innerHTML"`. No reliance on htmx's
  defaults in authored markup.
- The region element itself carries the load trigger
  (`hx-get="/items/" hx-trigger="load"`), so first paint fills from
  the same fragment endpoint the reload button uses — one fragment,
  one code path.
- Fragments are complete, self-contained HTML snippets: the swap
  replaces the target's `innerHTML` wholesale, so a fragment must
  render correctly with no surrounding context from the old content.

## Serve topology

Same-origin only: one Python app serves the page, the fragments, and
the static assets. There is no CORS posture to state — htmx requests
are same-origin by construction here, and no cross-origin endpoint
is part of the contract. In production the static assets (htmx,
CSS) may be served by the platform's static layer; the page and
fragment responses stay with the template stack.

## Flask/Jinja variant

Same pattern, manual header check. One Flask view per dual-mode URL:
render `partials/items.html` when
`request.headers.get("HX-Request") == "true"`, else render the full
`index.html` — Jinja renders both from the same context dict, and
the markup, target, and swap conventions are unchanged. (Flask-HTMX
wraps the same check as `htmx_request`; the manual form is the
contract, the wrapper is convenience.)
