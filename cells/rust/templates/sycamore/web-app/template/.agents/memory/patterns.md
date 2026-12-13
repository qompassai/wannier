# Patterns

Conventions, recipes, gotchas for this repo.

- **Components render, the core decides:** the component tree in the
  surface `lib.rs` only reads core state and turns it into views;
  every domain rule (validation, bounds, duplicates) lives in the
  core and returns its typed error.
- **Static lists by mapping:** repeated rows are built by mapping an
  iterator of core items to `view!` rows and collecting the views;
  a list that changes reactively uses `Keyed`/`Indexed`, never a
  closure that recreates every row.
- **Headless tests only:** every page state carries an SSR test
  through `render_to_string`; no test launches a browser or starts
  a server.
