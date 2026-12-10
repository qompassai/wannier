# editor-plugin - Lua x Neovim framework template

A wannier cell that renders a minimal-but-real Neovim plugin: a
`plugin/` entry point declaring Neovim >= 0.10.0, a Lua module with
`setup()` and total config validation, one user command (name
derived from the module name), one keymap, a floating greeting
window, `:checkhealth` integration, vimdoc, a LuaRocks rockspec in
the diver-* shape, and a headless test suite in the rose.nvim shape
(plain `nvim --headless -u NONE -l` assert scripts - no external
test-framework dependency). Codified from the shipping exemplars
rose.nvim, the diver modules, and moonwalk; the LuaRocks publish
route is the estate's already-live diver-* route.

- **Taxonomy:** language `lua` - framework `neovim` - use-case
  `editor-plugin` (PLAN vocabulary: `editor-plugin`).
- **Render address:**
  `wannier copy <wannier-repo>//cells/lua/templates/neovim/editor-plugin <dst> [--ref <ref>] [--data k=v]... [--defaults]`
- **Pins (verified firsthand 2026-12-09):** Neovim **0.13.0**
  stable of record (released 2026-12-09, GitHub API), plugin floor
  Neovim >= 0.10.0 (declared in the `plugin/` entry and in the
  rockspec - NVIM-RULE-01), Lua 5.1 (LuaJIT), StyLua 2.6.0,
  luacheck 1.2.0, LuaRocks 3.13.0. Gate runs used primo's Neovim
  0.13.0-dev build of the same 0.13 line.
- **Headless smoke (exact invocation, from the rendered root):**
  `nvim --headless -u NONE -l tests/smoke.lua` - loads the plugin
  through its `plugin/` entry point and exercises the user command,
  asserting a floating window opens.

## Decision tree - is a Neovim plugin the right tool here?

Work the branches in order; each condition is checkable before you
write code.

1. **The behaviour is personal and only for your own editor** - a
   mapping, an autocmd, a one-off command in your config. Check:
   would anyone else ever install this? If not, it is config.
   -> **Your Neovim config** (init.lua / lua/ modules in the
   config repo, e.g. diver's own layout); no plugin surface, no
   rockspec, no version floor to maintain.
2. **The behaviour needs a long-lived external process, a
   non-Lua runtime, or heavy computation** the editor should not
   block on. Check: name the process and its lifetime; if it
   outlives a command invocation, it is not plugin logic.
   -> **A remote plugin / external tool** (jobstart + RPC, or an
   estate MCP server the editor talks to); the plugin, if any,
   stays a thin client.
3. **The code is a reusable Lua library with no editor surface** -
   no commands, no keymaps, no windows; other plugins or configs
   `require()` it. Check: delete every `vim.api` call - does the
   module still do its job? -> **A Lua library cell** (the
   Lua x Neovim library backlog row; publish the rock, skip the
   plugin/ entry and vimdoc-for-commands).
4. **The target editor is Vim proper, or Neovim < 0.10 must be
   supported.** Check: the deployment editor's `:version`. This
   cell's floor is a deliberate estate choice (the `vim.health.*`
   API). -> **Vimscript / a lower-floor plugin**, written
   knowingly, not by silently dropping this cell's floor.
5. **You need an installable, configurable editor feature** -
   setup() with validated options, a command/keymap surface,
   help, health checks, and a publish route. Check: a second
   person (or a second machine) installs it unchanged.
   -> **A Neovim plugin - this cell.**

**Recommendation:** for estate in-editor tooling that ships to more
than one config (the rose.nvim / diver pattern), this cell is the
default. Branches 1-4 are cheaper or more honest when their
checkable condition is the one that actually holds.

## Gates (evidence of record, 2026-12-09)

1. Renders via `wannier copy` with `--defaults` and with a named
   `--data` set (project_name=moon-greet, module_name=moon_greet,
   license_kind=MIT); `wannier verify` on a render exits 0.
2. In each render: `make test` (headless suite, validation +
   adversarial checks) and `make smoke` (plugin/ load path +
   user command) - all green.
3. Lint/style at strict settings: luacheck 1.2.0 zero warnings,
   StyLua 2.6.0 `--check` clean; `luarocks lint` on the rockspec
   clean.
4. Snippet gate (CELL-SHAPE §5.3 adapted to this ecosystem - see
   `docs/SNIPPETS.md`): every `docs/snippets/` file loads and runs
   under `nvim --headless -u NONE -l` against the defaults render
   and exits 0 (4/4).
5. Rendered LICENSE passes the TEMPLATE-STANDARD checksum gate:
   byte-identical to the estate canonical text modulo the appendix
   copyright line (`Copyright 2026 Qompass AI`), for both the
   Apache-2.0 default and the MIT named render.
6. Docs pack complete: this decision tree, `docs/ARCHITECTURE.md`
   (Mermaid), `docs/SNIPPETS.md` + `docs/snippets/`,
   `docs/RULES.md` (the §6 severity-tagged rule format),
   `docs/LINKS.md` with dated evidence, and the frameworks entry
   at `cells/lua/template/frameworks/neovim/README.md`.

## Publish cues

Dry-run only (wannier never publishes): `luarocks lint
<rockspec>` and `luarocks pack <rockspec>`. The real publish is
`luarocks upload` on the estate's diver-* route, after a version
bump.

## Docs pack

- `docs/ARCHITECTURE.md` - module structure and ownership (Mermaid).
- `docs/SNIPPETS.md` + `docs/snippets/` - gated code fragments,
  rule-formatted.
- `docs/RULES.md` - the plugin-authoring rules the payload follows.
- `docs/LINKS.md` - official links with dated currency evidence.
- Framework entry: `cells/lua/template/frameworks/neovim/README.md`.
