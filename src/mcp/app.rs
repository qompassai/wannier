//! The MCP Apps surface (SEP-1865, `io.modelcontextprotocol/ui`).
//!
//! One read-only App: the template catalogue browser. The server
//! advertises the Apps extension in its capabilities, declares
//! the browser as an ordinary `ui://` resource carrying the
//! Apps MIME type, and links it from `catalogue_list` via the
//! tool's `_meta.ui.resourceUri`. The HTML is a single
//! self-contained file (no external origins — the resource's
//! `_meta.ui.csp` allows none) rendered from a live catalogue
//! snapshot taken at read time; when a host's bridge answers,
//! the page can refresh itself by calling `catalogue_list`
//! (mode `full`) through the host.
//!
//! Graceful degradation is structural, not a fallback path:
//! `catalogue_list` keeps returning the complete catalogue as
//! its ordinary text result whether or not the client declared
//! the extension. The App is an enhancement for hosts that
//! render it, never the only path to the data.
//!
//! Pattern of record: the gunsmith Apps pilot
//! (`pax/gunsmith-apps-pilot-20261209`, gunsmith 0.4.0). The
//! wannier MCP Apps template (cells/rust/templates/rmcp/
//! mcp-app-server) was still uncommitted in its own lane
//! worktree when this lane ran, so this surface re-implements
//! the pilot's few dozen lines in wannier's idiom rather than
//! building from the landed template.

use rmcp::model::{MetaObject, Resource};
use serde_json::{json, Map, Value};

use crate::catalogue::{ListView, Store};
use crate::error::WnrError;

/// The Apps extension identifier (SEP-1865).
pub const UI_EXTENSION_ID: &str = "io.modelcontextprotocol/ui";

/// The one Apps resource this server serves.
pub const BROWSER_URI: &str = "ui://wannier/catalogue-browser";

/// The Apps profile MIME type the browser is served as.
pub const APP_MIME_TYPE: &str = "text/html;profile=mcp-app";

/// The settings object advertised for the extension: the MIME
/// types this server can serve as Apps.
pub fn extension_settings() -> Map<String, Value> {
    let mut settings = Map::new();
    settings.insert(
        "mimeTypes".to_string(),
        json!(["text/html;profile=mcp-app"]),
    );
    settings
}

/// The resource-level `_meta` for the browser: the Apps `ui`
/// object. The page is fully self-contained, so the CSP allows
/// no external origins of any kind and no host permissions are
/// requested.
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

/// The tool-level `_meta` linking a tool to its App resource.
pub fn tool_ui_meta() -> MetaObject {
    let mut meta = MetaObject::new();
    meta.insert("ui".to_string(), json!({"resourceUri": BROWSER_URI}));
    meta
}

/// The catalogue browser as a listable resource.
pub fn browser_resource() -> Resource {
    let mut resource = Resource::new(BROWSER_URI, "catalogue-browser");
    resource.title = Some("Template catalogue browser".to_string());
    resource.description = Some(
        "Wannier's freeze-hashed SFW template catalogue rendered as an MCP App: \
         every entry with its id, family, format, Bloch content label, status, \
         and freeze hash. The same catalogue is available as ordinary text \
         from the catalogue_list tool."
            .to_string(),
    );
    resource.mime_type = Some(APP_MIME_TYPE.to_string());
    resource.meta = Some(resource_ui_meta());
    resource
}

/// Render the browser HTML from a live catalogue snapshot
/// (the full `catalogue_list` summaries, taken at read time).
/// The read is bounded: it reads the already-loaded store —
/// no freeze verification, no cell-tree walks, no subprocesses.
pub fn render_browser(store: &Store) -> Result<String, WnrError> {
    let catalogue = store.list(None, ListView::Full)?;
    let payload = json!({
        "catalogue": catalogue,
        "generated_by": "wannier catalogue-browser (MCP Apps)",
    });
    Ok(embed_payload(&payload))
}

/// Embed a JSON payload in the page. The payload rides in a
/// `application/json` script block; `<` is escaped so an entry
/// id or provenance string can never close the block early.
fn embed_payload(payload: &Value) -> String {
    let raw = serde_json::to_string(payload).unwrap_or_else(|_| "{}".to_string());
    let safe = raw.replace('<', "\\u003c");
    PAGE.replace("__CATALOGUE_PAYLOAD__", &safe)
}

