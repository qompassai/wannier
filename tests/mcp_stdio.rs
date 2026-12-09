//! MCP wire gates: the built binary, spoken to over
//! stdio in the modern era (2026-07-28) exactly as the
//! fleet smoke speaks — `server/discover` with `_meta`,
//! then `tools/list` / `tools/call` — plus the era
//! guard's designed refusal of legacy `initialize`.

use serde_json::{json, Value};
use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::path::PathBuf;
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{channel, Receiver};
use std::time::Duration;
use tempfile::TempDir;
use wannier::catalogue::{cell_files, freeze_of_manifest};

const META: &str = "\"_meta\": {\"io.modelcontextprotocol/protocolVersion\": \"2026-07-28\", \"io.modelcontextprotocol/clientInfo\": {\"name\": \"smoke\", \"version\": \"0\"}, \"io.modelcontextprotocol/clientCapabilities\": {}}";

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
            "  - path: cells/{name}\n    ref: fixture\n    source: fixture/stdio\n    family: {family}\n    freeze: {}\n",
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

    /// Read frames until the response carrying `id` arrives.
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

fn call_payload(resp: &Value) -> Value {
    let text = resp["result"]["content"][0]["text"]
        .as_str()
        .expect("tool result carries text content");
    serde_json::from_str(text).expect("tool payload is JSON")
}

#[test]
fn modern_era_session_and_legacy_refusal() {
    let (_tmp, root) = fixture_root();
    let mut s = spawn(&root);

    // Discover: the modern-era opening frame.
    s.send(&format!(
        "{{\"jsonrpc\": \"2.0\", \"id\": 0, \"method\": \"server/discover\", \"params\": {{{META}}}}}"
    ));
    let discover = s.await_id(0);
    assert!(
        discover.get("result").is_some(),
        "discover must succeed: {discover}"
    );
    assert!(
        discover.to_string().contains("2026-07-28"),
        "discover advertises the modern era: {discover}"
    );

    // Tools list: exactly the five catalogue tools.
    s.send(&format!(
        "{{\"jsonrpc\": \"2.0\", \"id\": 2, \"method\": \"tools/list\", \"params\": {{{META}}}}}"
    ));
    let list = s.await_id(2);
    let mut names: Vec<&str> = list["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["name"].as_str().unwrap())
        .collect();
    names.sort();
    assert_eq!(
        names,
        [
            "catalogue_get",
            "catalogue_list",
            "template_enrol",
            "template_resolve",
            "template_validate"
        ]
    );

    // catalogue_list round trip.
    s.send(&format!(
        "{{\"jsonrpc\": \"2.0\", \"id\": 3, \"method\": \"tools/call\", \"params\": {{\"name\": \"catalogue_list\", \"arguments\": {{}}, {META}}}}}"
    ));
    let resp = s.await_id(3);
    assert_eq!(call_payload(&resp)["count"], json!(2));

    // catalogue_get round trip, freeze-verified.
    s.send(&format!(
        "{{\"jsonrpc\": \"2.0\", \"id\": 4, \"method\": \"tools/call\", \"params\": {{\"name\": \"catalogue_get\", \"arguments\": {{\"id\": \"cells/demo-lang\"}}, {META}}}}}"
    ));
    let resp = s.await_id(4);
    assert_eq!(
        call_payload(&resp)["document"]["id"],
        json!("cells/demo-lang")
    );

    // A domain refusal travels as isError content with its code.
    s.send(&format!(
        "{{\"jsonrpc\": \"2.0\", \"id\": 5, \"method\": \"tools/call\", \"params\": {{\"name\": \"template_resolve\", \"arguments\": {{\"id\": \"cells/demo-tool\"}}, {META}}}}}"
    ));
    let resp = s.await_id(5);
    assert_eq!(resp["result"]["isError"], json!(true));
    let text = resp["result"]["content"][0]["text"].as_str().unwrap();
    assert!(
        text.contains("WNR-RESOLVE-UNSUPPORTED"),
        "refusal names its code: {text}"
    );

    // An unknown tool is a params failure (-32602).
    s.send(&format!(
        "{{\"jsonrpc\": \"2.0\", \"id\": 6, \"method\": \"tools/call\", \"params\": {{\"name\": \"nope\", \"arguments\": {{}}, {META}}}}}"
    ));
    let resp = s.await_id(6);
    assert_eq!(resp["error"]["code"], json!(-32602));

    // Legacy initialize is refused by the era guard,
    // naming the one supported version.
    s.send(
        "{\"jsonrpc\": \"2.0\", \"id\": 1, \"method\": \"initialize\", \"params\": {\"protocolVersion\": \"2025-06-18\"}}",
    );
    let resp = s.await_id(1);
    assert_eq!(resp["error"]["code"], json!(-32022));
    assert_eq!(resp["error"]["data"]["supported"], json!(["2026-07-28"]));
    assert_eq!(resp["error"]["data"]["requested"], json!("2025-06-18"));
}
