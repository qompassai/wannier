-- luacheck configuration for {{ project_name }}.
-- Neovim plugins run inside the editor: `vim` is the one ambient
-- global. It is declared mutable because plugins legitimately set
-- fields on it (vim.g, vim.bo, vim.opt are assignment surfaces);
-- the global itself is never reassigned in this codebase.
std = "luajit"
globals = { "vim" }
max_line_length = 120
codes = true
