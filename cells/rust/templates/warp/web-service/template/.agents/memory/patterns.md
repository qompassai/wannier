# Patterns

Conventions, recipes, gotchas for this repo.

- **Filters compose, handlers map:** routes are `and`/`or` filter
  composition in the surface `lib.rs`; a handler's only jobs are
  calling the core and mapping its typed error to one HTTP status.
- **State by handle:** routes share the core store through the
  `with_store` filter (an `Arc<Mutex<Core>>` clone per route); the
  lock is never held across an `.await`.
- **Headless tests only:** every route carries a `warp::test` test;
  no test starts a server.
