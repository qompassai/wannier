# Patterns

Conventions, recipes, gotchas for this repo.

- **Thin handlers:** extract, call one core operation, map the
  result. Domain rules never live in a handler.
- **One assembly site:** every route registers in `build_app` —
  Poem's `Route` panics on a duplicate path, and a single assembly
  site is what keeps that check meaningful.
- **Mutex discipline:** lock the store, copy what you need, drop
  the guard — never hold it across an `.await`.
- **Data endpoint type:** `Route::data(...)` returns
  `poem::middleware::AddDataEndpoint<Route, D>`, not `Route` —
  `build_app` returns that concrete endpoint type.
- **TestJson, not Value:** `TestResponse::json()` returns
  `poem::test::TestJson`; read a typed body through
  `.value().deserialize::<T>()`.
