# Patterns

Conventions, recipes, gotchas for this repo.

- **Parse at the boundary:** pages fetch unknown payloads and
  validate them through `parseItems` in `app/utils/items.ts` —
  templates render typed `Item[]`, never raw responses. The
  payload type in `types/items.ts` is the contract with the
  Python tier (`pairing/server.py`).
- **Config through runtimeConfig:** the API base lives in
  `runtimeConfig.apiBase` (override per deployment with
  `NUXT_API_BASE`); no origin is hard-coded in a page.
- **Typecheck is a gate:** `pnpm typecheck` (`nuxt typecheck`,
  vue-tsc over the generated `.nuxt` project) must pass — a red
  typecheck blocks the build's claim to done.
- **Nitro is the presentation tier:** server routes may shape
  and aggregate Python responses; data ownership and business
  rules stay in the Python tier.
