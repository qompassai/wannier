# Framework choice — UniFFI for foreign-language bindings

Why this cell is UniFFI, and when to pick it.

- **One Rust library, many languages.** UniFFI 0.33.0 (programme
  census: `~/workspace/rust-framework-templates-20261212/CENSUS.md`
  row 18 — crates.io `"max_stable_version": "0.33.0"`, stable
  release dated 2026-11-25) generates foreign-language bindings
  (Kotlin, Swift, Python fully supported; Ruby shipped) from a
  single Rust library, so business logic is consolidated once
  instead of re-implemented per platform.
- **Proc-macros keep one source of truth.** The interface is
  declared in Rust code (`#[uniffi::export]`, Record/Error/Object
  derives, `setup_scaffolding!()`), not duplicated in a UDL file
  that can drift; bindings are generated from the compiled library
  (library mode), so the binding always describes the shipped API.
- **Licence.** MPL-2.0 (census row 18) — the estate posture is
  dependency-only: templates depend on the published crate and copy
  or vendor no UniFFI source; estate payload code is Apache-2.0.
- **Feature discipline.** Default features plus `cli` (for the
  in-crate `uniffi-bindgen` binary); `tokio` stays off (the exported
  API is synchronous) and `build` stays off (no UDL / build.rs).
- **Not this cell:** a web service (the Axum/Warp cells); a web UI
  (the Leptos/Yew cells); a native UI shell (the Slint cell); an
  MCP server (the rmcp cells).
