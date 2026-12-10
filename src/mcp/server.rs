//! The rmcp server: tool surface and handler dispatch.
//!
//! Wannier is born on the fleet's standardized pattern
//! (D-113): rmcp owns the envelope, the era guard (see
//! `guard`) owns the stdio front door, and this type owns
//! the tools. Domain work lives in `tools` over the
//! catalogue store — the same store the CLI catalogue
//! verbs drive, so the hand surface and the code surface
//! are one law in two shapes.
//!
//! Modern-only posture lives in two places: the era
//! guard refuses `initialize` before the SDK sees it,
//! and [`ServerHandler::supported_protocol_versions`]
//! pins this handler to 2026-07-28, so `server/discover`
//! advertises exactly one version and the SDK validates
//! every request's `_meta` against it.
//!
//! Failure taxonomy (fleet-wide): params failures return
//! as protocol errors (`-32602`); domain failures return
//! as `isError` content carrying the stable `WNR-*` code
//! as compact JSON. Success payloads are pretty JSON
//! text content.

use std::borrow::Cow;
use std::sync::{Arc, Mutex};

use rmcp::model::{
    CallToolRequestParams, CallToolResponse, CallToolResult, ContentBlock, ExtensionCapabilities,
    Implementation, InitializeResult, ListResourcesResult, ListToolsResult, PaginatedRequestParams,
    ProtocolVersion, ReadResourceRequestParams, ReadResourceResponse, ReadResourceResult,
    ResourceContents, ServerCapabilities, Tool,
};
use rmcp::service::RequestContext;
use rmcp::{ErrorData, RoleServer, ServerHandler};
use serde_json::{json, Value};

use crate::catalogue::Store;
use crate::mcp::app;
use crate::mcp::tools;

const INSTRUCTIONS: &str = "Wannier — the estate's SFW template registry and scaffolding server, \
    boudoir's twin on the Qompass side. Its catalogue is the fold programme's cell registry: \
    deterministic template cells (wannier.yml + template/ tree) pinned by freeze hashes in \
    catalogue.yml, each carrying its fold provenance. The five tools list, fetch, validate, \
    resolve, and enrol cells under governance: catalogue_get is freeze-verified — a tampered \
    cell is a refusal (WNR-FREEZE), never a warning; pending slots are named honestly and \
    refused by name (WNR-PENDING) until enrolment fulfils them; template_resolve binds a cell \
    to an answers document and renders it in memory, pure and deterministic, and refuses the \
    instrument family by name; template_enrol requires manifest-grade provenance and a \
    document matching the live tree byte for byte, and re-runs the whole-catalogue census \
    with rollback before it commits. Wannier is SFW-side under Bloch law: it carries the \
    `sfw` content label only, and NSFW catalogue content enrols in boudoir, never here. The \
    CLI scaffolder (copy / update / recopy / verify / scaffold) remains the hand surface over \
    the same cells. The catalogue_list tool also carries an MCP Apps catalogue browser \
    (the catalogue rendered as a ui:// App resource) for hosts that support \
    io.modelcontextprotocol/ui; the text catalogue is complete without it.";

fn s() -> Value {
    json!({"type": "string"})
}

fn o() -> Value {
    json!({"type": "object"})
}

/// Build one schema object from (name, schema) pairs + required.
fn schema(props: &[(&str, Value)], required: &[&str]) -> serde_json::Map<String, Value> {
    let mut map = serde_json::Map::new();
    map.insert("type".to_string(), json!("object"));
    let mut properties = serde_json::Map::new();
    for (name, prop) in props {
        properties.insert((*name).to_string(), prop.clone());
    }
    map.insert("properties".to_string(), Value::Object(properties));
    if !required.is_empty() {
        map.insert(
            "required".to_string(),
            Value::Array(required.iter().map(|r| json!(r)).collect()),
        );
    }
    map.insert("additionalProperties".to_string(), json!(false));
    map
}

/// The tool catalog: hand-written raw schemas (no
/// schemars), one entry per tool in `tools::dispatch`.
fn tool_definitions() -> Vec<Tool> {
    let specs: Vec<(&str, &str, serde_json::Map<String, Value>)> = vec![
        (
            "catalogue_list",
            "List catalogue entries. Default `mode: \"index\"` returns the compact routing index (id, family, format, Bloch content label, status) — the full entry, freeze hash and provenance included, is one catalogue_get away. `mode: \"full\"` returns the full summaries (freeze hash, provenance, pending source). Optional `family` filter: harness | instrument | language | template.",
            schema(&[("family", s()), ("mode", s())], &[]),
        ),
        (
            "catalogue_get",
            "Fetch one enrolled cell document, freeze-verified against the manifest pin. Pending → WNR-PENDING; a cell whose bytes no longer match its pin → WNR-FREEZE.",
            schema(&[("id", s())], &["id"]),
        ),
        (
            "template_validate",
            "Validate a wannier-cell/1 document (or an enrolled id, freeze-verified first) under the catalogue law: field-strict shape, canonical file manifest, freeze recomputation, and the cell's wannier.yml parsed under the scaffolder's config law. Reports the freeze hash. Pass exactly one of `document` or `id`.",
            schema(&[("document", o()), ("id", s())], &[]),
        ),
        (
            "template_resolve",
            "Bind an enrolled cell to an answers document and render it in memory → resolved-scaffold/1 (per-file hashes + plan freeze). `assignment` overlays `answers`. Pure and deterministic; unanswered questions with no default refuse WNR-ANSWERS. The instrument family refuses by name (WNR-RESOLVE-UNSUPPORTED) — instruments resolve in their own tooling.",
            schema(&[("id", s()), ("answers", o()), ("assignment", o())], &["id"]),
        ),
        (
            "template_enrol",
            "Governed enrolment: manifest-grade provenance required (source_workflow, record, date), the document must match a cell already in the tree byte for byte, the Bloch label must be `sfw`, and the whole-catalogue census re-runs with rollback on failure before the manifest write commits. A pending slot of the same id + family is fulfilled.",
            schema(
                &[("document", o()), ("content_label", s()), ("provenance", o())],
                &["document", "content_label", "provenance"],
            ),
        ),
    ];
    specs
        .into_iter()
        .map(|(name, description, input_schema)| {
            let mut tool = Tool::default();
            tool.name = Cow::Owned(name.to_string());
            tool.description = Some(Cow::Owned(description.to_string()));
            tool.input_schema = std::sync::Arc::new(input_schema);
            if name == "catalogue_list" {
                tool.meta = Some(app::tool_ui_meta());
            }
            tool
        })
        .collect()
}

