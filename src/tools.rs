//! Tool dispatch: the five catalogue tools over the
//! store. Pure argument checking lives here; all domain
//! law lives in `catalogue.rs`, `garment.rs`, and
//! `native.rs`.
//!
//! Failure taxonomy (fleet-wide): malformed arguments are
//! params failures (`is_params`, surfaced as `-32602`);
//! domain refusals carry their stable code (`BDR-*` for
//! boudoir's own law, `GTM-*` for the clothing family's
//! contract law) as `isError` content.

use serde_json::{Map, Value, json};

use crate::catalogue::{FAMILIES, Store, validate_family_document};
use crate::error::BdrError;
use crate::garment::{self, Body, Template};

#[derive(Debug)]
pub struct Failure {
    pub code: &'static str,
    pub message: String,
    pub is_params: bool,
}

impl Failure {
    fn params(message: String) -> Failure {
        Failure {
            code: "BDR-PARAMS",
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

impl From<BdrError> for Failure {
    fn from(e: BdrError) -> Failure {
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

fn entry_summary(entry: &crate::catalogue::Entry) -> Value {
    json!({
        "id": entry.id,
        "family": entry.family,
        "format": entry.format,
        "sha256": entry.sha256,
        "content_label": entry.content_label,
        "status": entry.status,
        "provenance": entry.provenance,
        "pending_source": entry.pending_source,
    })
}

fn catalogue_list(store: &Store, args: &Map<String, Value>) -> ToolResult {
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
            Some(f.to_string())
        }
    };
    let entries: Vec<Value> = store
        .entries()
        .iter()
        .filter(|e| family.as_deref().is_none_or(|f| e.family == f))
        .map(entry_summary)
        .collect();
    Ok(json!({"count": entries.len(), "entries": entries}))
}

fn catalogue_get(store: &Store, args: &Map<String, Value>) -> ToolResult {
    let id = req_string(args, "id")?;
    let (entry, document) = store.get_document(&id)?;
    Ok(json!({
        "id": entry.id,
        "family": entry.family,
        "format": entry.format,
        "sha256": entry.sha256,
        "content_label": entry.content_label,
        "provenance": entry.provenance,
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
        let (entry, document) = store.get_document(&id)?;
        let (_, format, family) = validate_family_document(&document)?;
        store.validate_instance(&document)?;
        return Ok(json!({
            "id": id,
            "format": format,
            "family": family,
            "freeze_sha256": entry.sha256,
            "valid": true,
        }));
    }
    let document = args.get("document").expect("checked above").clone();
    let (id, format, family) = validate_family_document(&document)?;
    store.validate_instance(&document)?;
    Ok(json!({
        "id": id,
        "format": format,
        "family": family,
        "freeze_sha256": crate::native::freeze_of(&document),
        "valid": true,
    }))
}

fn template_resolve(store: &Store, args: &Map<String, Value>) -> ToolResult {
    let id = req_string(args, "id")?;
    let body_value = args
        .get("body")
        .cloned()
        .ok_or_else(|| Failure::params("argument `body` is required".to_string()))?;
    let assignment: Map<String, Value> = match args.get("assignment") {
        None | Some(Value::Null) => Map::new(),
        Some(v) => v.as_object().cloned().ok_or_else(|| {
            Failure::params("argument `assignment` must be an object".to_string())
        })?,
    };
    let (entry, document) = store.get_document(&id)?;
    if entry.family != "clothing" {
        return Err(Failure::domain(
            "BDR-RESOLVE-UNSUPPORTED",
            format!(
                "entry `{id}` is family `{}`; resolve binds the clothing family's measurement law — other families resolve in their own tooling",
                entry.family
            ),
        ));
    }
    let template =
        Template::from_value(&document).map_err(|e| Failure::domain(e.code, e.message))?;
    let body = Body::from_value(&body_value).map_err(|e| Failure::domain(e.code, e.message))?;
    let resolved = garment::resolve(&template, &body, &assignment)
        .map_err(|e| Failure::domain(e.code, e.message))?;
    Ok(resolved)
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
    Ok(json!({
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
