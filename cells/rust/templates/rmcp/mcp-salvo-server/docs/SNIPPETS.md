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

## Rule APPS-3 — the front door must pass the resource methods

**Severity: required.** On any fronted server, advertising
the extension is not enough: if the front door does not pass
`resources/list` and `resources/read` through to the SDK,
no resource ever reaches it (the gunsmith pilot's enabling
fix, learned on the stdio guard). On this cell's HTTP face
the equivalent discipline is structural: the whole MCP
service is mounted behind the hoops, so every method —
resources included — crosses the same door, and the wire
proof exercises resources/list + resources/read over HTTP
rather than assuming the mount forwards them.

File: `snippets/snippet-salvo-mcp-mount.rs`

```rust
// The whole MCP service mounts behind the hoops: every method
// crosses the same door, resources included.
let mcp = Router::with_path("mcp")
    .hoop(Cors::new())
    .hoop(max_size(MAX_REQUEST_BYTES))
    .goal(TowerServiceCompat::<salvo::http::ReqBody, _, _, _>::compat(service));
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
proven by `tests/http.rs` in the payload.)
