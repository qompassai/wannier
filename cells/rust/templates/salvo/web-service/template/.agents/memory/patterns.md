# Patterns

Conventions, recipes, gotchas for this repo.

- **Handlers only translate:** path params in, one core call, then
  render or map the core error to a `StatusError` — in exactly one
  place (`map_error`). A rule stated in a handler belongs in the
  core crate, with its test.
- **Never hold the store lock across an await:** core calls are
  synchronous; complete them, drop the guard, then render.
- **Every route has a TestClient test:** a route whose filters do
  not consume the whole path silently 404s — the success-path test
  is the catch.
