# Patterns — {{ project_name }}

- Validate in the core, sync in the surface: systems return nothing,
  so only already-validated items are inserted into the store
  resource.
- One entity per store item, tracked in a `SpawnedIds` resource so
  repeated updates never double-spawn.
- Headless tests: `MinimalPlugins`, counted `app.update()` calls,
  assertions on the ECS world through marker-component queries.
