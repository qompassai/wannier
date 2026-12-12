//! Snippet: declare the dashboard as a `ui://` resource with
//! the Apps MIME type, a no-external-origins CSP, and no host
//! permissions; and link it from a tool via `_meta.ui`.
//! Compiles against rmcp =3.8.0.

use rmcp::model::{MetaObject, Resource, Tool};
use serde_json::json;

pub const DASHBOARD_URI: &str = "ui://example/dashboard";

pub fn resource_ui_meta() -> MetaObject {
    let mut meta = MetaObject::new();
    meta.insert(
        "ui".to_string(),
        json!({
            "csp": {
                "connectDomains": [],
                "resourceDomains": [],
                "frameDomains": [],
                "baseUriDomains": [],
            },
            "permissions": {},
        }),
    );
    meta
}

pub fn dashboard_resource() -> Resource {
    let mut resource = Resource::new(DASHBOARD_URI, "dashboard");
    resource.mime_type = Some("text/html;profile=mcp-app".to_string());
    resource.meta = Some(resource_ui_meta());
    resource
}

pub fn tool_with_ui_link() -> Tool {
    let mut tool = Tool::default();
    tool.name = "dashboard_data".into();
    let mut meta = MetaObject::new();
    meta.insert("ui".to_string(), json!({"resourceUri": DASHBOARD_URI}));
    tool.meta = Some(meta);
    tool
}

fn main() {
    assert_eq!(dashboard_resource().uri, DASHBOARD_URI);
    assert!(tool_with_ui_link().meta.is_some());
}
