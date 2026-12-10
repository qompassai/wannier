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