const PAGE: &str = r##"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<title>Wannier — template catalogue</title>
<style>
  body { font-family: system-ui, sans-serif; margin: 1rem; color: #1a1a1a; }
  h1 { font-size: 1.15rem; margin: 0 0 .25rem; }
  .sub { color: #555; font-size: .85rem; margin-bottom: .75rem; }
  .chips { display: flex; flex-wrap: wrap; gap: .4rem; margin-bottom: .9rem; }
  .chip { border: 1px solid #bbb; border-radius: 999px; padding: .15rem .6rem; font-size: .8rem; }
  table { border-collapse: collapse; width: 100%; font-size: .85rem; }
  th, td { border-bottom: 1px solid #ddd; text-align: left; padding: .3rem .45rem; vertical-align: top; }
  .state-enrolled { color: #146c2e; }
  .state-pending { color: #9a6a00; }
  .freeze { color: #666; font-size: .78rem; font-family: ui-monospace, monospace; }
</style>
</head>
<body>
<h1>Template catalogue</h1>
<div class="sub" id="sub">Loading catalogue…</div>
<div class="chips" id="chips"></div>
<table>
  <thead><tr><th>Id</th><th>Family</th><th>Format</th><th>Content label</th><th>Status</th><th>Freeze</th></tr></thead>
  <tbody id="entries"></tbody>
</table>
<script type="application/json" id="catalogue-data">__CATALOGUE_PAYLOAD__</script>
<script>
"use strict";
function esc(s) {
  return String(s == null ? "" : s).replace(/[&<>"']/g, function (c) {
    return {"&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;"}[c];
  });
}
function render(payload) {
  var catalogue = payload.catalogue || {};
  var entries = catalogue.entries || [];
  document.getElementById("sub").textContent =
    entries.length + " entries · freeze-hashed SFW template catalogue";
  var chips = document.getElementById("chips");
  chips.innerHTML = "";
  var families = {};
  entries.forEach(function (e) { families[e.family] = (families[e.family] || 0) + 1; });
  Object.keys(families).sort().forEach(function (k) {
    var span = document.createElement("span");
    span.className = "chip";
    span.textContent = k + ": " + families[k];
    chips.appendChild(span);
  });
  var tbody = document.getElementById("entries");
  tbody.innerHTML = "";
  entries.forEach(function (e) {
    var tr = document.createElement("tr");
    tr.innerHTML =
      "<td>" + esc(e.id) + "</td>" +
      "<td>" + esc(e.family) + "</td>" +
      "<td>" + esc(e.format) + "</td>" +
      "<td>" + esc(e.content_label) + "</td>" +
      '<td class="state-' + esc(e.status) + '">' + esc(e.status) + "</td>" +
      '<td class="freeze">' + esc(e.sha256 || "") + "</td>";
    tbody.appendChild(tr);
  });
}
var initial = JSON.parse(document.getElementById("catalogue-data").textContent);
render(initial);
// MCP Apps bridge (SEP-1865): when a host renders this page, it
// answers ui/initialize over postMessage; the app may then ask
// the host to call catalogue_list and push the fresh result back
// as ui/notifications/tool-result. If no host answers, the
// embedded snapshot above stands — degradation is the default.
(function () {
  if (window.parent === window) return;
  var nextId = 1;
  var pending = {};
  window.addEventListener("message", function (ev) {
    var msg = ev.data;
    if (!msg || msg.jsonrpc !== "2.0") return;
    if (msg.id != null && pending[msg.id]) {
      var done = pending[msg.id];
      delete pending[msg.id];
      done(msg.result);
    } else if (msg.method === "ui/notifications/tool-result") {
      var content = (msg.params && msg.params.content) || [];
      for (var i = 0; i < content.length; i++) {
        if (content[i].type === "text") {
          try {
            render({catalogue: JSON.parse(content[i].text)});
          } catch (e) { /* keep the embedded snapshot */ }
        }
      }
    }
  });
  function send(method, params) {
    return new Promise(function (resolve) {
      var id = nextId++;
      pending[id] = resolve;
      window.parent.postMessage({jsonrpc: "2.0", id: id, method: method, params: params}, "*");
    });
  }
  send("ui/initialize", {
    protocolVersion: "2026-01-26",
    appInfo: {name: "wannier-catalogue-browser", version: "1"},
    appCapabilities: {}
  }).then(function () {
    return send("tools/call", {name: "catalogue_list", arguments: {mode: "full"}});
  }).then(function (result) {
    var content = (result && result.content) || [];
    for (var i = 0; i < content.length; i++) {
      if (content[i].type === "text") {
        try {
          render({catalogue: JSON.parse(content[i].text)});
        } catch (e) { /* keep the embedded snapshot */ }
      }
    }
  }).catch(function () { /* embedded snapshot stands */ });
})();
</script>
</body>
</html>
"##;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn payload_cannot_close_the_script_block() {
        let payload = json!({"x": "</script><script>alert(1)</script>"});
        let page = embed_payload(&payload);
        // The only literal closing script tags are the template's own two.
        assert_eq!(page.matches("</script>").count(), 2);
        assert!(page.contains("\\u003c/script>"));
    }

    #[test]
    fn browser_resource_carries_the_apps_shape() {
        let resource = browser_resource();
        assert_eq!(resource.uri, BROWSER_URI);
        assert_eq!(resource.mime_type.as_deref(), Some(APP_MIME_TYPE));
        let meta = resource.meta.expect("resource _meta");
        let ui = meta.get("ui").expect("ui object");
        assert_eq!(ui["csp"]["connectDomains"], json!([]));
        assert_eq!(ui["csp"]["resourceDomains"], json!([]));
        assert_eq!(ui["csp"]["frameDomains"], json!([]));
        assert_eq!(ui["csp"]["baseUriDomains"], json!([]));
        assert_eq!(ui["permissions"], json!({}));
    }

    #[test]
    fn extension_settings_name_the_apps_mime_type() {
        let settings = extension_settings();
        assert_eq!(settings["mimeTypes"], json!([APP_MIME_TYPE]));
    }
}
