# Snippets

Idiomatic fragments for this template, pinned to the same versions
as the payload (Neovim 0.13.0 stable of record; the plugin floor is
>= 0.10.0). Each snippet is a file under `docs/snippets/` with
identical contents. **Snippet gate (the CELL-SHAPE §5.3 gate adapted
to this ecosystem):** every snippet file *loads and runs* under the
pinned headless harness -
`nvim --headless -u NONE -l docs/snippets/<file>` with the working
directory at the rendered project root - and exits 0. A snippet that
fails against the pin is a defect, on the same footing as a failing
test.

Entries follow the docs-pack rule format (TEMPLATE-STANDARD §6):
one rule per entry, individually referenced, severity-tagged.

---

### Rule NVIM-SNIP-01 - Load with defaults before configuring anything

- **Severity:** high
- **File:** `docs/snippets/hello-surface.lua`

The task the template's own hello surface touches: `setup()` with
no arguments must succeed and `greet_lines()` must return the
greeting without opening a window. Projects that cannot pass this
have a load-path problem, not a configuration problem - fix the
load path first.

```lua
-- Snippet: hello-surface
-- The task the template's own hello surface touches: load the
-- plugin, accept the defaults, and read the greeting lines without
-- opening a window.
-- Gate harness: nvim --headless -u NONE -l <this file>, cwd = the
-- rendered project root (TEMPLATE_ROOT overrides the root).

vim.opt.rtp:append(os.getenv("TEMPLATE_ROOT") or ".")

local plugin = require("greet_nvim")

assert(plugin.setup() == true, "setup() with defaults must succeed")
local lines = plugin.greet_lines()
assert(type(lines) == "table" and #lines == 3, "greet_lines() returns three lines")
assert(lines[1]:match("^Hello, .+!$"), "first line is the greeting, got: " .. tostring(lines[1]))

print("hello-surface OK: " .. lines[1])
```

---

### Rule NVIM-SNIP-02 - Configuration is validated whole, or not at all

- **Severity:** high
- **File:** `docs/snippets/custom-config.lua`

The first thing every project does next. `setup(opts)` merges opts
over the defaults only after every key and value validates; a bad
option returns `false`, notifies, and leaves the previously active
config in force. Never mutate `plugin.config` directly from user
code.

```lua
-- Snippet: custom-config
-- The first thing every project does next: configure the plugin -
-- and prove that invalid options are rejected whole.

vim.opt.rtp:append(os.getenv("TEMPLATE_ROOT") or ".")

local plugin = require("greet_nvim")

assert(plugin.setup({ greeting = "Ahoy", name = "Tester", keymap = false }) == true)
assert(plugin.greet_lines()[1] == "Ahoy, Tester!", "custom config drives the greeting")

-- A bad option rejects the whole call; the good config stays live.
assert(plugin.setup({ border = "wobbly" }) == false)
assert(plugin.greet_lines()[1] == "Ahoy, Tester!", "rejected setup leaves the config untouched")

print("custom-config OK")
```

---

### Rule NVIM-SNIP-03 - Drive the plugin through its user command in tests

- **Severity:** medium
- **File:** `docs/snippets/user-command.lua`

The second thing: the command surface is the user surface. Tests
invoke `vim.cmd(<command>)` and assert on the floating window
(`nvim_win_get_config(win).relative == "editor"`), not only on the
Lua function behind it.

```lua
-- Snippet: user-command
-- The second thing: drive the plugin the way a user does - through
-- its user command - and verify the floating window that opens.

vim.opt.rtp:append(os.getenv("TEMPLATE_ROOT") or ".")

local plugin = require("greet_nvim")
plugin.setup({ name = "Tester" })

assert(vim.fn.exists(":" .. plugin.command_name()) == 2, "user command is registered")
plugin.reset()
vim.cmd(plugin.command_name())

local win = vim.api.nvim_get_current_win()
assert(vim.api.nvim_win_get_config(win).relative == "editor", "the command opens a floating window")
assert(plugin.show_count() == 1, "the show is counted")
vim.api.nvim_win_close(win, true)

print("user-command OK: :" .. plugin.command_name())
```

---

### Rule NVIM-SNIP-04 - Wrap the Lua API when you take the surface over

- **Severity:** medium
- **File:** `docs/snippets/own-command-and-keymap.lua`

The third thing: with `keymap = false` the plugin registers only
its own command; your config wraps `show()` / `setup()` in your own
commands and keymaps. The plugin's API is plain functions - no
framework is needed to compose it.

```lua
-- Snippet: own-command-and-keymap
-- The third thing: wrap the plugin's Lua API in your own command
-- and keymap instead of (or alongside) the built-in surface.

vim.opt.rtp:append(os.getenv("TEMPLATE_ROOT") or ".")

local plugin = require("greet_nvim")
plugin.setup({ keymap = false }) -- take the surface over yourself

vim.api.nvim_create_user_command("MyGreet", function(opts)
  plugin.setup({ name = opts.args ~= "" and opts.args or nil, keymap = false })
  plugin.show()
end, { nargs = "?", desc = "Greet someone by name" })

vim.keymap.set("n", "<leader>G", function()
  plugin.show()
end, { desc = "Show the greeting window" })

assert(vim.fn.exists(":MyGreet") == 2, "own command registered")
assert(vim.fn.maparg("<leader>G", "n") ~= "", "own keymap registered")

vim.cmd("MyGreet Tester")
local buf = vim.api.nvim_get_current_buf()
local first = vim.api.nvim_buf_get_lines(buf, 0, 1, false)[1]
assert(first == "Hello, Tester!", "own command drives the plugin, got: " .. tostring(first))

print("own-command-and-keymap OK")
```
