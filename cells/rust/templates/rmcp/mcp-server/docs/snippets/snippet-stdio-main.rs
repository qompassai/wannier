//! Snippet: the stdio main — the transport's one hard rule.
//!
//! Stdout carries protocol frames and nothing else. The startup line
//! goes to stderr; there is no logger writing to stdout anywhere in
//! the process. `serve(stdio())` completes the session setup, and
//! `waiting()` runs until the client closes the transport, which is
//! the server's normal end of life.
//! Compile-checked against rmcp = "=3.13.0" as an example target.

use rmcp::{
    handler::server::wrapper::Parameters, schemars, tool, tool_router, ServiceExt,
    transport::stdio,
};
use serde::Deserialize;

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct EchoParams {
    pub message: String,
}

#[derive(Debug, Clone)]
pub struct EchoServer;

#[tool_router(server_handler)]
impl EchoServer {
    #[tool(description = "Repeat what you say")]
    fn echo(&self, Parameters(params): Parameters<EchoParams>) -> String {
        params.message
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // stderr: the only stream a human diagnostic may use.
    eprintln!("echo-server: serving MCP over stdio (era 2026-07-28)");
    let service = EchoServer.serve(stdio()).await?;
    service.waiting().await?;
    Ok(())
}
