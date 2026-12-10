//! The about page: fully static — no island at all.

use crate::app::PageFrame;
use leptos::prelude::*;

/// `/about` — proof that a page with no interactivity pays nothing
/// for the islands machinery: it prerenders to HTML and the WASM
/// bundle does not grow by a byte for its existence.
#[component]
pub fn AboutPage() -> impl IntoView {
    view! {
        <PageFrame title="About — Leptos SSG demo">
            <h1>"About this shape"</h1>
            <p>
                "This site is a Leptos application run in islands mode and "
                "prerendered to static files. Pages are server components; "
                "interactivity is opt-in, per component, through "
                <code>"#[island]"</code>
                "."
            </p>
            <p>
                "The pattern fits sites whose content is the product and "
                "whose interactivity is sparse and enumerable — the shape "
                "of the estate's own qompass.ai, whose Leptos review is "
                "this template's exemplar."
            </p>
        </PageFrame>
    }
}
