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
//! are dropped silently. `server/discover` and
//! `tools/list` forward to the SDK service (params
//! normalized to an object, so the typed envelope always
//! parses); `ping` carrying the modern era's `_meta` fields
//! is answered here with an empty result: ping is a
//! stateless liveness check, and the SDK has no ping
//! handler - a forwarded modern ping draws `-32601` once
//! the service has served a request. A `ping` frame
//! without those fields is forwarded untouched, so the
//! SDK's `_meta` era refusals (`-32022` legacy, `-32602`
//! missing/malformed) are preserved exactly.
//! `tools/call` is shape-checked here so a
//! malformed call refuses with the exact `-32602` message
//! instead of dying inside the SDK's typed parser.
//! `resources/list` forwards like `tools/list`, and
//! `resources/read` is shape-checked the same way (a missing
//! or non-string `uri` refuses here with `-32602`,
//! `resources/read requires a uri`) — the MCP Apps enabling
//! fix, without which no resource could reach the SDK. The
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
        "server/discover" | "tools/list" | "resources/list" => {
            Action::Forward(normalize_params(value))
        }
        "resources/read" => match validate_read(object) {
            Ok(()) => Action::Forward(value),
            Err(message) => Action::Respond(error_frame(id, INVALID_PARAMS, &message)),
        },
        "ping" => {
            if ping_is_modern(&value) {
                Action::Respond(json!({"jsonrpc": "2.0", "id": id, "result": {}}))
            } else {
                Action::Forward(normalize_params(value))
            }
        }
        "tools/call" => match validate_call(object) {
            Ok(()) => Action::Forward(value),
            Err(message) => Action::Respond(error_frame(id, INVALID_PARAMS, &message)),
        },
        _ => Action::Respond(error_frame(id, METHOD_NOT_FOUND, "method not found")),
    }
}

/// Whether a frame's `params._meta` carries the modern era's
/// required fields, as the SDK validates them on every forwarded
/// request: `io.modelcontextprotocol/protocolVersion` naming the
/// modern version, and `io.modelcontextprotocol/clientCapabilities`
/// present as an object.
fn ping_is_modern(value: &Value) -> bool {
    let Some(meta) = value
        .get("params")
        .and_then(|p| p.get("_meta"))
        .and_then(Value::as_object)
    else {
        return false;
    };
    let version_ok = meta
        .get("io.modelcontextprotocol/protocolVersion")
        .and_then(Value::as_str)
        == Some(MODERN_VERSION);
    let caps_ok = meta
        .get("io.modelcontextprotocol/clientCapabilities")
        .is_some_and(Value::is_object);
    version_ok && caps_ok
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

/// Shape-check a `resources/read` frame: a `uri` must be
/// present and a string. (The pilot's enabling fix: before
/// this, the guard answered both resources methods with
/// `-32601`, so no resource could ever reach the SDK.)
fn validate_read(object: &Map<String, Value>) -> Result<(), String> {
    let Some(params) = object.get("params").filter(|p| p.is_object()) else {
        return Err("resources/read requires a uri".to_string());
    };
    match params.get("uri").and_then(Value::as_str) {
        Some(uri) if !uri.is_empty() => Ok(()),
        _ => Err("resources/read requires a uri".to_string()),
    }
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
        match classify_str(r#"{"id":9,"method":"prompts/list","params":{}}"#) {
            Action::Respond(f) => assert_eq!(f["error"]["code"], json!(-32601)),
            other => panic!("expected Respond, got {other:?}"),
        }
    }

    #[test]
    fn modern_ping_is_answered_at_the_guard() {
        let frame = r#"{"id":4,"method":"ping","params":{"_meta":{"io.modelcontextprotocol/protocolVersion":"2026-07-28","io.modelcontextprotocol/clientCapabilities":{}}}}"#;
        match classify_str(frame) {
            Action::Respond(f) => {
                assert_eq!(f["id"], json!(4));
                assert_eq!(f["result"], json!({}));
                assert!(f.get("error").is_none());
            }
            other => panic!("expected Respond, got {other:?}"),
        }
    }

    #[test]
    fn non_modern_ping_forwards_to_the_sdks_era_refusals() {
        // Legacy-era _meta: forwarded, so the SDK refuses it
        // (-32022). Missing or malformed _meta: forwarded, so the
        // SDK refuses it (-32602). The guard answers only a
        // modern-era ping; the era discipline is unchanged.
        for frame in [
            r#"{"id":1,"method":"ping","params":{"_meta":{"io.modelcontextprotocol/protocolVersion":"2025-06-18","io.modelcontextprotocol/clientCapabilities":{}}}}"#,
            r#"{"id":2,"method":"ping"}"#,
            r#"{"id":3,"method":"ping","params":{}}"#,
            r#"{"id":4,"method":"ping","params":{"_meta":{"io.modelcontextprotocol/protocolVersion":"2026-07-28"}}}"#,
        ] {
            match classify_str(frame) {
                Action::Forward(_) => {}
                other => panic!("expected Forward for {frame}, got {other:?}"),
            }
        }
    }
    #[test]
    fn resources_list_forwards_and_read_is_shape_checked() {
        match classify_str(r#"{"id":1,"method":"resources/list"}"#) {
            Action::Forward(f) => assert_eq!(f["params"], json!({})),
            other => panic!("expected Forward, got {other:?}"),
        }
        match classify_str(
            r#"{"id":2,"method":"resources/read","params":{"uri":"ui://wannier/catalogue-browser"}}"#,
        ) {
            Action::Forward(_) => {}
            other => panic!("expected Forward, got {other:?}"),
        }
        for frame in [
            r#"{"id":3,"method":"resources/read","params":{}}"#,
            r#"{"id":3,"method":"resources/read"}"#,
            r#"{"id":3,"method":"resources/read","params":{"uri":7}}"#,
        ] {
            match classify_str(frame) {
                Action::Respond(f) => {
                    assert_eq!(f["error"]["code"], json!(-32602));
                    assert_eq!(f["error"]["message"], "resources/read requires a uri");
                }
                other => panic!("expected Respond, got {other:?}"),
            }
        }
    }
}
