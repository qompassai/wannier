# Patterns

Conventions, recipes, gotchas for this repo.

- **Typed service only:** components never call `HttpClient`
  directly — all API access goes through `ItemsService`
  (`src/app/items.service.ts`), whose `Item` type and `mapItems`
  validator are the contract with the Python tier.
- **Standalone + signals:** components are standalone, state
  lives in signals, templates use built-in `@if`/`@for` control
  flow. No NgModules, no zone.js.
- **Type-check is the build:** `ng build` runs with
  `strictTemplates` on — a red template type-check is a red
  build.
