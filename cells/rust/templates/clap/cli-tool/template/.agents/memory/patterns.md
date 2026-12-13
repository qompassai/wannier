# Patterns

Conventions, recipes, gotchas for this repo.

- **The CLI reads, the core decides:** the CLI definition in the
  surface `lib.rs` only parses arguments and turns them into core
  calls; every domain rule (validation, bounds, duplicates) lives
  in the core and returns its typed error.
- **One validation path:** the binary and the tests both go
  through the surface `run` dispatch; validation is never
  re-implemented inside `main` or a test.
- **Headless tests only:** every subcommand carries a parse test
  through `Cli::try_parse_from` with argument vectors; no test
  spawns a subprocess or needs a terminal.
