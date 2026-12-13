# Patterns

Conventions, recipes, gotchas for this repo.

- **Snapshot props, never the store:** components receive an owned
  snapshot of core data as props; rendering stays deterministic
  and the core never learns it was rendered.
- **Render on the owning thread:** the VirtualDom is not `Send`;
  render to a `String` synchronously and pass the string around.
- **Rules live in the core:** a validation written in a component
  body is invisible to core tests — components render outcomes.
