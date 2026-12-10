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
