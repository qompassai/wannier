//! The MCP Apps protocol proof (SEP-1865) for wannier.
//!
//! A scripted client drives the real binary over stdio through
//! two sessions against a fixture catalogue:
//! - Session A declares `io.modelcontextprotocol/ui` in its
//!   client capabilities: discover must advertise the extension
//!   back, the catalogue browser must be listable and readable
//!   as a `ui://` resource with the Apps MIME type, and
//!   `catalogue_list` must carry the `_meta.ui.resourceUri` link
//!   on its tool definition.
//! - Session B withholds the extension: `catalogue_list` must
//!   still return the complete catalogue as ordinary text,
//!   BYTE-IDENTICAL to session A's — the App is an enhancement,
//!   never the only path.
//!
//! Plus adversarial reads: an unknown `ui://` URI is a typed
//! refusal, and a URI-less read is refused at the era guard.

use serde_json::{json, Value};
use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::path::PathBuf;
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{channel, Receiver};
use std::time::Duration;
use tempfile::TempDir;
use wannier::catalogue::Store;
use wannier::catalogue::{cell_files, freeze_of_manifest};
use wannier::mcp::app;
use wannier::mcp::server::WannierServer;

use rmcp::ServerHandler;

fn meta(client_capabilities: Value) -> String {
    format!(
        "\"_meta\": {{\"io.modelcontextprotocol/protocolVersion\": \"2026-07-28\", \"io.modelcontextprotocol/clientInfo\": {{\"name\": \"apps-proof\", \"version\": \"0\"}}, \"io.modelcontextprotocol/clientCapabilities\": {}}}",
        client_capabilities
    )
}

fn ui_caps() -> Value {
    json!({"io.modelcontextprotocol/ui": {"mimeTypes": ["text/html;profile=mcp-app"]}})
}

fn fixture_root() -> (TempDir, PathBuf) {
    let tmp = TempDir::new().unwrap();
    let root = tmp.path().to_path_buf();
    for (name, yml, file, content) in [
        (
            "demo-lang",
            "questions:\n  name:\n    type: str\n    default: world\n",
            "hello.txt.jinja",
            "hello {{ name }}\n",
        ),
        ("demo-tool", "questions: {}\n", "run.py", "print('tool')\n"),
    ] {
        let dir = root.join("cells").join(name);
        fs::create_dir_all(dir.join("template")).unwrap();
        fs::write(dir.join("wannier.yml"), yml).unwrap();
        fs::write(dir.join("template").join(file), content).unwrap();
        let files = cell_files(&dir).unwrap();
        let pairs: Vec<(Vec<u8>, String)> = files
            .iter()
            .map(|f| (f.path_bytes.clone(), f.sha256.clone()))
            .collect();
        let family = if name == "demo-tool" {
            "instrument"
        } else {
            "language"
        };
        let mut manifest = String::new();
        if name == "demo-lang" {
            manifest.push_str("cells:\n");
        }
        manifest.push_str(&format!(
            "  - path: cells/{name}\n    ref: fixture\n    source: fixture/apps\n    family: {family}\n    freeze: {}\n",
            freeze_of_manifest(&pairs)
        ));
        let mpath = root.join("catalogue.yml");
        let prior = fs::read_to_string(&mpath).unwrap_or_default();
        fs::write(&mpath, format!("{prior}{manifest}")).unwrap();
    }
    (tmp, root)
}

struct Session {
    child: Child,
    stdin: ChildStdin,
    rx: Receiver<String>,
}

impl Session {
    fn send(&mut self, frame: &str) {
        writeln!(self.stdin, "{frame}").unwrap();
        self.stdin.flush().unwrap();
    }

