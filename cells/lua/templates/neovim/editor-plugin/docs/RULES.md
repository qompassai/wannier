# Rules - Neovim plugin authoring in this cell

The docs-pack rule format (TEMPLATE-STANDARD §6): small,
individually-referenced, severity-tagged entries. These are the
rules the payload itself follows; each names the payload file that
carries it.

### Rule NVIM-RULE-01 - Declare the minimum Neovim version in two agreeing places

- **Severity:** critical
- Carried by: `plugin/<module>.lua` (load-time floor check) and
  the rockspec (`neovim >= 0.10.0` dependency).
- A plugin that uses an API newer than its declared floor fails on
  a user's older editor at first use, not at install. The floor is
  0.10.0 because `health.lua` uses the `vim.health.*` function API
  (0.10+). If the two declarations ever disagree, that is a defect
  of the same class as a failing test.

### Rule NVIM-RULE-02 - The plugin/ entry point does no real work

- **Severity:** high
- Carried by: `plugin/<module>.lua`.
- The entry point is exactly: load guard (`vim.g.loaded_<module>`),
  version floor, one `setup()` call. Behaviour in the entry point
  cannot be configured, tested, or disabled by the user.

### Rule NVIM-RULE-03 - setup() validation is total

- **Severity:** high
- Carried by: `lua/<module>/config.lua`.
- Unknown keys, wrong types, and out-of-set values reject the whole
  `setup()` call with a named error. Partial application leaves the
  plugin in a state no test described.

### Rule NVIM-RULE-04 - Tests run headless with zero external dependencies

- **Severity:** high
- Carried by: `tests/run_tests.lua`, `tests/smoke.lua`.
- The estate harness of record (rose.nvim) is plain
  `nvim --headless -u NONE -l <script>` assert scripts. A test that
  needs a network clone (e.g. a framework bootstrap) cannot run in
  CI sandboxes or in this cell's gates, so the suite carries its
  own tiny check/eq harness.

### Rule NVIM-RULE-05 - One owner per editor resource

- **Severity:** medium
- Carried by: `lua/<module>/init.lua`.
- The command, the keymap, and the greeting window are created in
  `init.lua` only. The window's buffer is `bufhidden=wipe`, so
  closing the window disposes of both - no orphan buffers.

### Rule NVIM-RULE-06 - Lint gates are strict and pinned

- **Severity:** medium
- Carried by: `.luacheckrc`, `stylua.toml`, CI.
- luacheck 1.2.0 reports zero warnings (the only ambient global is
  `vim`, declared in .luacheckrc); StyLua 2.6.0 `--check` is clean. A warning
  suppressed in config instead of fixed in code is a defect.
