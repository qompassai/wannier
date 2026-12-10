//! The site's route table and the WASM budget, as data.
//!
//! `ROUTES` is the prerender list: `scripts/prerender.sh` renders
//! exactly these paths out of the SSR server into `dist/`. Adding a
//! page means adding its `Route` in `app.rs` AND its path here —
//! the tests in `tests/site.rs` hold the two in agreement on shape
//! (every route absolute, unique, and safely mappable to a file).

use std::path::PathBuf;

/// Raw-WASM budget for the prerendered demo, in bytes.
///
/// The cell's hard gate: islands mode must keep the demo's WASM at
/// or under this size. The same shape in full-hydration mode costs
/// megabytes (the estate's live site measures 3,829,997 B); the
/// budget is what proves the islands shape at scaffold scale.
/// `scripts/check-wasm-budget.sh` enforces it against `dist/`.
pub const WASM_BUDGET_BYTES: u64 = 250_000;

/// Every route the prerender produces, in render order.
pub const ROUTES: &[&str] = &["/", "/about"];

/// Map a route to the file the prerender writes for it, relative to
/// `dist/`: `/` -> `index.html`, `/about` -> `about/index.html`.
///
/// Returns `None` for anything that is not a clean absolute path —
/// empty routes, relative routes, and routes carrying `..` or `//`
/// are refused rather than normalised, so a bad route fails the
/// build instead of writing outside `dist/`.
#[must_use]
pub fn route_output_path(route: &str) -> Option<PathBuf> {
    if route.is_empty() || !route.starts_with('/') || route.contains("..") || route.contains("//") {
        return None;
    }
    if route == "/" {
        return Some(PathBuf::from("index.html"));
    }
    let trimmed = route.trim_matches('/');
    if trimmed.is_empty() {
        return None;
    }
    Some(PathBuf::from(trimmed).join("index.html"))
}
