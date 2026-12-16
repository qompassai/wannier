# Patterns

Conventions, recipes, gotchas for this repo.

- **State via `State`, never `Extension`:** a missing extension is a
  runtime 500; `State` + `with_state` is checked by the type system.
- **Lock, act, drop:** handlers take the store mutex for one
  synchronous scope and never hold it across an `.await`.
- **Body extractor last:** the extractor that consumes the request
  body (`Json`) is always the final handler argument.
