# clap/cli-tool — Rust × clap cli-tool template

A wannier cell that renders the estate's clap CLI tool: a Cargo
workspace in the core/surface shape — `clap-cli-tool-core`, a
framework-free validated, bounded in-memory item store, and
`clap-cli-tool-surface`, the only crate that depends on clap
(`clap = "=4.6.10"`, with the `derive` feature).

- **Use-case:** `cli-tool` — a `Cli` root deriving `Parser` with a
  `Command` subcommand enum (`list` / `add --id --name`) delegating
  every operation to the core store, exercised headlessly
  in-process through clap's documented test route
  (`Cli::command().debug_assert()` +
  `Cli::try_parse_from([...])` argument vectors).
- **Questions:** `project_name`, `project_description`, `account`
  (qompassai | ntranch).
- **Gates:** the rendered workspace builds and tests headlessly
  (`cargo build --locked` + `cargo test --locked`); the surface
  tests run entirely in-process (no subprocess, no terminal); the
  core crate's manifest names no framework dependency (grep gate).
  The payload is the ardor scaffold
  `ardor/scaffolds/clap-cli-tool/` rendered as a template — the
  scaffold is the proven tree, this cell is its renderable form.
- **Licence:** payload code Apache-2.0; clap is MIT OR Apache-2.0
  (census of record: CENSUS.md row 19) — see
  `docs/FRAMEWORK-CHOICE.md`.

Framework-choice note: `docs/FRAMEWORK-CHOICE.md`.
