# Framework choice — clap for the CLI tool

Why this cell is clap, and when to pick it.

- **The derive API is the interface.** clap 4.6.10 (programme
  census: `~/workspace/rust-framework-templates-20261212/CENSUS.md`
  row 19 — crates.io `"max_stable_version": "4.6.10"`, stable
  release dated 2026-11-24) defines a CLI as a `Parser` struct plus
  a `Subcommand` enum: doc comments become help text, fields become
  arguments, and parsing yields typed values — no stringly-typed
  `ArgMatches` plumbing in estate code.
- **Headless by construction.** The documented test route is
  in-process: `Cli::command().debug_assert()` validates the command
  definition and `Cli::try_parse_from([...])` drives argument
  vectors, returning parsed values or an `Error` whose `kind()`
  names the failure — exactly the estate's headless gate shape.
- **Licence.** MIT OR Apache-2.0 (census row 19) — the estate
  relies on the Apache-2.0 option; estate payload code is
  Apache-2.0.
- **Feature discipline.** clap 4.6.10 has 20 feature flags, 6 on
  by default (`std`, `color`, `help`, `usage`, `suggestions`,
  `error-context`). The surface adds only `derive`, which gates
  the `Parser`/`Args`/`Subcommand`/`ValueEnum` derives. `env` and
  `cargo` stay off until a rendered tool actually needs them;
  every `unstable-*` flag stays off unconditionally.
- **Not this cell:** a web app (the Leptos/Yew/Dioxus/Sycamore
  cells); a desktop app (the egui/Iced cells); an HTTP service
  (the Axum/Warp cells); an MCP server (the rmcp cells).
