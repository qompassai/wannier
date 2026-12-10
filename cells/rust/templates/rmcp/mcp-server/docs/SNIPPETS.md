# Rules — Rust × rmcp mcp-server

Each rule is a small, individually-referenced, severity-tagged entry
(docs-pack rule format, TEMPLATE-STANDARD §6). Every rule carries its
snippet as a file under `snippets/`; the code below is reproduced
verbatim from that file. Gate: every snippet compiles against the
cell's pinned rmcp (`=3.13.0`) as an example target in a scratch crate
sharing the payload's dependency pins (`cargo check --examples`).

## RMCP-TOOL-1 — Start every server with a ping-class tool

- **Severity:** major
- **Snippet:** `snippets/snippet-ping-tool.rs`

A liveness/echo tool is the cheapest possible proof that the server is up, speaking the protocol, and routing calls — every client, probe, and gate can check it before trusting any real tool. Keep its logic a plain function under the handler so it is testable without a transport.

```rust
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
```

## RMCP-BOUND-1 — Type every tool's parameters and bound every input

- **Severity:** critical
- **Snippet:** `snippets/snippet-word-count-tool.rs`

Tool parameters are a typed `Parameters<T>` struct — the JSON schema is generated from the struct, never hand-written beside it. Every caller-controlled input carries a named bound enforced before work begins, and oversize input is refused whole: a truncated result presented as a real result is a wrong answer with good formatting.

```rust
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
```

## RMCP-ERR-1 — Map core errors onto MCP codes exactly once, at the handler

- **Severity:** major
- **Snippet:** `snippets/snippet-error-mapping.rs`

The core owns its own error type; the handler is the single place that translates it — caller-caused refusals to `invalid_params` (-32602), server-side failures to `internal_error` (-32603). Never stringify a core error into a successful result, and never return an error-shaped success.

```rust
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
```

## RMCP-STDIO-1 — Stdout is protocol; diagnostics go to stderr only

- **Severity:** critical
- **Snippet:** `snippets/snippet-stdio-main.rs`

On the stdio transport, stdout carries protocol frames and nothing else. One stray log line or `println!` corrupts the session in ways clients report as opaque parse failures. Startup lines, logs, and panics-for-humans all go to stderr.

```rust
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
```
