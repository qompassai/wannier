//! Snippet: an island — the unit of interactivity in islands mode.
//!
//! `#[island]` works exactly like `#[component]`, except that in
//! islands mode only this component (and what it uses) is compiled
//! to WASM and hydrated in the browser. Everything around it on
//! the page stays prerendered HTML.
//!
//! The `data-counter-hydrated` attribute is the smoke signal: it
//! renders as "false" in the prerendered HTML (effects do not run
//! on the server) and flips to "true" only when the island's WASM
//! actually hydrates — a headless page load can assert on it.
//!
//! Compile-checked against leptos = "=0.8.22" (features: islands,
//! ssr) as an example target.

use leptos::prelude::*;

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

fn main() {
    // Compile-check only: the example exists so the snippet gate
    // typechecks the island against the pinned Leptos.
    let _ = view! { <Counter /> };
}
