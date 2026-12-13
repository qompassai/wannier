# Patterns

Conventions, recipes, gotchas for this repo.

- **Thin handlers:** extract guards, call exactly one core
  operation, map every typed core error to a named status.
- **Managed state once:** the builder manages the core service
  (mutex-wrapped for Send + Sync); handlers take `&State<T>`.
- **Poison is a 500:** a poisoned service lock maps to
  `Status::InternalServerError`, never to an empty response.
