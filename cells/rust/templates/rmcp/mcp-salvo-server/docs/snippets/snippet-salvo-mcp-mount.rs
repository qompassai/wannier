//! Snippet: mounting an rmcp streamable-HTTP service on Salvo —
//! the tower-compat seam. The whole MCP service sits behind the
//! hoops, so every method (resources included) crosses the same
//! door; there is no per-method forward list to forget an entry
//! on (the stdio guard's APPS-3 lesson, in structural form).
//!
//! Illustrative shape, condensed from the payload's
//! `src/http.rs`; the payload is the compilable of-record.

use rmcp::transport::streamable_http_server::{
    StreamableHttpServerConfig, StreamableHttpService, session::local::LocalSessionManager,
};
use salvo::cors::Cors;
use salvo::prelude::*;
use salvo::size_limiter::max_size;

pub const MAX_REQUEST_BYTES: usize = 1024 * 1024;

pub fn mcp_router<S>(service: StreamableHttpService<S, LocalSessionManager>) -> Router
where
    S: rmcp::service::Service<rmcp::service::RoleServer>,
{
    Router::with_path("mcp")
        .hoop(Cors::new())
        .hoop(max_size(MAX_REQUEST_BYTES))
        .goal(TowerServiceCompat::<salvo::http::ReqBody, _, _, _>::compat(service))
}

pub fn service<S, F>(factory: F) -> StreamableHttpService<S, LocalSessionManager>
where
    S: rmcp::service::Service<rmcp::service::RoleServer>,
    F: Fn() -> Result<S, std::io::Error> + Send + Sync + 'static,
{
    StreamableHttpService::new(
        factory,
        std::sync::Arc::new(LocalSessionManager::default()),
        StreamableHttpServerConfig::default(),
    )
}

fn main() {
    // Shape check only: the constructors exist at the cell's pins.
    let _ = MAX_REQUEST_BYTES;
}
