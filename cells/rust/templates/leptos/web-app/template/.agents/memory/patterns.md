# Patterns

Conventions, recipes, gotchas for this repo.

- **Components render core state, never own it:** domain state
  lives in the core crate; signals are for interactive view state
  only, each naming the interaction it serves.
- **Interpolation is the escaping contract:** core data enters
  `view!` as interpolated text (escaped by the renderer); raw
  HTML injection of core data is forbidden.
- **One mode per target:** `ssr`, `hydrate`, and `csr` are never
  enabled together in one build target.
