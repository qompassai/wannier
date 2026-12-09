//! Tool dispatch: the five catalogue tools over the
//! store. Pure argument checking lives here; all domain
//! law lives in `catalogue`.
//!
//! Failure taxonomy (fleet-wide): malformed arguments are
//! params failures (`is_params`, surfaced as `-32602`);
//! domain refusals carry their stable `WNR-*` code as
//! `isError` content.

use serde_json::{Map, Value};

use crate::catalogue::{Store, FAMILIES};
use crate::error::WnrError;

#[derive(Debug)]
pub struct Failure {
    pub code: &'static str,
    pub message: String,
    pub is_params: bool,
}

impl Failure {
    fn params(message: String) -> Failure {
        Failure {
            code: "WNR-PARAMS",
            message,
            is_params: true,
        }
    }

    fn domain(code: &'static str, message: String) -> Failure {
        Failure {
            code,
            message,
            is_params: false,
        }
    }
}

impl From<WnrError> for Failure {
    fn from(e: WnrError) -> Failure {
        Failure::domain(e.code, e.message)
    }
}

type ToolResult = Result<Value, Failure>;

fn req_string(args: &Map<String, Value>, field: &str) -> Result<String, Failure> {
    args.get(field)
        .and_then(Value::as_str)
        .map(str::to_string)
        .ok_or_else(|| Failure::params(format!("argument `{field}` must be a string")))
}

fn req_object<'a>(
    args: &'a Map<String, Value>,
    field: &str,
) -> Result<&'a Map<String, Value>, Failure> {
    args.get(field)
        .and_then(Value::as_object)
        .ok_or_else(|| Failure::params(format!("argument `{field}` must be an object")))
}

fn opt_object(args: &Map<String, Value>, field: &str) -> Result<Map<String, Value>, Failure> {
    match args.get(field) {
        None | Some(Value::Null) => Ok(Map::new()),
        Some(v) => v
            .as_object()
            .cloned()
            .ok_or_else(|| Failure::params(format!("argument `{field}` must be an object"))),
    }
}

fn catalogue_list(store: &Store, args: &Map<String, Value>) -> ToolResult {
    let view = match args.get("mode") {
        None | Some(Value::Null) => crate::catalogue::ListView::Index,
        Some(Value::String(m)) if m == "index" => crate::catalogue::ListView::Index,
        Some(Value::String(m)) if m == "full" => crate::catalogue::ListView::Full,
        Some(Value::String(m)) => {
            return Err(Failure::params(format!(
                "unknown mode `{m}`; modes are: index, full"
            )));
        }
        Some(_) => {
            return Err(Failure::params(
                "argument `mode` must be a string".to_string(),
            ));
        }
    };
    let family = match args.get("family") {
        None | Some(Value::Null) => None,
        Some(v) => {
            let f = v
                .as_str()
                .ok_or_else(|| Failure::params("argument `family` must be a string".to_string()))?;
            if !FAMILIES.contains(&f) {
                return Err(Failure::params(format!(
                    "unknown family `{f}`; families are: {}",
                    FAMILIES.join(", ")
                )));
            }
            Some(f)
        }
    };
    Ok(store.list(family, view)?)
}

fn catalogue_get(store: &Store, args: &Map<String, Value>) -> ToolResult {
    let id = req_string(args, "id")?;
    let (entry, document) = store.get_document(&id)?;
    Ok(serde_json::json!({
        "id": entry.id,
        "family": entry.family,
        "format": entry.format(),
        "sha256": entry.freeze,
        "content_label": entry.content_label,
        "provenance": entry.provenance_json(),
        "document": document,
    }))
}

fn template_validate(store: &Store, args: &Map<String, Value>) -> ToolResult {
    let has_document = args.get("document").is_some_and(|v| !v.is_null());
    let has_id = args.get("id").is_some_and(|v| !v.is_null());
    if has_document == has_id {
        return Err(Failure::params(
            "pass exactly one of `document` or `id`".to_string(),
        ));
    }
    if has_id {
        let id = req_string(args, "id")?;
        return Ok(store.validate_by_id(&id)?);
    }
    let document = args.get("document").expect("checked above").clone();
    let (id, format, family, freeze) = crate::catalogue::validate_document(&document)?;
    Ok(serde_json::json!({
        "id": id,
        "format": format,
        "family": family,
        "freeze_sha256": freeze,
        "valid": true,
    }))
}

fn template_resolve(store: &Store, args: &Map<String, Value>) -> ToolResult {
    let id = req_string(args, "id")?;
    let answers = opt_object(args, "answers")?;
    let assignment = opt_object(args, "assignment")?;
    Ok(store.resolve(&id, &answers, &assignment)?)
}

fn template_enrol(store: &mut Store, args: &Map<String, Value>) -> ToolResult {
    let document = args
        .get("document")
        .cloned()
        .ok_or_else(|| Failure::params("argument `document` is required".to_string()))?;
    if !document.is_object() {
        return Err(Failure::params(
            "argument `document` must be an object".to_string(),
        ));
    }
    let content_label = req_string(args, "content_label")?;
    let provenance = req_object(args, "provenance")?.clone();
    let outcome = store.enrol(&document, &content_label, &Value::Object(provenance))?;
    Ok(serde_json::json!({
        "id": outcome.id,
        "family": outcome.family,
        "format": outcome.format,
        "freeze_sha256": outcome.freeze_sha256,
        "status": "enrolled",
        "fulfilled_pending": outcome.fulfilled_pending,
    }))
}

/// Dispatch one tool call by name.
pub fn dispatch(store: &mut Store, name: &str, arguments: &Value) -> ToolResult {
    let args = arguments
        .as_object()
        .ok_or_else(|| Failure::params("tool arguments must be an object".to_string()))?;
    match name {
        "catalogue_list" => catalogue_list(store, args),
        "catalogue_get" => catalogue_get(store, args),
        "template_validate" => template_validate(store, args),
        "template_resolve" => template_resolve(store, args),
        "template_enrol" => template_enrol(store, args),
        other => Err(Failure::params(format!("unknown tool `{other}`"))),
    }
}
