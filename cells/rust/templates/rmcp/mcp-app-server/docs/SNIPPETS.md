# Snippets — MCP Apps pattern, as rules

Format: TEMPLATE-STANDARD §6 rule entries — one rule per entry,
severity-tagged, each referenceable on its own. Every snippet
file under `docs/snippets/` compiles against the cell's pins
(rmcp `=3.8.0`) as an example target in a scratch crate sharing
the payload's dependency pins (the snippet gate).

## Rule APPS-1 — advertise the extension, with its MIME settings

**Severity: required.** A server that serves an App but does not
advertise `io.modelcontextprotocol/ui` with
`{mimeTypes: ["text/html;profile=mcp-app"]}` is undiscoverable:
hosts render Apps only for negotiated extensions. The resources
capability is enabled in the same builder call — an App is a
resource, and without the capability there is nothing to list.

File: `snippets/snippet-extension-advertisement.rs`

```rust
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
```

## Rule APPS-2 — the resource carries the CSP; the tool carries the link

**Severity: required.** The dashboard is an ordinary resource
with the Apps MIME type; its `_meta.ui` carries a CSP allowing
no external origins and an empty `permissions` object. The tool
links it via `_meta.ui.resourceUri`. Neither fact lives anywhere
else — a host learns both from the wire, not from documentation.

File: `snippets/snippet-dashboard-resource.rs` (full file in
`docs/snippets/`; the meta constructors are the payload's own).

## Rule APPS-3 — the era guard must forward the resource methods

**Severity: required.** On a guard-fronted server, advertising
the extension is not enough: if the guard's forward list lacks
`resources/list` and shape-validated `resources/read`, it
answers both `-32601` and no resource ever reaches the SDK (the
gunsmith pilot's enabling fix). Shape validation mirrors
`tools/call`: a missing or non-string `uri` refuses at the guard
with `-32602`.

File: `snippets/snippet-guard-validate-read.rs`

```rust
pub fn validate_read(object: &serde_json::Map<String, Value>) -> Result<(), String> {
    let Some(params) = object.get("params").filter(|p| p.is_object()) else {
        return Err("resources/read requires a uri".to_string());
    };
    match params.get("uri").and_then(Value::as_str) {
        Some(uri) if !uri.is_empty() => Ok(()),
        _ => Err("resources/read requires a uri".to_string()),
    }
}
```

## Rule APPS-4 — embedded payload data can never close its block

**Severity: required.** Dashboard data is data: an item name
carrying `</script>` must not break the page. Escape `<` as
`\u003c` in the serialized payload before embedding it in the
`application/json` script block, and render item fields in the
page's JS through a text-escaping helper, never raw HTML.

File: `snippets/snippet-embed-payload.rs`

```rust
pub fn embed_payload(page_template: &str, payload: &Value) -> String {
    let raw = serde_json::to_string(payload).unwrap_or_else(|_| "{}".to_string());
    let safe = raw.replace('<', "\\u003c");
    page_template.replace("__DASHBOARD_PAYLOAD__", &safe)
}
```

## Rule APPS-5 — degradation is structural, never a branch

**Severity: required.** The linked tool's implementation never
inspects the negotiated extensions. There is no `if apps { … }
else { … }` in the tool path: one code path produces the text
result for every client, which is why the two-session proof can
demand byte-identical text. (No snippet: the rule is an absence,
proven by `tests/apps.rs` in the payload.)
