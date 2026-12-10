//! Pages: ordinary server-rendered components, one module per route.
//!
//! A page is prerendered to static HTML and costs no WASM. If a
//! page needs interactivity, it embeds a small `#[island]` from
//! `crate::islands` — it never becomes an island itself.

pub mod about;
pub mod home;
