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
