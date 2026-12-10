//! The home page: static prose around the demo's one island.

use crate::{app::PageFrame, islands::Counter};
use leptos::prelude::*;

/// `/` — a server-rendered page embedding the `Counter` island.
#[component]
pub fn HomePage() -> impl IntoView {
    view! {
        <PageFrame title="Home — Leptos SSG demo">
            <h1>"A mostly-static site"</h1>
            <p>
                "This page was prerendered to plain HTML. Almost everything "
                "you are reading cost no JavaScript and no WASM — the single "
                "exception is the counter below, an island of interactivity "
                "in a sea of static content."
            </p>
            <Counter />
            <p>
                "View the page source: the counter's markup is already there, "
                "rendered on the server. The WASM bundle only carries the "
                "island's own code, which is why it stays small enough to "
                "fit the budget in "
                <code>"scripts/check-wasm-budget.sh"</code>
                "."
            </p>
        </PageFrame>
    }
}