    fn await_id(&self, id: i64) -> Value {
        let deadline = std::time::Instant::now() + Duration::from_secs(60);
        loop {
            let line = self
                .rx
                .recv_timeout(deadline - std::time::Instant::now())
                .expect("timed out waiting for a response frame");
            let v: Value =
                serde_json::from_str(&line).unwrap_or_else(|_| panic!("non-JSON frame: {line}"));
            if v.get("id").and_then(Value::as_i64) == Some(id) {
                return v;
            }
        }
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn spawn(root: &PathBuf) -> Session {
    let mut child = Command::new(env!("CARGO_BIN_EXE_wannier"))
        .args(["serve", "--root"])
        .arg(root)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("spawn wannier serve");
    let stdin = child.stdin.take().unwrap();
    let stdout = child.stdout.take().unwrap();
    let (tx, rx) = channel();
    std::thread::spawn(move || {
        for line in BufReader::new(stdout).lines() {
            match line {
                Ok(l) => {
                    if tx.send(l).is_err() {
                        break;
                    }
                }
                Err(_) => break,
            }
        }
    });
    Session { child, stdin, rx }
}

/// Send one raw frame whose params carry the era `_meta`.
fn send_frame(s: &mut Session, id: i64, method: &str, caps: &Value, extra_params: &str) {
    let m = meta(caps.clone());
    let sep = if extra_params.is_empty() { "" } else { ", " };
    s.send(&format!(
        "{{\"jsonrpc\": \"2.0\", \"id\": {id}, \"method\": \"{method}\", \"params\": {{{extra_params}{sep}{m}}}}}"
    ));
}

fn call_list_text(s: &mut Session, id: i64, caps: &Value) -> String {
    send_frame(
        s,
        id,
        "tools/call",
        caps,
        "\"name\": \"catalogue_list\", \"arguments\": {\"mode\": \"full\"}",
    );
    let resp = s.await_id(id);
    let result = resp
        .get("result")
        .unwrap_or_else(|| panic!("no result: {resp}"));
    assert_ne!(
        result.get("isError").and_then(Value::as_bool),
        Some(true),
        "catalogue_list errored: {resp}"
    );
    result["content"][0]["text"]
        .as_str()
        .expect("tool result carries text content")
        .to_string()
}

// ---------- validation half ----------

#[test]
fn capabilities_advertise_the_apps_extension() {
    let (_tmp, root) = fixture_root();
    let store = Store::load(&root).expect("fixture store loads");
    let server = WannierServer::new(store);
    let info = server.get_info();
    let caps = &info.capabilities;
    assert!(caps.tools.is_some(), "tools capability kept");
    assert!(caps.resources.is_some(), "resources capability added");
    let extensions = caps.extensions.as_ref().expect("extensions advertised");
    let ui = extensions
        .get(app::UI_EXTENSION_ID)
        .expect("Apps extension advertised");
    assert_eq!(ui["mimeTypes"], json!([app::APP_MIME_TYPE]));
}

#[test]
fn browser_renders_the_fixture_catalogue() {
    let (_tmp, root) = fixture_root();
    let store = Store::load(&root).expect("fixture store loads");
    let html = app::render_browser(&store).expect("render");
    assert!(html.contains("Template catalogue"), "page title present");
    assert!(
        html.contains("\"id\":\"cells/demo-lang\""),
        "fixture entry in payload: {html}"
    );
    assert!(
        !html.contains("src=\"http"),
        "no external resources: the CSP promise is kept by construction"
    );
}

#[test]
fn apps_session_negotiates_fetches_and_falls_back() {
    let (_tmp, root) = fixture_root();
    let caps_a = ui_caps();

    // Session A — the client declares the Apps extension.
    let mut a = spawn(&root);
    send_frame(&mut a, 0, "server/discover", &caps_a, "");
    let discover = a.await_id(0);
    let result = discover
        .get("result")
        .unwrap_or_else(|| panic!("discover failed: {discover}"));
    assert_eq!(
        result["capabilities"]["extensions"]["io.modelcontextprotocol/ui"]["mimeTypes"],
        json!(["text/html;profile=mcp-app"]),
        "discover advertises the Apps extension: {discover}"
    );
    assert!(
        result["capabilities"]["resources"].is_object(),
        "resources capability advertised: {discover}"
    );
    assert!(
        result["capabilities"]["tools"].is_object(),
        "tools capability kept: {discover}"
    );

    send_frame(&mut a, 1, "resources/list", &caps_a, "");
    let frame = a.await_id(1);
    let resources = frame["result"]["resources"]
        .as_array()
        .expect("resources array");
    assert_eq!(resources.len(), 1, "exactly the browser resource");
    let resource = &resources[0];
    assert_eq!(resource["uri"], app::BROWSER_URI);
    assert_eq!(resource["mimeType"], app::APP_MIME_TYPE);
    assert_eq!(
        resource["_meta"]["ui"]["csp"]["connectDomains"],
        json!([]),
        "resource _meta.ui carries the no-external-origins CSP"
    );
    assert_eq!(resource["_meta"]["ui"]["csp"]["resourceDomains"], json!([]));
    assert_eq!(resource["_meta"]["ui"]["permissions"], json!({}));

    send_frame(
        &mut a,
        2,
        "resources/read",
        &caps_a,
        &format!("\"uri\": \"{}\"", app::BROWSER_URI),
    );
    let frame = a.await_id(2);
    let contents = frame["result"]["contents"]
        .as_array()
        .expect("contents array");
    assert_eq!(contents.len(), 1);
    assert_eq!(contents[0]["mimeType"], app::APP_MIME_TYPE);
    let html = contents[0]["text"].as_str().expect("html text");
    assert!(
        html.contains("\"id\":\"cells/demo-lang\""),
        "browser renders live fixture data"
    );
    assert!(
        html.contains("id=\"catalogue-data\""),
        "payload block present"
    );

    send_frame(&mut a, 3, "tools/list", &caps_a, "");
    let frame = a.await_id(3);
    let tools = frame["result"]["tools"].as_array().expect("tools array");
    let list_tool = tools
        .iter()
        .find(|t| t["name"] == "catalogue_list")
        .expect("catalogue_list served");
    assert_eq!(
        list_tool["_meta"]["ui"]["resourceUri"],
        app::BROWSER_URI,
        "the backing tool's definition links its App resource"
    );

    let text_a = call_list_text(&mut a, 4, &caps_a);
    let parsed: Value = serde_json::from_str(&text_a).expect("list text is JSON");
    assert_eq!(parsed["count"], 2);
    drop(a);

    // Session B — the client withholds the extension entirely.
    let caps_b = json!({});
    let mut b = spawn(&root);
    send_frame(&mut b, 0, "server/discover", &caps_b, "");
    let discover_b = b.await_id(0);
    assert!(
        discover_b.get("result").is_some(),
        "discover B: {discover_b}"
    );
    let text_b = call_list_text(&mut b, 4, &caps_b);
    assert_eq!(
        text_a, text_b,
        "catalogue_list text is BYTE-IDENTICAL with and without the extension"
    );
    drop(b);
}

// ---------- adversarial half ----------

#[test]
fn unknown_resource_read_is_a_typed_refusal() {
    let (_tmp, root) = fixture_root();
    let caps = ui_caps();
    let mut s = spawn(&root);
    send_frame(&mut s, 0, "server/discover", &caps, "");
    let _ = s.await_id(0);
    send_frame(
        &mut s,
        1,
        "resources/read",
        &caps,
        "\"uri\": \"ui://wannier/nope\"",
    );
    let frame = s.await_id(1);
    assert_eq!(
        frame["error"]["code"],
        json!(-32602),
        "unknown URI is a typed refusal: {frame}"
    );
    assert!(
        frame["error"]["message"]
            .as_str()
            .unwrap_or("")
            .contains("ui://wannier/nope"),
        "refusal names the URI: {frame}"
    );
    drop(s);
}

#[test]
fn read_without_uri_is_refused_at_the_guard() {
    let (_tmp, root) = fixture_root();
    let caps = ui_caps();
    let mut s = spawn(&root);
    send_frame(&mut s, 0, "server/discover", &caps, "");
    let _ = s.await_id(0);
    // No `uri` at all: the era guard answers before the SDK sees it.
    send_frame(&mut s, 1, "resources/read", &caps, "");
    let frame = s.await_id(1);
    assert_eq!(
        frame["error"]["code"],
        json!(-32602),
        "guard refusal: {frame}"
    );
    assert_eq!(
        frame["error"]["message"],
        json!("resources/read requires a uri")
    );
    drop(s);
}