pub struct WannierServer {
    store: Arc<Mutex<Store>>,
}

impl WannierServer {
    pub fn new(store: Store) -> Self {
        WannierServer {
            store: Arc::new(Mutex::new(store)),
        }
    }
}

impl ServerHandler for WannierServer {
    fn get_info(&self) -> InitializeResult {
        let mut server_info = Implementation::default();
        server_info.name = "wannier".to_string();
        server_info.version = env!("CARGO_PKG_VERSION").to_string();
        let mut info = InitializeResult::default();
        info.protocol_version = ProtocolVersion::V_2026_07_28;
        let mut capabilities = ServerCapabilities::builder()
            .enable_tools()
            .enable_resources()
            .build();
        let mut extensions = ExtensionCapabilities::new();
        extensions.insert(app::UI_EXTENSION_ID.to_string(), app::extension_settings());
        capabilities.extensions = Some(extensions);
        info.capabilities = capabilities;
        info.server_info = server_info;
        info.instructions = Some(INSTRUCTIONS.to_string());
        info
    }

    fn supported_protocol_versions(&self) -> Cow<'static, [ProtocolVersion]> {
        Cow::Borrowed(&[ProtocolVersion::V_2026_07_28])
    }

    async fn list_tools(
        &self,
        _request: Option<PaginatedRequestParams>,
        _context: RequestContext<RoleServer>,
    ) -> Result<ListToolsResult, ErrorData> {
        Ok(ListToolsResult {
            tools: tool_definitions(),
            ..Default::default()
        })
    }

    async fn list_resources(
        &self,
        _request: Option<PaginatedRequestParams>,
        _context: RequestContext<RoleServer>,
    ) -> Result<ListResourcesResult, ErrorData> {
        Ok(ListResourcesResult {
            resources: vec![app::browser_resource()],
            ..Default::default()
        })
    }

    async fn read_resource(
        &self,
        request: ReadResourceRequestParams,
        _context: RequestContext<RoleServer>,
    ) -> Result<ReadResourceResponse, ErrorData> {
        if request.uri != app::BROWSER_URI {
            return Err(ErrorData::invalid_params(
                format!("unknown resource: {}", request.uri),
                None,
            ));
        }
        let store = Arc::clone(&self.store);
        let outcome = tokio::task::spawn_blocking(move || {
            let guard = store.lock().expect("store mutex poisoned");
            app::render_browser(&guard)
        })
        .await;
        match outcome {
            Ok(Ok(html)) => Ok(ReadResourceResponse::Complete(ReadResourceResult::new(
                vec![ResourceContents::TextResourceContents {
                    uri: app::BROWSER_URI.to_string(),
                    mime_type: Some(app::APP_MIME_TYPE.to_string()),
                    text: html,
                    meta: Some(app::resource_ui_meta()),
                }],
            ))),
            Ok(Err(failure)) => Err(ErrorData::internal_error(failure.message, None)),
            Err(join) => Err(ErrorData::internal_error(
                format!("render task failed: {join}"),
                None,
            )),
        }
    }

    async fn call_tool(
        &self,
        request: CallToolRequestParams,
        _context: RequestContext<RoleServer>,
    ) -> Result<CallToolResponse, ErrorData> {
        let name = request.name.to_string();
        let arguments = Value::Object(request.arguments.unwrap_or_default());
        let store = Arc::clone(&self.store);
        let outcome = tokio::task::spawn_blocking(move || {
            let mut guard = store.lock().expect("store mutex poisoned");
            tools::dispatch(&mut guard, &name, &arguments)
        })
        .await;
        match outcome {
            Ok(Ok(payload)) => Ok(CallToolResult::success(vec![ContentBlock::text(
                serde_json::to_string_pretty(&payload).unwrap_or_default(),
            )])
            .into()),
            Ok(Err(failure)) if failure.is_params => {
                Err(ErrorData::invalid_params(failure.message, None))
            }
            Ok(Err(failure)) => Ok(CallToolResult::error(vec![ContentBlock::text(
                serde_json::to_string(&json!({
                    "error": {"code": failure.code, "message": failure.message}
                }))
                .unwrap_or_default(),
            )])
            .into()),
            Err(join) => Err(ErrorData::internal_error(
                format!("tool task failed: {join}"),
                None,
            )),
        }
    }
}
