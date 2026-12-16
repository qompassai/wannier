# Patterns

Conventions, recipes, gotchas for this repo.

- **Server-render first:** every Alpine component starts as plain
  server-rendered markup; `x-data` scopes add behaviour, never the
  first paint.
- **Filter what is rendered:** client-side filtering operates on
  rows already in the DOM (`x-model` + per-row `x-show`) - fetching
  from the client means the shape has changed; revisit the pairing
  contract instead.
- **Vendored, never CDN:** Alpine loads from
  `assets/alpine.min.js` with `defer`; swapping the artefact means
  recording its new sha256 in the cell's FRAMEWORK-CHOICE.md.
