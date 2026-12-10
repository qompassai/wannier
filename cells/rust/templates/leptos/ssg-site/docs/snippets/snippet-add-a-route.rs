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
