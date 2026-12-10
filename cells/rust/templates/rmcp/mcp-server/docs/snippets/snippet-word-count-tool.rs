//! Snippet: a real tool with typed parameters and a named bound.
//!
//! `word_count` takes a typed `Parameters<T>` struct (the schema is
//! generated from the struct via schemars), enforces a named byte
//! bound before doing any work, and returns its result as JSON text.
//! Oversize input is refused whole — never truncated-and-counted.
//! Compile-checked against rmcp = "=3.13.0" as an example target.

use rmcp::{
    handler::server::{router::tool::ToolRouter, wrapper::Parameters},
    model::*,
    schemars, tool, tool_handler, tool_router, ErrorData as McpError, ServerHandler,
};
use serde::Deserialize;

/// Hard bound on input size, in bytes. Named, small, enforced first.
pub const MAX_TEXT_BYTES: usize = 64 * 1024;

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct WordCountParams {
    /// The text to count. Refused whole over the byte bound.
    pub text: String,
}

pub fn count_words(text: &str) -> usize {
    text.split_whitespace().count()
}

#[derive(Debug, Clone)]
pub struct WordCountServer {
    tool_router: ToolRouter<WordCountServer>,
}

#[tool_router]
impl WordCountServer {
    pub fn new() -> Self {
        Self {
            tool_router: Self::tool_router(),
        }
    }

    #[tool(description = "Count words in a text (max 64 KiB), returned as JSON")]
    fn word_count(
        &self,
        Parameters(params): Parameters<WordCountParams>,
    ) -> Result<CallToolResult, McpError> {
        if params.text.len() > MAX_TEXT_BYTES {
            return Err(McpError::invalid_params(
                format!(
                    "input is {} bytes; the limit is {MAX_TEXT_BYTES} bytes",
                    params.text.len()
                ),
                None,
            ));
        }
        let body = serde_json::json!({ "words": count_words(&params.text) });
        Ok(CallToolResult::success(vec![ContentBlock::text(
            body.to_string(),
        )]))
    }
}

#[tool_handler]
impl ServerHandler for WordCountServer {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
            .with_server_info(Implementation::from_build_env())
            .with_protocol_version(ProtocolVersion::V_2026_07_28)
            .with_instructions(
                "Tools: word_count (word count for a text up to 64 KiB).".to_string(),
            )
    }
}

fn main() {
    let _server = WordCountServer::new();
}
