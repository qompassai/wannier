-- luacheck configuration for {{ project_name }}.
-- Neovim plugins run inside the editor: `vim` is the one ambient
-- global, read-only at the top level (fields are assigned, the
-- global itself never is).
std = "luajit"
read_globals = { "vim" }
max_line_length = 120
codes = true
