//! Tool dispatch: the ten tools over the store — the
//! five catalogue tools, the cookbook pair, the skill
//! pair, and the link catalogue. Pure argument checking
//! lives here; all domain law lives in `catalogue.rs`,
//! `garment.rs`, and `native.rs`.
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

/// The two `catalogue_list` views. `Index` is the default:
/// the compact routing view (identity + routing fields
/// only — no freeze hash, no provenance; the full entry is
/// one `catalogue_get` away). `Full` is the historical
/// summary listing, byte-for-byte unchanged.
#[derive(Clone, Copy, PartialEq, Eq)]
enum ListMode {
    Index,
    Full,
}

fn list_mode(args: &Map<String, Value>) -> Result<ListMode, Failure> {
    match args.get("mode") {
        None | Some(Value::Null) => Ok(ListMode::Index),
        Some(Value::String(m)) if m == "index" => Ok(ListMode::Index),
        Some(Value::String(m)) if m == "full" => Ok(ListMode::Full),
        Some(Value::String(m)) => Err(Failure::params(format!(
            "unknown mode `{m}`; modes are: index, full"
        ))),
        Some(_) => Err(Failure::params(
            "argument `mode` must be a string".to_string(),
        )),
    }
}

fn entry_index(entry: &crate::catalogue::Entry) -> Value {
    json!({
        "id": entry.id,
        "family": entry.family,
        "format": entry.format,
        "content_label": entry.content_label,
        "status": entry.status,
    })
}

fn catalogue_list(store: &Store, args: &Map<String, Value>) -> ToolResult {
    let mode = list_mode(args)?;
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
    let filtered = store
        .entries()
        .iter()
        .filter(|e| family.as_deref().is_none_or(|f| e.family == f));
    match mode {
        ListMode::Full => {
            let entries: Vec<Value> = filtered.map(entry_summary).collect();
            Ok(json!({"count": entries.len(), "entries": entries}))
        }
        ListMode::Index => {
            let entries: Vec<Value> = filtered.map(entry_index).collect();
            Ok(json!({"count": entries.len(), "mode": "index", "entries": entries}))
        }
    }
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

/// List the entries of one format — the per-kind list
/// surface (cookbooks, skills) over the same store the
/// catalogue tools read.
fn list_by_format(store: &Store, format: &str) -> ToolResult {
    let entries: Vec<Value> = store
        .entries()
        .iter()
        .filter(|e| e.format == format)
        .map(entry_summary)
        .collect();
    Ok(json!({"count": entries.len(), "entries": entries}))
}

/// Fetch one entry of an expected format, freeze-verified.
/// An entry of any other format refuses by name
/// (`BDR-FORMAT`): a cookbook id is not a skill id, and
/// neither is a template id.
fn get_by_format(store: &Store, args: &Map<String, Value>, format: &str, kind: &str) -> ToolResult {
    let id = req_string(args, "id")?;
    let entry = store.get_entry(&id).ok_or_else(|| {
        Failure::domain("BDR-NOTFOUND", format!("no catalogue entry with id `{id}`"))
    })?;
    if entry.format != format {
        return Err(Failure::domain(
            "BDR-FORMAT",
            format!(
                "entry `{id}` is format `{}`, not `{format}` — it is not a {kind}",
                entry.format
            ),
        ));
    }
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

fn cookbook_list(store: &Store, _args: &Map<String, Value>) -> ToolResult {
    list_by_format(store, "cookbook/1")
}

fn cookbook_get(store: &Store, args: &Map<String, Value>) -> ToolResult {
    // Served, never executed: the cookbook is a
    // declarative plan returned as data. There is no
    // run path in this server, by format law.
    get_by_format(store, args, "cookbook/1", "cookbook")
}

fn skill_list(store: &Store, _args: &Map<String, Value>) -> ToolResult {
    list_by_format(store, "skill-record/1")
}

fn skill_get(store: &Store, args: &Map<String, Value>) -> ToolResult {
    get_by_format(store, args, "skill-record/1", "skill record")
}

/// The cross-server link map: every enrolled link
/// record, freeze-verified, optionally filtered by
/// kind. Descriptive only — a link grants no authority
/// and performs no call.
fn link_catalog(store: &Store, args: &Map<String, Value>) -> ToolResult {
    let kind = match args.get("kind") {
        None | Some(Value::Null) => None,
        Some(v) => {
            let k = v
                .as_str()
                .ok_or_else(|| Failure::params("argument `kind` must be a string".to_string()))?;
            if !crate::native::LINK_KINDS.contains(&k) {
                return Err(Failure::params(format!(
                    "unknown link kind `{k}`; kinds are: {}",
                    crate::native::LINK_KINDS.join(", ")
                )));
            }
            Some(k.to_string())
        }
    };
    let mut links: Vec<Value> = Vec::new();
    for entry in store
        .entries()
        .iter()
        .filter(|e| e.format == "link-record/1")
    {
        let (entry, document) = store.get_document(&entry.id)?;
        if kind
            .as_deref()
            .is_some_and(|k| document.get("kind").and_then(Value::as_str) != Some(k))
        {
            continue;
        }
        links.push(json!({
            "id": entry.id,
            "sha256": entry.sha256,
            "content_label": entry.content_label,
            "document": document,
        }));
    }
    Ok(json!({"count": links.len(), "links": links}))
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
        "cookbook_list" => cookbook_list(store, args),
        "cookbook_get" => cookbook_get(store, args),
        "skill_list" => skill_list(store, args),
        "skill_get" => skill_get(store, args),
        "link_catalog" => link_catalog(store, args),
        other => Err(Failure::params(format!("unknown tool `{other}`"))),
    }
}
