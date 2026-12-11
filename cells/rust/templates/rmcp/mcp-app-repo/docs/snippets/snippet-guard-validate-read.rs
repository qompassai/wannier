//! Snippet: the era-guard shape validation for `resources/read`
//! — the pilot's enabling fix. A read without a string `uri` is
//! refused at the guard with `-32602` instead of dying inside
//! the SDK's typed parser. Pure serde_json; no rmcp types.

use serde_json::Value;

pub fn validate_read(object: &serde_json::Map<String, Value>) -> Result<(), String> {
    let Some(params) = object.get("params").filter(|p| p.is_object()) else {
        return Err("resources/read requires a uri".to_string());
    };
    match params.get("uri").and_then(Value::as_str) {
        Some(uri) if !uri.is_empty() => Ok(()),
        _ => Err("resources/read requires a uri".to_string()),
    }
}

fn main() {
    let ok: serde_json::Map<String, Value> =
        serde_json::from_str(r#"{"params": {"uri": "ui://example/dashboard"}}"#).unwrap();
    assert!(validate_read(&ok).is_ok());
    let bad: serde_json::Map<String, Value> =
        serde_json::from_str(r#"{"params": {}}"#).unwrap();
    assert!(validate_read(&bad).is_err());
}
