//! Snippet: advertise the MCP Apps extension in server
//! capabilities (SEP-1865). Compiles against rmcp =3.8.0.

use rmcp::model::{ExtensionCapabilities, ServerCapabilities};
use serde_json::json;

pub fn capabilities_with_apps() -> ServerCapabilities {
    let mut capabilities = ServerCapabilities::builder()
        .enable_tools()
        .enable_resources()
        .build();
    let mut extensions = ExtensionCapabilities::new();
    let mut settings = serde_json::Map::new();
    settings.insert(
        "mimeTypes".to_string(),
        json!(["text/html;profile=mcp-app"]),
    );
    extensions.insert("io.modelcontextprotocol/ui".to_string(), settings);
    capabilities.extensions = Some(extensions);
    capabilities
}

fn main() {
    let caps = capabilities_with_apps();
    assert!(caps.extensions.is_some());
}
