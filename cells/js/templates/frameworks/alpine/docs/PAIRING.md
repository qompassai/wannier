# Pairing - Alpine.js x Django (class (b): server-rendered bridge)

`pairing/server.py` is a documentation-grade Django sketch, headed as
a sketch. It renders the same page the cell's `template/index.html`
ships as a static example.

## Contract

- **The server owns data and first render.** The Django view passes
  `items` to the template; the template loops them server-side
  (`{% for item in items %}`), so every row exists in the HTML before
  any JavaScript runs. The correspondence is explicit in the sketch:
  its template string carries the same markup, classes, and Alpine
  attributes as `index.html`, with the loop replacing the example's
  hand-written rows.
- **Alpine owns in-page behaviour only.** Dropdown open/close state
  and the row filter live in `x-data` scopes in the page. The filter
  operates on rows already in the DOM (`x-model` on the input,
  `x-show` per row); it never fetches.
- **No API is introduced.** There are no JSON endpoints, no client-side
  data fetching, and no CORS posture to state: the page and its
  vendored script are served as one unit by the same stack that
  rendered them.
- **Serve topology:** one server serves the rendered page and the
  static assets (`assets/alpine.min.js` loaded with `defer`,
  `assets/app.css`). No dev proxy, no separate static/API split, no
  build artefact to deploy.

Note: Alpine and htmx are routinely deployed together over the same
server templates.
