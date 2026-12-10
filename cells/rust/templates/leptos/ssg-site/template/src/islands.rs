//! Islands: the only code in this crate that ships to the browser.
//!
//! Keep islands small and specific (the book's rule): an island is
//! the interactive kernel of a page, never the page itself. Every
//! line here is compiled to WASM and counted against
//! `routes::WASM_BUDGET_BYTES`; everything outside this module is
//! prerendered HTML and costs the visitor nothing.

// The `#[allow]` on `Counter` below does not reach the lint:
// clippy emits it inside the `#[island]` attribute macro's
// expansion, whose lint level is taken from the crate's
// command-line `-D` (the [lints] table), not from the item.
// The allow therefore lives at module scope, where the
// expansion is checked. Hand-written `mem::forget` anywhere
// else in the crate still hits the deny.
#![allow(clippy::mem_forget)]

use leptos::prelude::*;

/// A counter: the canonical first island.
///
/// The `data-counter-hydrated` attribute is the smoke signal. It
/// renders as `"false"` in the prerendered HTML (effects do not run
/// on the server) and flips to `"true"` only when this island's
/// WASM actually hydrates in the browser — so a headless load of
/// the prerendered page proves hydration happened, not merely that
/// the HTML arrived.
// The island macro's expansion ends in `mem::forget` on the render
// state: that leak is the mechanism, not a bug - it is how the
// island's state outlives the render pass and stays live for
// hydration. The crate-wide `mem_forget` deny stands for
// hand-written code; it is lifted for this one macro site.
#[allow(clippy::mem_forget)]
#[island]
pub fn Counter() -> impl IntoView {
    let count = RwSignal::new(0);
    let hydrated = RwSignal::new(false);
    Effect::new(move |_| {
        hydrated.set(true);
    });
    view! {
        <div class="counter" data-counter-hydrated=move || hydrated.get().to_string()>
            <button type="button" on:click=move |_| *count.write() += 1>
                "Add one"
            </button>
            <output aria-live="polite">{count}</output>
        </div>
    }
}
