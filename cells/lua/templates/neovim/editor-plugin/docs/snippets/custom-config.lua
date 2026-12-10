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
