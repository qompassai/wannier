//! Snippet: a static page — an ordinary server component.
//!
//! A page in islands mode is NOT an island: it is rendered once, at
//! prerender time, and ships as plain HTML. It sets its own title
//! through leptos_meta and embeds islands where it needs them —
//! here it would embed `<Counter />` from the island snippet; the
//! two compose because the island is just a component in the view.
//!
//! Compile-checked against leptos = "=0.8.22" and
//! leptos_meta = "=0.8.7" (features: ssr) as an example target.

use leptos::prelude::*;
use leptos_meta::Title;

#[component]
pub fn StaticPage() -> impl IntoView {
    view! {
        <Title text="A static page" />
        <h1>"Rendered once, read many times"</h1>
        <p>
            "This component ran on the server at prerender time. "
            "No part of it is in the WASM bundle."
        </p>
    }
}

fn main() {
    let _ = view! { <StaticPage /> };
}
