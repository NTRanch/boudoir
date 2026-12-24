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
//! payloads are pretty JSON text content, mirrored in
//! `structuredContent` under the tool's declared
//! `outputSchema` (capability doc §5).

use std::borrow::Cow;
use std::sync::{Arc, Mutex};

use rmcp::model::{
    CallToolRequestParams, CallToolResponse, CallToolResult, ContentBlock, ExtensionCapabilities,
    Implementation, InitializeResult, ListPromptsResult, ListResourceTemplatesResult,
    ListResourcesResult, ListToolsResult, PaginatedRequestParams, ProtocolVersion,
    ReadResourceRequestParams, ReadResourceResponse, ReadResourceResult, ResourceContents,
    ServerCapabilities, Tool, ToolAnnotations,
};
use rmcp::service::RequestContext;
use rmcp::{ErrorData, RoleServer, ServerHandler};
use serde_json::{Value, json};

use crate::app;
use crate::catalogue::Store;
use crate::tools;

/// Server instructions, redrafted per the capability
/// doc (docs/capabilities.md section 1): 1,454 chars
/// total, first line 202 chars — under the 250-char
/// first-line ceiling a deferred client truncates at.
const INSTRUCTIONS: &str = concat!(
    "List before you fetch in boudoir, the NTRanch NSFW template catalogue: ",
    "catalogue_list first (index mode), then catalogue_get, cookbook_get, or ",
    "skill_get by the exact id it returned \u{2014} never invent an id.\n",
    "Boudoir is the catalogue of record for NTRanch workflow and content ",
    "templates: field-strict canonical-JSON templates with freeze hashes, ",
    "manifest-grade provenance, and Bloch content labels. Cookbooks ",
    "(cookbook_list / cookbook_get) and estate skill records (skill_list / ",
    "skill_get) are catalogue citizens on the same law, and link_catalog is ",
    "the cross-server link map.\n",
    "Validate with template_validate; resolve only clothing-family templates ",
    "with template_resolve (id plus a body-parameters/1 document) \u{2014} other ",
    "families refuse by name (BDR-RESOLVE-UNSUPPORTED).\n",
    "Enrol only through template_enrol, with manifest-grade provenance ",
    "(source_workflow, record, date) and a Bloch content label (nsfw | ",
    "nsfw-pure | sfw): no provenance, no enrolment. Enrolment is the only ",
    "write; every other tool is a read.\n",
    "If the material is not NTRanch catalogue material, do not call boudoir ",
    "at all. Cookbooks are served as data and never executed here, and a link ",
    "grants no authority.\n",
    "Read every refusal by name \u{2014} BDR-PENDING, BDR-FREEZE, BDR-PROVENANCE, ",
    "BDR-FORMAT \u{2014} and stop: a pending entry is an honestly listed slot whose ",
    "source workflow has not landed, and a tampered freeze is a refusal, ",
    "never a warning.\n",
    "NSFW-pure content lives here and never crosses to the SFW side."
);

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

/// The read profile (capability doc section 3): the nine
/// pure reads / deterministic computations.
fn read_annotations() -> ToolAnnotations {
    ToolAnnotations::from_raw(None, Some(true), Some(false), Some(true), Some(false))
}

/// The write profile (capability doc section 3):
/// `template_enrol`, the surface's sole write — additive
/// only, not idempotent (a blind retry meets the
/// duplicate refusal), closed world.
fn write_annotations() -> ToolAnnotations {
    ToolAnnotations::from_raw(None, Some(false), Some(false), Some(false), Some(false))
}

/// One entry of a full summary listing (the `entry_summary`
/// shape in `tools.rs`): the freeze hash is null on a
/// pending entry, so its type admits null.
fn entry_summary_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "id": {"type": "string"},
            "family": {"type": "string"},
            "format": {"type": "string"},
            "sha256": {"type": ["string", "null"]},
            "content_label": {"enum": ["nsfw", "nsfw-pure", "sfw"]},
            "status": {"type": "string"},
            "provenance": {},
            "pending_source": {"type": ["string", "null"]}
        },
        "required": ["id", "family", "format", "content_label", "status"]
    })
}

/// The freeze-verified fetch shape (`catalogue_get` and,
/// through `get_by_format`, `cookbook_get` / `skill_get`):
/// the document body stays an open object — it is governed
/// by its family's own format law, not by this schema.
fn fetch_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "id": {"type": "string"},
            "family": {"type": "string"},
            "format": {"type": "string"},
            "sha256": {"type": ["string", "null"]},
            "content_label": {"enum": ["nsfw", "nsfw-pure", "sfw"]},
            "provenance": {},
            "document": {"type": "object"}
        },
        "required": ["id", "sha256", "document"]
    })
}

