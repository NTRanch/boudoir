//! The rmcp server: tool surface and handler dispatch.
//!
//! Boudoir is born on the fleet's standardized pattern
//! (D-113, proven in ardor): rmcp owns the envelope, the
//! era guard (see `guard.rs`) owns the stdio front door,
//! and this type owns the tools. Domain work lives in
//! `tools.rs` over the catalogue store.
//!
//! Modern-only posture lives in two places: the era guard
//! refuses `initialize` before the SDK sees it, and
//! [`ServerHandler::supported_protocol_versions`] pins this
//! handler to 2026-07-28, so `server/discover` advertises
//! exactly one version and the SDK validates every
//! request's `_meta` against it.
//!
//! Failure taxonomy (fleet-wide): params failures return
//! as protocol errors (`-32602`); domain failures —
//! refusals, missing state — return as `isError` content
//! carrying the stable code as compact JSON. Success
//! payloads are pretty JSON text content.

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
use serde_json::{Value, json};

use crate::app;
use crate::catalogue::Store;
use crate::tools;

const INSTRUCTIONS: &str = "Boudoir — the NTRanch NSFW template registry and resolution server, \
    wannier's twin for adult production workflows. Templates are field-strict canonical-JSON \
    artefacts with freeze hashes, manifest-grade provenance, and Bloch content labels. The \
    catalogue lists, fetches, validates, resolves (the clothing family's measurement binding), \
    and enrols templates under governance: no provenance, no enrolment; a tampered freeze is a \
    refusal, never a warning. Pending entries are named slots whose source workflow has not \
    landed — they are listed honestly and refused by name on read. The cookbook surface serves \
    declarative multi-server step plans (cookbook_list / cookbook_get), estate skill documents \
    (skill_list / skill_get), and the cross-server link map (link_catalog): cookbooks are \
    served as data and never executed here, a cookbook step addressed to ache is a request \
    record only, and a link grants no authority. NSFW-pure content lives here and never \
    crosses to the SFW side.";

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
            "List catalogue entries. Default `mode: \"index\"` returns the compact routing index (id, family, format, Bloch content label, status) — the full entry, freeze hash and provenance included, is one catalogue_get away. `mode: \"full\"` returns the full summaries (freeze hash, provenance, pending source). Optional `family` filter: clothing | expression | character-spec | interaction | evidence | cookbook | skill.",
            schema(&[("family", s()), ("mode", s())], &[]),
        ),
        (
            "catalogue_get",
            "Fetch one enrolled template document by id, freeze-verified against the manifest. A pending entry is refused by name (BDR-PENDING); a tampered document is refused (BDR-FREEZE).",
            schema(&[("id", s())], &["id"]),
        ),
        (
            "template_validate",
            "Validate a template document under its family's law (field-strict envelope, provenance, bounds) and report its freeze hash — pass `document`, or pass `id` to validate an enrolled entry against the manifest.",
            schema(&[("document", o()), ("id", s())], &[]),
        ),
        (
            "template_resolve",
            "Bind an enrolled clothing-family template to a body-parameters/1 document under an optional parameter assignment, emitting the resolved document (resolved-garment/1 | resolved-hair/1). Pure and deterministic. Other families refuse by name (BDR-RESOLVE-UNSUPPORTED).",
            schema(
                &[("id", s()), ("body", o()), ("assignment", o())],
                &["id", "body"],
            ),
        ),
        (
            "template_enrol",
            "Governed enrolment: validate a template document, compute its freeze hash, and enter it in the catalogue. Requires manifest-grade provenance (source_workflow, record, date) and a Bloch content label (nsfw | nsfw-pure | sfw); an unprovenanced template is refused by name (BDR-PROVENANCE). A pending slot of the same id and family is fulfilled by the enrolment.",
            schema(
                &[
                    ("document", o()),
                    ("content_label", s()),
                    ("provenance", o()),
                ],
                &["document", "content_label", "provenance"],
            ),
        ),
        (
            "cookbook_list",
            "List enrolled cookbooks (declarative multi-server step plans): id, format, freeze hash, provenance, Bloch content label, status.",
            schema(&[], &[]),
        ),
        (
            "cookbook_get",
            "Fetch one enrolled cookbook by id, freeze-verified against the manifest. The cookbook is served as data and is NEVER executed by this server; a client or operator executes its steps through the target servers under their own gates. An id that is not a cookbook is refused by name (BDR-FORMAT).",
            schema(&[("id", s())], &["id"]),
        ),
        (
            "skill_list",
            "List enrolled skill records (estate skill documents held as catalogue citizens): id, format, freeze hash, provenance, Bloch content label, status.",
            schema(&[], &[]),
        ),
        (
            "skill_get",
            "Fetch one enrolled skill record by id, freeze-verified against the manifest: title, trigger/scope summary, dependencies, and the document body, served as data. An id that is not a skill record is refused by name (BDR-FORMAT).",
            schema(&[("id", s())], &["id"]),
        ),
        (
            "link_catalog",
            "The cross-server link map: every enrolled link record (the NTRanch servers and apps templates and cookbooks reference), freeze-verified, with kind, namespace, role, and tool groups. Optional `kind` filter: mcp-server | app | downstream-reference. Descriptive only — a link grants no authority and performs no call.",
            schema(&[("kind", s())], &[]),
        ),
    ];
    specs
        .into_iter()
        .map(|(name, description, input_schema)| {
            let mut tool = Tool::default();
            tool.name = name.into();
            tool.description = Some(description.into());
            tool.input_schema = Arc::new(input_schema);
            if name == "catalogue_list" {
                tool.meta = Some(app::tool_ui_meta());
            }
            tool
        })
        .collect()
}

pub struct BoudoirServer {
    store: Arc<Mutex<Store>>,
}

impl BoudoirServer {
    pub fn new(store: Store) -> Self {
        BoudoirServer {
            store: Arc::new(Mutex::new(store)),
        }
    }
}

impl ServerHandler for BoudoirServer {
    fn get_info(&self) -> InitializeResult {
        let mut server_info = Implementation::default();
        server_info.name = "boudoir".to_string();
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
            let mut guard = store.lock().expect("store mutex poisoned");
            app::render_browser(&mut guard)
        })
        .await;
        match outcome {
            Ok(Ok(html)) => {
                Ok(
                    ReadResourceResult::new(vec![ResourceContents::TextResourceContents {
                        uri: app::BROWSER_URI.to_string(),
                        mime_type: Some(app::APP_MIME_TYPE.to_string()),
                        text: html,
                        meta: Some(app::resource_ui_meta()),
                    }])
                    .into(),
                )
            }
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
