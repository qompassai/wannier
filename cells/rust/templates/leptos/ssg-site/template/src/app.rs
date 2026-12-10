//! The application component and the HTML shell.
//!
//! The shell is where islands mode is switched on:
//! `<HydrationScripts islands=true/>` tells Leptos to emit the
//! islands bootstrap instead of the full-app hydration bootstrap,
//! and `lib.rs` answers it with `hydrate_islands()`.

use crate::pages::{about::AboutPage, home::HomePage};
use leptos::prelude::*;
use leptos_meta::{provide_meta_context, MetaTags, Stylesheet, Title};
use leptos_router::{
    components::{Route, Router, Routes},
    path,
};

/// The document shell every route is rendered into.
pub fn shell(options: LeptosOptions) -> impl IntoView {
    let stylesheet_href = format!("/pkg/{}.css", options.output_name);
    view! {
        <!DOCTYPE html>
        <html lang="en">
            <head>
                <meta charset="utf-8" />
                <meta name="viewport" content="width=device-width, initial-scale=1" />
                <link rel="icon" type="image/svg+xml" href="/favicon.svg" />
                <Stylesheet id="leptos" href=stylesheet_href />
                <AutoReload options=options.clone() />
                <HydrationScripts options islands=true />
                <MetaTags />
            </head>
            <body>
                <App />
            </body>
        </html>
    }
}

/// The application: a router over server-rendered pages.
///
/// In islands mode the router runs on the server only — each route
/// is a separate prerendered document, and navigation between them
/// is a plain full-page load (the multi-page shape an SSG wants).
/// Interactivity lives exclusively in `crate::islands`.
#[component]
pub fn App() -> impl IntoView {
    provide_meta_context();
    view! {
        <Router>
            <main>
                <Routes fallback=|| "Page not found.">
                    <Route path=path!("/") view=HomePage />
                    <Route path=path!("/about") view=AboutPage />
                </Routes>
            </main>
        </Router>
    }
}

/// Shared page frame: title plus the site header. Server-only —
/// this component is prerendered and never compiled into an island.
#[component]
pub fn PageFrame(title: &'static str, children: Children) -> impl IntoView {
    view! {
        <Title text=title />
        <header class="site-header">
            <nav aria-label="Primary">
                <a href="/">"Home"</a>
                <a href="/about">"About"</a>
            </nav>
        </header>
        {children()}
    }
}
