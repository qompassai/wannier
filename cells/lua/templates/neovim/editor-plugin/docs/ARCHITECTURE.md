# Architecture - the rendered project

```mermaid
flowchart TD
  user([User config]) -->|require + setup opts| init
  plugin[plugin/&lt;module&gt;.lua<br/>load guard + version floor] -->|setup defaults| init
  init[lua/&lt;module&gt;/init.lua<br/>command, keymap, window] -->|validate opts| config[lua/&lt;module&gt;/config.lua<br/>defaults + total validation]
  init -->|creates| cmd{{user command}}
  init -->|creates| keymap{{keymap}}
  cmd --> show[show: floating window]
  keymap --> show
  health[lua/&lt;module&gt;/health.lua] -->|:checkhealth| init
  tests[tests/run_tests.lua] -->|headless -l| init
  tests -->|headless -l| config
```

Notes, tied to payload paths:

- `plugin/<module>.lua` is the only file Neovim loads
  automatically; it owns the load guard and the Neovim >= 0.10.0
  floor and delegates everything else (NVIM-RULE-02).
- `lua/<module>/config.lua` owns the defaults table and the
  validator. `init.lua` never reads raw user opts - only the
  validated, merged config (NVIM-RULE-03).
- `init.lua` owns every editor resource the plugin creates: the
  user command (name derived from the module name), the optional
  keymap, and the floating window with its wipe-on-hide buffer
  (NVIM-RULE-05). `greet_lines()` is the pure seam tests assert on
  without opening a window.
- `health.lua` is loaded by `:checkhealth` on demand; it is not
  part of the startup path.
- `doc/<module>.txt` is the vimdoc; it renders into `:help` and is
  shipped by the rockspec's `copy_directories`.
