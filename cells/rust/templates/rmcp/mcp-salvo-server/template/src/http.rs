//! The HTTP face: Salvo hosting for the rmcp handler.
//!
//! This module is the transport half of the server — everything
//! the stdio cell's `guard.rs` + duplex pump did, re-expressed
//! for streamable HTTP:
//!
//! - Salvo owns the socket, the routing tree, and the hoop
//!   (middleware) chain. The MCP endpoint itself is rmcp's
//!   `StreamableHttpService` — a tower `Service` over
//!   `http::Request` — mounted through Salvo's `tower-compat`
//!   adapter with Salvo's own request body type. That seam is
//!   Salvo's documented one (its `tower_compat` module points at
//!   an rmcp example) and is proven end-to-end by
//!   `tests/http.rs`.
//! - Era discipline (modern only, 2026-07-28) is carried by
//!   rmcp's negotiating transport: `server/discover` opens a
//!   session, legacy `initialize` contact is refused `-32022`.
//!   There is no stdio guard on this face because there is no
//!   stdio; the wire proof covers the refusal.
//! - The agent card (`.well-known/agent-card.json`, the identity
//!   record rendered beside this code) is served at its
//!   well-known path by a Salvo handler, so the card a catalogue
//!   reads from disk and the card the running server serves are
//!   the same bytes.
//!
//! Hoop chain on the MCP route, outermost first:
//! 1. CORS — `Cors::new()`, whose defaults allow no origin:
//!    cross-origin browser access is denied until a route opts
//!    in with its own `Cors` (see AGENTS.md, framework notes).
//! 2. Bearer gate — a stub hoop: when the `MCP_AUTH_TOKEN`
//!    environment variable is set (read in `main.rs`), requests
//!    without a matching `Authorization: Bearer` header are
//!    refused 401 before any protocol work. With no token set
//!    the gate is open by design — this face is built to sit
//!    behind an edge that terminates auth (the fleet's edge is
//!    vongola/Pingora); the hoop exists so a bare deployment is
//!    one env var from a closed door, and so the auth seam has a
//!    named home when a deployment grows real auth.
//! 3. Size limit — request bodies over [`MAX_REQUEST_BYTES`]
//!    are refused by Salvo's `max_size` hoop before the body is
//!    read into the protocol layer.

use std::sync::Arc;

use rmcp::task_manager::TaskManager;
use rmcp::transport::streamable_http_server::session::local::LocalSessionManager;
use rmcp::transport::streamable_http_server::{StreamableHttpServerConfig, StreamableHttpService};
use salvo::cors::Cors;
use salvo::prelude::*;
use salvo::size_limiter::max_size;

use crate::Config;
use crate::server::AppServer;
use crate::tasks::TaskPolicy;

/// The default bind for the HTTP face: loopback only. A
/// deployment that wants a wider bind names it with `--bind`;
/// the template never widens the default on its own.
pub const DEFAULT_BIND: &str = "127.0.0.1:8787";

/// Hard bound on one MCP request body, in bytes. JSON-RPC
/// requests are small; the bound exists so an unbounded POST
/// cannot become a memory hazard at the protocol door.
pub const MAX_REQUEST_BYTES: u64 = 1024 * 1024;

/// The MCP endpoint's path on this face.
pub const MCP_PATH: &str = "mcp";

/// The agent card's well-known path on this face.
pub const CARD_PATH: &str = ".well-known/agent-card.json";

/// The bearer-gate hoop (see the module docs). Holds the
/// expected token, or `None` for an open gate.
struct BearerGate {
    expected: Option<String>,
}

#[async_trait]
impl Handler for BearerGate {
    async fn handle(
        &self,
        req: &mut Request,
        _depot: &mut Depot,
        res: &mut Response,
        ctrl: &mut FlowCtrl,
    ) {
        let Some(expected) = &self.expected else {
            return;
        };
        let presented = req
            .headers()
            .get("authorization")
            .and_then(|value| value.to_str().ok())
            .and_then(|value| value.strip_prefix("Bearer "));
        if presented != Some(expected.as_str()) {
            res.status_code(StatusCode::UNAUTHORIZED);
            res.render(Text::Plain("unauthorized"));
            ctrl.skip_rest();
        }
    }
}

/// Serves the agent card bytes read at startup. The card is the
/// rendered `.well-known/agent-card.json` file itself, so what
/// is served cannot drift from the identity record on disk.
struct AgentCard {
    body: String,
}

#[async_trait]
impl Handler for AgentCard {
    async fn handle(
        &self,
        _req: &mut Request,
        _depot: &mut Depot,
        res: &mut Response,
        _ctrl: &mut FlowCtrl,
    ) {
        res.render(Text::Json(self.body.clone()));
    }
}

#[handler]
async fn index() -> &'static str {
    "MCP over streamable HTTP. Endpoint: /mcp. Agent card: /.well-known/agent-card.json.\n"
}

/// Assemble the face's router: the card route, the index, and
/// the MCP route with its hoop chain. `auth_token` is the bearer
/// gate's expected token (`None` = open gate, see module docs).
pub fn router(
    cfg: Config,
    policy: TaskPolicy,
    card_json: String,
    auth_token: Option<String>,
) -> Router {
    let task_manager = TaskManager::new();
    let service = StreamableHttpService::new(
        move || {
            Ok(AppServer::with_task_manager(
                cfg.clone(),
                policy.clone(),
                task_manager.clone(),
            ))
        },
        Arc::new(LocalSessionManager::default()),
        StreamableHttpServerConfig::default(),
    );
    let mcp = TowerServiceCompat::<salvo::http::ReqBody, _, _, _>::compat(service);
    Router::new()
        .get(index)
        .push(Router::with_path(CARD_PATH).get(AgentCard { body: card_json }))
        .push(
            Router::with_path(MCP_PATH)
                .hoop(Cors::new().into_handler())
                .hoop(BearerGate {
                    expected: auth_token,
                })
                .hoop(max_size(MAX_REQUEST_BYTES))
                .goal(mcp),
        )
}
