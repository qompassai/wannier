# Neovim - Lua

- **Verdict:** CURRENT (2026-12-09)
- **What it is:** Neovim is a Vim fork focused on extensibility and
  usability; as a framework surface it is the editor-as-host: a
  Lua 5.1 (LuaJIT) runtime inside the editor, the `vim.*` API,
  `plugin/` / `lua/` / `doc/` runtime layout, user commands,
  keymaps, floating windows, and `:checkhealth`. A plugin is a
  small Lua program the editor loads and owns the lifetime of.
- **Use-case fit:** The right tool for installable in-editor
  features that ship to more than one config - setup() with
  validated options, a command/keymap surface, vimdoc, health
  checks - which is the estate's rose.nvim / diver / moonwalk
  pattern. Not the right tool for personal one-config behaviour
  (that is config), for editor-free Lua libraries (publish a rock;
  see the Lua library cell), or for long-lived external processes
  (remote plugin / MCP server with a thin client).
- **Wannier cell:** `cells/lua/templates/neovim/editor-plugin`
  in qompassai/wannier - minimal-but-real plugin (plugin/ entry
  with a declared >= 0.10.0 floor, setup() with total validation,
  derived user command + keymap, floating window, health, vimdoc),
  a LuaRocks rockspec in the diver-* shape, and a headless test
  suite in the rose.nvim shape. Publish route: LuaRocks, already
  live for the diver-* rocks.
- **STACK-FIT:** §3.4, Tier A, W31. The 2026-11-29 frameworks
  research set carried no Neovim file (its Lua files cover
  Lapis/Sailor only); this entry is the fresh record, with
  evidence gathered firsthand on the landing date.

## Maintenance evidence (checked 2026-12-09)

- Latest release: **v0.13.0** ("Nvim v0.13.0"), published
  2026-12-09T17:42:01Z - GitHub API
  (`api.github.com/repos/neovim/neovim/releases/latest`), queried
  firsthand on the landing day. Passes the 12-month
  release-recency check. Previous stable line: 0.12.7
  (2026-12-01).
- Default-branch activity: commits on the landing day itself
  (e.g. `a130e44f5a`, 2026-12-10T01:44:03Z) -
  https://github.com/neovim/neovim/commits/master - passes the
  6-month activity check.
- Death flags: none found - repository not archived, no
  deprecated / EOL / unmaintained notice in the repo or docs
  (2026-12-09).
- Governance: the Neovim core team with an active maintainer /
  contributor community -
  https://github.com/neovim/neovim/graphs/contributors

## Links

- Official documentation: https://neovim.io/doc/
- Lua guide: https://neovim.io/doc/user/lua-guide.html
- Reference / API: https://neovim.io/doc/user/api.html
- Repository: https://github.com/neovim/neovim
- Changelog / releases: https://github.com/neovim/neovim/releases
- Community / support: https://neovim.io/community/
