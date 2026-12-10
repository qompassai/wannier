//! Snippet: mapping core refusals onto MCP error codes.
//!
//! The core returns its own error type; the handler maps it exactly
//! once, at the protocol boundary: caller-caused refusals become
//! `invalid_params` (-32602), server-side failures become
//! `internal_error` (-32603). A core error is never stringified into
//! a successful result, and a success is never an error in disguise.
//! Compile-checked against rmcp = "=3.13.0" as an example target.

use rmcp::{
    handler::server::{router::tool::ToolRouter, wrapper::Parameters},
    model::*,
    schemars, tool, tool_handler, tool_router, ErrorData as McpError, ServerHandler,
};
use serde::Deserialize;

#[derive(Debug)]
pub enum CoreError {
    /// The caller asked for something the tool refuses by contract.
    Refused(String),
    /// The server itself failed to produce a result.
    Failed(String),
}

pub fn divide(a: i64, b: i64) -> Result<i64, CoreError> {
    if b == 0 {
        return Err(CoreError::Refused("divisor is zero".to_string()));
    }
    a.checked_div(b)
        .ok_or_else(|| CoreError::Failed("division overflow".to_string()))
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct DivideParams {
    pub a: i64,
    pub b: i64,
}

#[derive(Debug, Clone)]
pub struct DivideServer {
    tool_router: ToolRouter<DivideServer>,
}

#[tool_router]
impl DivideServer {
    pub fn new() -> Self {
        Self {
            tool_router: Self::tool_router(),
        }
    }

    #[tool(description = "Divide two integers; a zero divisor is refused")]
    fn divide(
        &self,
        Parameters(params): Parameters<DivideParams>,
    ) -> Result<CallToolResult, McpError> {
        let quotient = divide(params.a, params.b).map_err(|error| match error {
            CoreError::Refused(message) => McpError::invalid_params(message, None),
            CoreError::Failed(message) => McpError::internal_error(message, None),
        })?;
        Ok(CallToolResult::success(vec![ContentBlock::text(
            quotient.to_string(),
        )]))
    }
}

#[tool_handler]
impl ServerHandler for DivideServer {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
            .with_server_info(Implementation::from_build_env())
            .with_protocol_version(ProtocolVersion::V_2026_07_28)
    }
}

fn main() {
    let _server = DivideServer::new();
}
