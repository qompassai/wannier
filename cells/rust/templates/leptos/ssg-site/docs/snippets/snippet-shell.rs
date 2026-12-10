//! Snippet: the islands-mode document shell.
//!
//! Two details carry the whole mode:
//! - `<HydrationScripts options islands=true/>` — emits the
//!   islands bootstrap instead of the full-app hydration script.
//!   The WASM side answers with `leptos::mount::hydrate_islands()`
//!   in the crate's `hydrate()` entry point.
//! - The stylesheet href is derived from `options.output_name`,
//!   so a renamed project never serves a stale CSS path.
//!
//! Compile-checked against leptos = "=0.8.22" and
//! leptos_meta = "=0.8.7" (features: ssr) as an example target.

use leptos::prelude::*;
use leptos_meta::{MetaTags, Stylesheet};

pub fn shell(options: LeptosOptions) -> impl IntoView {
    let stylesheet_href = format!("/pkg/{}.css", options.output_name);
    view! {
        <!DOCTYPE html>
        <html lang="en">
            <head>
                <meta charset="utf-8" />
                <meta name="viewport" content="width=device-width, initial-scale=1" />
                <Stylesheet id="leptos" href=stylesheet_href />
                <HydrationScripts options islands=true />
                <MetaTags />
            </head>
            <body>
                <p>"Page bodies render here."</p>
            </body>
        </html>
    }
}

fn main() {
    let _ = shell;
}
