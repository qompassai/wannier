//! The era guard: wannier's stdio front door.
//!
//! The modern MCP era (2026-07-28) opens a session with
//! `server/discover` and carries protocol negotiation in
//! per-request `_meta`; there is no `initialize`
//! handshake. Any `initialize` frame is therefore legacy
//! contact, whatever version string it carries, and is
//! answered here — the SDK never sees it — with the
//! designed `-32022` unsupported-version refusal naming
//! 2026-07-28 as the one supported version. Notifications
//! are dropped silently. `server/discover`, `ping`, and
//! `tools/list` forward to the SDK service (params
//! normalized to an object, so the typed envelope always
//! parses); `tools/call` is shape-checked here so a
//! malformed call refuses with the exact `-32602` message
//! instead of dying inside the SDK's typed parser. The
//! SDK handler additionally pins its supported versions
//! to 2026-07-28, so era enforcement also lives at the
//! message level for anything the guard forwards.
//!
//! `classify` is pure and unit-tested without transport.

use serde_json::{json, Map, Value};

pub const MODERN_VERSION: &str = "2026-07-28";

const PARSE_ERROR: i32 = -32700;
const INVALID_REQUEST: i32 = -32600;
const METHOD_NOT_FOUND: i32 = -32601;
const INVALID_PARAMS: i32 = -32602;
const UNSUPPORTED_PROTOCOL_VERSION: i32 = -32022;

/// What the guard does with one inbound line.
#[derive(Debug, PartialEq)]
pub enum Action {
    /// Forward this (possibly params-normalized) frame to the SDK.
    Forward(Value),
    /// Answer it here; the SDK never sees it.
    Respond(Value),
    /// Drop silently (blank line, notification).
    Drop,
}

fn error_frame(id: Value, code: i32, message: &str) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "error": {"code": code, "message": message}})
}

/// The designed refusal of legacy-era contact: the
/// requested version echoed, the supported set named.
fn unsupported_version_frame(id: Value, requested: Value) -> Value {
    json!({
        "jsonrpc": "2.0",
        "id": id,
        "error": {
            "code": UNSUPPORTED_PROTOCOL_VERSION,
            "message": "Unsupported protocol version",
            "data": {"requested": requested, "supported": [MODERN_VERSION]}
        }
    })
}

/// Classify one inbound line.
pub fn classify(line: &[u8]) -> Action {
    let text = String::from_utf8_lossy(line);
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return Action::Drop;
    }
    let value: Value = match serde_json::from_str(trimmed) {
        Ok(v) => v,
        Err(_) => {
            return Action::Respond(error_frame(Value::Null, PARSE_ERROR, "parse error"));
        }
    };
    let Some(object) = value.as_object() else {
        return Action::Respond(error_frame(
            Value::Null,
            INVALID_REQUEST,
            "request must be a JSON object",
        ));
    };
    // No `id` key: a notification. The modern era needs
    // none of them here; all are acknowledged silently.
    if !object.contains_key("id") {
        return Action::Drop;
    }
    let id = object.get("id").cloned().unwrap_or(Value::Null);
    let method = object.get("method").and_then(Value::as_str).unwrap_or("");
    match method {
        "initialize" => {
            let requested = object
                .get("params")
                .and_then(|p| p.get("protocolVersion"))
                .and_then(Value::as_str)
                .map_or(Value::Null, |v| Value::String(v.to_string()));
            Action::Respond(unsupported_version_frame(id, requested))
        }
        "server/discover" | "ping" | "tools/list" => Action::Forward(normalize_params(value)),
        "tools/call" => match validate_call(object) {
            Ok(()) => Action::Forward(value),
            Err(message) => Action::Respond(error_frame(id, INVALID_PARAMS, &message)),
        },
        _ => Action::Respond(error_frame(id, METHOD_NOT_FOUND, "method not found")),
    }
}

/// A missing or non-object `params` is normalized to `{}`
/// so the SDK's typed envelope always parses.
fn normalize_params(mut value: Value) -> Value {
    let object = value.as_object_mut().expect("classified object");
    match object.get("params") {
        Some(p) if p.is_object() => {}
        _ => {
            object.insert("params".to_string(), json!({}));
        }
    }
    value
}

/// Shape-check a `tools/call` frame: a tool name must be
/// present and `arguments`, when present, must be an object.
fn validate_call(object: &Map<String, Value>) -> Result<(), String> {
    let Some(params) = object.get("params").filter(|p| p.is_object()) else {
        return Err("tools/call requires a tool name".to_string());
    };
    match params.get("name").and_then(Value::as_str) {
        Some(name) if !name.is_empty() => {}
        _ => return Err("tools/call requires a tool name".to_string()),
    }
    if let Some(arguments) = params.get("arguments") {
        if !arguments.is_object() {
            return Err("arguments must be a JSON object".to_string());
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn classify_str(s: &str) -> Action {
        classify(s.as_bytes())
    }

    #[test]
    fn legacy_initialize_is_refused_by_name() {
        let frame = r#"{"id":7,"jsonrpc":"2.0","method":"initialize","params":{"protocolVersion":"2025-06-18"}}"#;
        match classify_str(frame) {
            Action::Respond(f) => {
                assert_eq!(f["error"]["code"], json!(-32022));
                assert_eq!(f["error"]["data"]["requested"], json!("2025-06-18"));
                assert_eq!(f["error"]["data"]["supported"], json!(["2026-07-28"]));
                assert_eq!(f["id"], json!(7));
            }
            other => panic!("expected Respond, got {other:?}"),
        }
    }

    #[test]
    fn discover_forwards_with_normalized_params() {
        match classify_str(r#"{"id":1,"method":"server/discover"}"#) {
            Action::Forward(f) => assert_eq!(f["params"], json!({})),
            other => panic!("expected Forward, got {other:?}"),
        }
    }

    #[test]
    fn notifications_and_blank_lines_drop() {
        assert_eq!(
            classify_str(r#"{"method":"notifications/initialized","params":{}}"#),
            Action::Drop
        );
        assert_eq!(classify_str("   "), Action::Drop);
    }

    #[test]
    fn malformed_call_is_a_params_refusal_here() {
        match classify_str(r#"{"id":3,"method":"tools/call","params":{"arguments":{}}}"#) {
            Action::Respond(f) => assert_eq!(f["error"]["code"], json!(-32602)),
            other => panic!("expected Respond, got {other:?}"),
        }
        match classify_str(
            r#"{"id":3,"method":"tools/call","params":{"name":"catalogue_list","arguments":[]}}"#,
        ) {
            Action::Respond(f) => assert_eq!(f["error"]["code"], json!(-32602)),
            other => panic!("expected Respond, got {other:?}"),
        }
    }

    #[test]
    fn garbage_is_a_parse_error_and_unknown_method_is_not_found() {
        match classify_str("not json") {
            Action::Respond(f) => assert_eq!(f["error"]["code"], json!(-32700)),
            other => panic!("expected Respond, got {other:?}"),
        }
        match classify_str(r#"{"id":9,"method":"resources/list","params":{}}"#) {
            Action::Respond(f) => assert_eq!(f["error"]["code"], json!(-32601)),
            other => panic!("expected Respond, got {other:?}"),
        }
    }
}
