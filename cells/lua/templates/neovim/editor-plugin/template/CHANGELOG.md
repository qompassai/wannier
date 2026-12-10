# Changelog

All notable changes to this project are documented here.
The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.0] - 2026-12-09

### Added

- Initial render from the wannier `editor-plugin` Neovim template:
  a plugin/ entry point declaring Neovim >= 0.10.0, a Lua module
  with setup() and total config validation, a derived user command
  and keymap opening a floating greeting window, :checkhealth
  integration, vimdoc, a LuaRocks rockspec, and a headless test
  suite (nvim --headless, rose.nvim shape).