/// Declare one tool's `outputSchema`, pinned from its
/// handler's actual return in `tools.rs` (capability doc
/// section 5, corrected where the doc's sketch diverged
/// from the return: `template_enrol` reports
/// `freeze_sha256`, and `link_catalog` returns `links`,
/// not `entries`).
fn output_schema_for(name: &str) -> serde_json::Map<String, Value> {
    let summary = entry_summary_schema();
    let schema = match name {
        "catalogue_list" => json!({
            "type": "object",
            "properties": {
                "count": {"type": "integer"},
                "mode": {"enum": ["index", "full"]},
                "entries": {"type": "array", "items": summary}
            },
            "required": ["count", "entries"]
        }),
        "catalogue_get" | "cookbook_get" | "skill_get" => fetch_schema(),
        "cookbook_list" | "skill_list" => json!({
            "type": "object",
            "properties": {
                "count": {"type": "integer"},
                "entries": {"type": "array", "items": summary}
            },
            "required": ["count", "entries"]
        }),
        "template_validate" => json!({
            "type": "object",
            "properties": {
                "id": {"type": "string"},
                "format": {"type": "string"},
                "family": {"type": "string"},
                "freeze_sha256": {"type": "string"},
                "valid": {"const": true}
            },
            "required": ["id", "freeze_sha256", "valid"]
        }),
        "template_enrol" => json!({
            "type": "object",
            "properties": {
                "id": {"type": "string"},
                "family": {"type": "string"},
                "format": {"type": "string"},
                "freeze_sha256": {"type": "string"},
                "status": {"const": "enrolled"},
                "fulfilled_pending": {"type": "boolean"}
            },
            "required": ["id", "freeze_sha256", "status"]
        }),
        // The resolved document itself: a loose envelope —
        // the garment formats have their own law in
        // FORMATS.md and are not duplicated here.
        "template_resolve" => json!({
            "type": "object",
            "properties": {
                "format": {"enum": ["resolved-garment/1", "resolved-hair/1"]},
                "template": {"type": "object"},
                "body": {"type": "object"},
                "parameters": {"type": "object"}
            },
            "required": ["format", "template", "body"]
        }),
        "link_catalog" => json!({
            "type": "object",
            "properties": {
                "count": {"type": "integer"},
                "links": {"type": "array", "items": {
                    "type": "object",
                    "properties": {
                        "id": {"type": "string"},
                        "sha256": {"type": ["string", "null"]},
                        "content_label": {"enum": ["nsfw", "nsfw-pure", "sfw"]},
                        "document": {"type": "object"}
                    },
                    "required": ["id", "document"]
                }}
            },
            "required": ["count", "links"]
        }),
        other => panic!("no output schema pinned for tool `{other}`"),
    };
    schema
        .as_object()
        .cloned()
        .expect("output schemas are objects")
}

