# Framework choice — Tauri for the desktop app

Why this cell is Tauri, and when to pick it.

- **A real native shell, a web frontend.** Tauri 2.13.1 is the
  census version of record (programme census:
  `~/workspace/rust-framework-templates-20261212/CENSUS.md` row 13 —
  crates.io `"max_stable_version": "2.13.1"`,
  `"license": "Apache-2.0 OR MIT"`). The app is a Rust binary
  hosting the OS webview; the frontend is static assets, the
  backend is Rust commands over IPC.
- **Commands are the API.** Frontend calls are `invoke()` to
  `#[tauri::command]` functions; everything returned — errors
  included — must serialize. The template keeps commands as thin
  adapters over a framework-free core store, so domain rules are
  testable without any runtime.
- **A documented headless route exists.** `tauri::test` (feature
  `test`, dev-dependencies only) builds the app under a mock
  runtime and answers real IPC requests (`get_ipc_response`), so
  the command surface is testable with no window, no display
  server, and no port — the estate's headless gate discipline
  applies unchanged.
- **The feature graph is explicit.** Default features bring the
  wry runtime and devtools-in-debug; optional features (tray icon,
  global shortcut, …) are deliberate additions — the template
  enables none, and the tray class in particular needs
  libappindicator on Linux, absent on the estate build host. The
  digest in the `local-tauri` skill records the full graph.
- **Licence.** Apache-2.0 OR MIT (census row 13) — the estate
  relies on the Apache-2.0 option; the payload itself is
  Apache-2.0 estate code.
- **Not this cell:** a pure web frontend with no native shell (the
  Dioxus/Leptos/Yew cells); an immediate-mode desktop GUI (the egui
  cell); an HTTP backend service (the Axum/Actix cells); an MCP
  server (the rmcp cells).
