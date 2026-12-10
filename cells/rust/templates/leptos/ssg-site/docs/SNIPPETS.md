# Snippets — Rust × Leptos ssg-site

Each snippet is a file under `snippets/` and is reproduced
verbatim below. Gate: every snippet compiles against the cell's
pinned versions (leptos `=0.8.22`, leptos_meta `=0.8.7`,
leptos_router `=0.8.17`) as an example target in a scratch crate
sharing the payload's dependency pins — see each file's header
for its exact feature set.

## The island

The hello surface's interactive kernel: the `#[island]` counter, its click transition, and the hydration smoke signal. This is the only snippet whose code ships to the browser.

```rust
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
```

## A static page

The other 99% of a site of this shape: an ordinary server component with its own `<Title>`, prerendered to HTML and absent from the WASM bundle.

```rust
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
```

## The islands-mode shell

Where the mode is switched on: `HydrationScripts islands=true`, the output-name-derived stylesheet href, and the meta plumbing.

```rust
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
```

## Adding a route

The App side of the three-touch page add: page component + `Route` here + path in the prerender route table.

```rust
//! Snippet: adding a route — the App component's side of it.
//!
//! A new page is three touches: the page component, its `Route`
//! here, and its path in the prerender route table
//! (`src/routes.rs` in the template). In islands mode the router
//! runs on the server only: each route prerenders to its own
//! document and navigation is a plain full-page load — the
//! multi-page shape an SSG wants.
//!
//! Compile-checked against leptos = "=0.8.22" and
//! leptos_router = "=0.8.17" (features: ssr) as an example target.

use leptos::prelude::*;
use leptos_meta::provide_meta_context;
use leptos_router::{
    components::{Route, Router, Routes},
    path,
};

#[component]
fn HomePage() -> impl IntoView {
    view! { <h1>"Home"</h1> }
}

#[component]
fn NewPage() -> impl IntoView {
    view! { <h1>"The page being added"</h1> }
}

#[component]
pub fn App() -> impl IntoView {
    provide_meta_context();
    view! {
        <Router>
            <main>
                <Routes fallback=|| "Page not found.">
                    <Route path=path!("/") view=HomePage />
                    <Route path=path!("/new") view=NewPage />
                </Routes>
            </main>
        </Router>
    }
}

fn main() {
    let _ = view! { <App /> };
}
```
