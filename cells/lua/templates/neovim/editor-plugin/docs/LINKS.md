# Links - Neovim

Official sources first. Currency evidence checked against primary
sources on **2026-12-09**.

## Official

- Documentation: https://neovim.io/doc/
- User manual / help: https://neovim.io/doc/user/
- Lua guide: https://neovim.io/doc/user/lua-guide.html
- Repository: https://github.com/neovim/neovim
- Changelog / releases: https://github.com/neovim/neovim/releases
- Community / support: https://neovim.io/community/
- LuaRocks (the publish route): https://luarocks.org/
- StyLua: https://github.com/JohnnyMorganz/StyLua
- luacheck: https://github.com/lunarmodules/luacheck

## Currency evidence (2026-12-09)

- Latest release: **v0.13.0** ("Nvim v0.13.0"), published
  2026-12-09T17:42:01Z - GitHub API
  (`api.github.com/repos/neovim/neovim/releases/latest`, queried
  firsthand 2026-12-09). This is the stable of record the cell
  pins; the previous stable line was 0.12.7 (2026-12-01).
- Default-branch activity: commits on the landing day itself
  (e.g. `a130e44f5a`, 2026-12-10T01:44:03Z) - repository API,
  queried 2026-12-09.
- Death flags: none - repository not archived, no deprecation or
  EOL notice (checked 2026-12-09).
- Governance: the Neovim core team and contributor community on
  GitHub - https://github.com/neovim/neovim/graphs/contributors
- Gate toolchain, verified firsthand on primo 2026-12-09:
  Neovim 0.13.0-dev build (the 0.13 line), StyLua 2.6.0,
  luacheck 1.2.0, LuaRocks 3.13.0.

## Estate exemplars (codification sources)

- rose.nvim - https://github.com/qompassai/rose.nvim (headless
  `-l` test shape, rockspec shape, plugin/ + lua/ layout).
- diver - https://github.com/qompassai/diver (diver-* LuaRocks
  publishing route; rockspec_format 3.0 usage).
- moonwalk - https://github.com/qompassai/moonwalk (Lua module and
  StyLua conventions in a shipping estate project).
