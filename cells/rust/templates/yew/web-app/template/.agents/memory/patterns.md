# Patterns

Conventions, recipes, gotchas for this repo.

- **Function components first:** `#[component]` functions returning
  `Html`; struct components only where the lifecycle demands them.
- **No Web APIs in the render path:** `web_sys` is unavailable
  during SSR; browser calls belong in effects and handlers.
- **One `html!` root:** wrap siblings in an element or a fragment.
