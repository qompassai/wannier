# AGENTS.md

Agent configuration for this project (rendered from the wannier
`editor-plugin` Neovim cell).

- **Stack:** Neovim >= 0.10.0, Lua 5.1 (LuaJIT). No runtime
  dependencies. The plugin declares its minimum Neovim version in
  the `plugin/` entry point and in the rockspec's `neovim`
  dependency; keep the two in agreement.
- **Shape:** `plugin/{{ module_name }}.lua` is the only entry
  point and does no work beyond the load guard, the version floor,
  and one `setup()` call. All behaviour lives in
  `lua/{{ module_name }}/` (`init.lua`, `config.lua`,
  `health.lua`). Config validation is total: a bad option rejects
  the whole `setup()` call, never a partial apply.
- **Gates before claiming done:** `make test` (headless suite,
  validation + adversarial), `make smoke` (loads via `plugin/` and
  exercises the user command), `make lint` (luacheck with zero
  warnings + `stylua --check`). All three green.
- **Style:** Tiger Style Lua - explicit contracts, bounded work,
  no hidden behaviour. StyLua 2.6.0 formatting (stylua.toml);
  luacheck 1.2.0 with `vim` as the only ambient global
  (.luacheckrc).
- **Publish:** LuaRocks is the publish route (the estate's diver-*
  rocks route). Bump the rockspec version and its source tag
  together; `luarocks lint` + `luarocks pack` are the dry runs.
