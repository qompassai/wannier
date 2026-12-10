//! Library root for the Leptos SSG demo site.
//!
//! The shape is the Leptos book's islands architecture: pages are
//! ordinary server-rendered components, and only components marked
//! `#[island]` are compiled to WASM and hydrated in the browser.
//! Everything else in this crate is prerendered to static HTML by
//! `scripts/prerender.sh` and never reaches the visitor as code.

pub mod app;
pub mod islands;
pub mod pages;
pub mod routes;

/// Hydration entry point (WASM side).
///
/// Islands mode: hydrate each `#[island]` in place with
/// `hydrate_islands()`. There is deliberately no `hydrate_body(App)`
/// here — hydrating the whole app is the full-hydration shape this
/// template exists to avoid (it is what makes WASM size grow with
/// content instead of with interactivity).
#[cfg(feature = "hydrate")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn hydrate() {
    console_error_panic_hook::set_once();
    leptos::mount::hydrate_islands();
}