/// The tool catalog: hand-written raw schemas (no
/// schemars), one entry per tool in `tools::dispatch`.
/// Every tool carries its section-3 annotation profile
/// and its section-5 `outputSchema`.
fn tool_definitions() -> Vec<Tool> {
    let specs: Vec<(&str, &str, serde_json::Map<String, Value>)> = vec![
        (
            "catalogue_list",
            "List catalogue entries. `mode: \"index\"` (default): routing index (id, family, format, Bloch content label, status). `mode: \"full\"`: summaries (freeze hash, provenance, pending source). Optional `family` filter: clothing | expression | character-spec | interaction | evidence | cookbook | skill.",
            schema(&[("family", s()), ("mode", s())], &[]),
        ),
        (
            "catalogue_get",
            "Fetch one enrolled template by id, freeze-verified against the manifest. Pending refused by name (BDR-PENDING); tampered refused (BDR-FREEZE).",
            schema(&[("id", s())], &["id"]),
        ),
        (
            "template_validate",
            "Validate a template under its family's law (field-strict envelope, provenance, bounds); report its freeze hash. Pass `document`, or `id` for an enrolled entry.",
            schema(&[("document", o()), ("id", s())], &[]),
        ),
        (
            "template_resolve",
            "Bind an enrolled clothing-family template to a body-parameters/1 document, optional assignment applied; emits resolved-garment/1 | resolved-hair/1. Pure, deterministic; other families refuse by name (BDR-RESOLVE-UNSUPPORTED).",
            schema(
                &[("id", s()), ("body", o()), ("assignment", o())],
                &["id", "body"],
            ),
        ),
        (
            "template_enrol",
            "Governed enrolment: validate a template, compute its freeze hash, catalogue it. Requires manifest-grade provenance (source_workflow, record, date) and a Bloch label (nsfw | nsfw-pure | sfw); unprovenanced refused (BDR-PROVENANCE). Fulfils a pending slot of the same id/family.",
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
            "Fetch one enrolled cookbook by id, freeze-verified against the manifest. Served as data, NEVER executed here; clients execute steps via target servers under their own gates. Non-cookbook id refused (BDR-FORMAT).",
            schema(&[("id", s())], &["id"]),
        ),
        (
            "skill_list",
            "List enrolled skill records (estate skill documents held as catalogue citizens): id, format, freeze hash, provenance, Bloch content label, status.",
            schema(&[], &[]),
        ),
        (
            "skill_get",
            "Fetch one enrolled skill record by id, freeze-verified — title, trigger/scope summary, dependencies, body; served as data. Non-skill id refused by name (BDR-FORMAT).",
            schema(&[("id", s())], &["id"]),
        ),
        (
            "link_catalog",
            "Cross-server link map: every enrolled, freeze-verified link record — kind, namespace, role, tool groups. Optional `kind` filter: mcp-server | app | downstream-reference. Descriptive only — grants no authority, performs no call.",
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
            tool.annotations = Some(if name == "template_enrol" {
                write_annotations()
            } else {
                read_annotations()
            });
            tool.output_schema = Some(Arc::new(output_schema_for(name)));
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

    /// No prompts exist: an empty list is the truthful
    /// answer, not `-32601` (capability doc section 6,
    /// gap 4). The `prompts` capability stays undeclared.
    async fn list_prompts(
        &self,
        _request: Option<PaginatedRequestParams>,
        _context: RequestContext<RoleServer>,
    ) -> Result<ListPromptsResult, ErrorData> {
        Ok(ListPromptsResult::default())
    }

    /// No resource templates exist (the one resource is a
    /// fixed URI): an empty list, not `-32601`.
    async fn list_resource_templates(
        &self,
        _request: Option<PaginatedRequestParams>,
        _context: RequestContext<RoleServer>,
    ) -> Result<ListResourceTemplatesResult, ErrorData> {
        Ok(ListResourceTemplatesResult::default())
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
            Ok(Ok(payload)) => {
                // The payload is already a structured value;
                // mirror it as structuredContent alongside the
                // pretty text (capability doc section 5).
                let mut result = CallToolResult::success(vec![ContentBlock::text(
                    serde_json::to_string_pretty(&payload).unwrap_or_default(),
                )]);
                result.structured_content = Some(payload);
                Ok(result.into())
            }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn instructions_match_the_capability_doc_counts() {
        // docs/capabilities.md section 1: 1,454 chars
        // total, first line 202 (ceiling 250).
        assert_eq!(INSTRUCTIONS.chars().count(), 1_454);
        let first = INSTRUCTIONS.lines().next().expect("first line");
        assert_eq!(first.chars().count(), 202);
    }

    #[test]
    fn every_tool_carries_its_annotation_profile() {
        let tools = tool_definitions();
        assert_eq!(tools.len(), 10);
        for tool in &tools {
            let a = tool.annotations.as_ref().expect("annotations set");
            assert_eq!(a.open_world_hint, Some(false), "{}", tool.name);
            assert_eq!(a.destructive_hint, Some(false), "{}", tool.name);
            if tool.name.as_ref() == "template_enrol" {
                assert_eq!(a.read_only_hint, Some(false));
                assert_eq!(a.idempotent_hint, Some(false));
            } else {
                assert_eq!(a.read_only_hint, Some(true), "{}", tool.name);
                assert_eq!(a.idempotent_hint, Some(true), "{}", tool.name);
            }
        }
    }

    #[test]
    fn tools_list_payload_stays_on_the_diet() {
        // Token diet (2026-12-23): the bare tools/list payload is
        // budgeted at 2,500 tokens on the conformance instrument
        // (cl100k_base over `json.dumps(tools)`). Before the diet:
        // 9,381 bytes / 2,561 tokens. After: 8,834 bytes / 2,462
        // tokens (live probe of the deployed binary). This test
        // pins the achieved size so the diet cannot silently
        // regrow: compact serialized bytes of the served tool
        // array and total description chars, both measured on
        // the Rust side (compact serde output runs shorter than
        // the instrument's spaced, ascii-escaped dumps).
        let tools = tool_definitions();
        assert_eq!(tools.len(), 10);
        let values: Vec<Value> = tools
            .iter()
            .map(|t| serde_json::to_value(t).expect("tool serializes"))
            .collect();
        let bytes = serde_json::to_string(&values).expect("array serializes").len();
        assert!(bytes <= 8_800, "tools/list compact bytes regrew: {bytes}");
        let desc_chars: usize = tools
            .iter()
            .map(|t| t.description.as_ref().map_or(0, |d| d.chars().count()))
            .sum();
        assert!(
            desc_chars <= 2_050,
            "description prose regrew: {desc_chars} chars"
        );
    }

    #[test]
    fn every_tool_declares_an_output_schema() {
        for tool in tool_definitions() {
            let schema = tool.output_schema.as_ref().expect("outputSchema set");
            assert_eq!(schema.get("type"), Some(&json!("object")), "{}", tool.name);
        }
    }
}
