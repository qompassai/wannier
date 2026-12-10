//! Snippet: the ping tool — the smallest real rmcp tool.
//!
//! One stateless handler, one `#[tool]` method, served over stdio.
//! The reply logic is a plain function (`ping_reply`) so it is
//! testable without a transport; the tool method only adapts it.
//! Compile-checked against rmcp = "=3.13.0" as an example target.

use rmcp::{
    handler::server::{router::tool::ToolRouter, wrapper::Parameters},
    model::*,
    schemars, tool, tool_handler, tool_router, ErrorData as McpError, ServerHandler,
    ServiceExt, transport::stdio,
};
use serde::Deserialize;

pub fn ping_reply(message: Option<&str>) -> String {
    match message {
        Some(message) if !message.is_empty() => format!("pong: {message}"),
        _ => "pong".to_string(),
    }
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct PingParams {
    /// Optional message echoed back after `pong:`.
    pub message: Option<String>,
}

#[derive(Debug, Clone)]
pub struct PingServer {
    tool_router: ToolRouter<PingServer>,
}

#[tool_router]
impl PingServer {
    pub fn new() -> Self {
        Self {
            tool_router: Self::tool_router(),
        }
    }

    #[tool(description = "Ping the server; replies pong, echoing an optional message")]
    fn ping(
        &self,
        Parameters(params): Parameters<PingParams>,
    ) -> Result<CallToolResult, McpError> {
        Ok(CallToolResult::success(vec![ContentBlock::text(
            ping_reply(params.message.as_deref()),
        )]))
    }
}

#[tool_handler]
impl ServerHandler for PingServer {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
            .with_server_info(Implementation::from_build_env())
            .with_protocol_version(ProtocolVersion::V_2026_07_28)
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let service = PingServer::new().serve(stdio()).await?;
    service.waiting().await?;
    Ok(())
}
