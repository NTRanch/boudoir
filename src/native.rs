//! Validators for boudoir's native template families —
//! the formats born in today's NSFW workflows rather than
//! in the garment programme:
//!
//! - `expression-template/1` — the Fac_ panel algebra
//!   (measured key-to-key relations from the
//!   panel-completion cure).
//! - `character-spec-template/1` — the foundry
//!   spec-of-record skeleton + governed fill classes
//!   (torogao-canon-gap). The skeleton and fill law are
//!   the template; a girl's filled spec is an instance
//!   and is never valid here as a template.
//! - `interaction-template/1` — interaction entry
//!   structure (the Kama catalogue's entry schema, its
//!   naming ruling, and its D-1144 source law).
//! - `evidence-template/1` — measurement/evidence class
//!   tables in the one-import defaults-table pattern.
//!
//! Every native document is field-strict and carries
//! manifest-grade provenance: `{source_workflow, record,
//! date}`, all non-empty. Missing or thin provenance is
//! refused by name (`BDR-PROVENANCE`) — the same law the
//! enrolment path enforces.

use serde_json::{Map, Value};

use crate::canonical::{sha256_hex, to_canonical_json};
use crate::error::{BdrError, BdrResult};

/// The catalogue family a format belongs to.
pub fn family_of(format: &str) -> Option<&'static str> {
    match format {
        "garment-template/1" | "hair-template/1" => Some("clothing"),
        "expression-template/1" => Some("expression"),
        "character-spec-template/1" => Some("character-spec"),
        "interaction-template/1" => Some("interaction"),
        "evidence-template/1" => Some("evidence"),
        _ => None,
    }
}

/// A validated native document, kept as its source value.
pub struct NativeDoc {
    pub document: Value,
    pub id: String,
    pub format: String,
    pub family: &'static str,
}

impl NativeDoc {
    pub fn freeze_sha256(&self) -> String {
        sha256_hex(to_canonical_json(&self.document).as_bytes())
    }
}

/// Read manifest-grade provenance: an object with exactly
/// the fields `source_workflow`, `record`, `date`, each a
/// non-empty string. Anything thinner is `BDR-PROVENANCE`.
pub fn read_provenance(value: &Value, ctx: &str) -> BdrResult<()> {
    let obj = value
        .as_object()
        .ok_or_else(|| BdrError::provenance(format!("{ctx}: provenance must be an object")))?;
    // Every provenance defect carries BDR-PROVENANCE —
    // the refusal is named for what is missing, not for
    // the field machinery that noticed it.
    exact_fields(obj, &["source_workflow", "record", "date"], ctx)
        .map_err(|e| BdrError::provenance(e.message))?;
    for field in ["source_workflow", "record", "date"] {
        let text = obj.get(field).and_then(Value::as_str).ok_or_else(|| {
            BdrError::provenance(format!("{ctx}: provenance.{field} must be a string"))
        })?;
        if text.trim().is_empty() {
            return Err(BdrError::provenance(format!(
                "{ctx}: provenance.{field} must be non-empty"
            )));
        }
    }
    Ok(())
}

pub(crate) fn exact_fields(obj: &Map<String, Value>, allowed: &[&str], ctx: &str) -> BdrResult<()> {
    for key in obj.keys() {
        if !allowed.contains(&key.as_str()) {
            return Err(BdrError::field(format!("{ctx}: unknown field `{key}`")));
        }
    }
    for field in allowed {
        if !obj.contains_key(*field) {
            return Err(BdrError::field(format!("{ctx}: missing field `{field}`")));
        }
    }
    Ok(())
}

fn req_str<'a>(obj: &'a Map<String, Value>, field: &str, ctx: &str) -> BdrResult<&'a str> {
    let text = obj
        .get(field)
        .and_then(Value::as_str)
        .ok_or_else(|| BdrError::field(format!("{ctx}: `{field}` must be a string")))?;
    if text.trim().is_empty() {
        return Err(BdrError::field(format!(
            "{ctx}: `{field}` must be non-empty"
        )));
    }
    Ok(text)
}

fn req_obj<'a>(
    obj: &'a Map<String, Value>,
    field: &str,
    ctx: &str,
) -> BdrResult<&'a Map<String, Value>> {
    obj.get(field)
        .and_then(Value::as_object)
        .ok_or_else(|| BdrError::field(format!("{ctx}: `{field}` must be an object")))
}

fn req_arr<'a>(obj: &'a Map<String, Value>, field: &str, ctx: &str) -> BdrResult<&'a Vec<Value>> {
    let arr = obj
        .get(field)
        .and_then(Value::as_array)
        .ok_or_else(|| BdrError::field(format!("{ctx}: `{field}` must be an array")))?;
    if arr.is_empty() {
        return Err(BdrError::field(format!(
            "{ctx}: `{field}` must be non-empty"
        )));
    }
    Ok(arr)
}

fn str_arr(value: &Value, ctx: &str) -> BdrResult<Vec<String>> {
    let arr = value
        .as_array()
        .ok_or_else(|| BdrError::field(format!("{ctx}: must be an array of strings")))?;
    if arr.is_empty() {
        return Err(BdrError::field(format!("{ctx}: must be non-empty")));
    }
    let mut out = Vec::new();
    for item in arr {
        let text = item
            .as_str()
            .ok_or_else(|| BdrError::field(format!("{ctx}: entries must be strings")))?;
        if text.trim().is_empty() {
            return Err(BdrError::field(format!("{ctx}: entries must be non-empty")));
        }
        out.push(text.to_string());
    }
    Ok(out)
}

/// The shared envelope: format / id / version / provenance.
fn envelope(document: &Value) -> BdrResult<(String, String, &'static str)> {
    let obj = document
        .as_object()
        .ok_or_else(|| BdrError::field("document must be a JSON object".to_string()))?;
    let format = obj
        .get("format")
        .and_then(Value::as_str)
        .ok_or_else(|| BdrError::field("document: `format` must be a string".to_string()))?
        .to_string();
    let family = family_of(&format)
        .ok_or_else(|| BdrError::format(format!("document: unknown format `{format}`")))?;
    let id = req_str(obj, "id", "document")?.to_string();
    let version = obj
        .get("version")
        .and_then(Value::as_u64)
        .filter(|v| *v >= 1)
        .ok_or_else(|| {
            BdrError::field("document: `version` must be an integer >= 1".to_string())
        })?;
    let _ = version;
    let provenance = obj
        .get("provenance")
        .ok_or_else(|| BdrError::provenance("document: missing `provenance`".to_string()))?;
    read_provenance(provenance, "document")?;
    Ok((format, id, family))
}

fn validate_expression(document: &Value) -> BdrResult<()> {
    let obj = document.as_object().expect("envelope checked object");
    exact_fields(
        obj,
        &[
            "format",
            "id",
            "version",
            "provenance",
            "panel",
            "relations",
        ],
        "expression-template",
    )?;
    req_str(obj, "panel", "expression-template")?;
    let relations = req_arr(obj, "relations", "expression-template")?;
    for (i, relation) in relations.iter().enumerate() {
        let ctx = format!("expression-template.relations[{i}]");
        let rel = relation
            .as_object()
            .ok_or_else(|| BdrError::field(format!("{ctx}: must be an object")))?;
        exact_fields(
            rel,
            &["key", "kind", "terms", "detail", "evidence", "flags"],
            &ctx,
        )?;
        req_str(rel, "key", &ctx)?;
        let kind = req_str(rel, "kind", &ctx)?;
        if !["linear", "slide", "planar-map", "composite"].contains(&kind) {
            return Err(BdrError::field(format!(
                "{ctx}: unknown relation kind `{kind}`"
            )));
        }
        req_str(rel, "detail", &ctx)?;
        req_str(rel, "evidence", &ctx)?;
        let terms = rel
            .get("terms")
            .and_then(Value::as_array)
            .ok_or_else(|| BdrError::field(format!("{ctx}: `terms` must be an array")))?;
        if kind == "linear" && terms.is_empty() {
            return Err(BdrError::field(format!(
                "{ctx}: a linear relation needs at least one term"
            )));
        }
        for (j, term) in terms.iter().enumerate() {
            let tctx = format!("{ctx}.terms[{j}]");
            let term = term
                .as_object()
                .ok_or_else(|| BdrError::field(format!("{tctx}: must be an object")))?;
            exact_fields(term, &["key", "coefficient"], &tctx)?;
            req_str(term, "key", &tctx)?;
            if term.get("coefficient").and_then(Value::as_f64).is_none() {
                return Err(BdrError::field(format!(
                    "{tctx}: `coefficient` must be a number"
                )));
            }
        }
        // Flags may be empty (most relations carry none);
        // they must still be an array of strings.
        let flags = rel
            .get("flags")
            .and_then(Value::as_array)
            .ok_or_else(|| BdrError::field(format!("{ctx}: `flags` must be an array")))?;
        for flag in flags {
            if !flag.is_string() {
                return Err(BdrError::field(format!(
                    "{ctx}: `flags` entries must be strings"
                )));
            }
        }
    }
    Ok(())
}

fn validate_character_spec(document: &Value) -> BdrResult<()> {
    let obj = document.as_object().expect("envelope checked object");
    exact_fields(
        obj,
        &[
            "format",
            "id",
            "version",
            "provenance",
            "surface",
            "fill_classes",
            "refusals",
        ],
        "character-spec-template",
    )?;
    let surface = req_arr(obj, "surface", "character-spec-template")?;
    for (i, entry) in surface.iter().enumerate() {
        let ctx = format!("character-spec-template.surface[{i}]");
        let entry = entry
            .as_object()
            .ok_or_else(|| BdrError::field(format!("{ctx}: must be an object")))?;
        exact_fields(entry, &["name", "class"], &ctx)?;
        req_str(entry, "name", &ctx)?;
        req_str(entry, "class", &ctx)?;
    }
    let classes = req_arr(obj, "fill_classes", "character-spec-template")?;
    for (i, entry) in classes.iter().enumerate() {
        let ctx = format!("character-spec-template.fill_classes[{i}]");
        let entry = entry
            .as_object()
            .ok_or_else(|| BdrError::field(format!("{ctx}: must be an object")))?;
        exact_fields(entry, &["class", "rule"], &ctx)?;
        req_str(entry, "class", &ctx)?;
        req_str(entry, "rule", &ctx)?;
    }
    let refusals = obj.get("refusals").expect("field present").clone();
    str_arr(&refusals, "character-spec-template.refusals")?;
    Ok(())
}

fn validate_interaction(document: &Value) -> BdrResult<()> {
    let obj = document.as_object().expect("envelope checked object");
    exact_fields(
        obj,
        &[
            "format",
            "id",
            "version",
            "provenance",
            "entry_schema",
            "naming_ruling",
            "source_law",
        ],
        "interaction-template",
    )?;
    let schema = req_obj(obj, "entry_schema", "interaction-template")?;
    exact_fields(
        schema,
        &["entry_fields", "template_block", "rating_fields"],
        "interaction-template.entry_schema",
    )?;
    for field in ["entry_fields", "template_block", "rating_fields"] {
        str_arr(
            schema.get(field).expect("field present"),
            &format!("interaction-template.entry_schema.{field}"),
        )?;
    }
    req_str(obj, "naming_ruling", "interaction-template")?;
    req_str(obj, "source_law", "interaction-template")?;
    Ok(())
}

fn validate_evidence(document: &Value) -> BdrResult<()> {
    let obj = document.as_object().expect("envelope checked object");
    exact_fields(
        obj,
        &[
            "format",
            "id",
            "version",
            "provenance",
            "classes",
            "total",
            "source_table",
        ],
        "evidence-template",
    )?;
    let classes = req_arr(obj, "classes", "evidence-template")?;
    let mut sum: u64 = 0;
    for (i, entry) in classes.iter().enumerate() {
        let ctx = format!("evidence-template.classes[{i}]");
        let entry = entry
            .as_object()
            .ok_or_else(|| BdrError::field(format!("{ctx}: must be an object")))?;
        exact_fields(entry, &["class", "count", "rule"], &ctx)?;
        req_str(entry, "class", &ctx)?;
        req_str(entry, "rule", &ctx)?;
        let count = entry.get("count").and_then(Value::as_u64).ok_or_else(|| {
            BdrError::field(format!("{ctx}: `count` must be a non-negative integer"))
        })?;
        sum += count;
    }
    let total = obj.get("total").and_then(Value::as_u64).ok_or_else(|| {
        BdrError::field("evidence-template: `total` must be an integer".to_string())
    })?;
    if sum != total {
        return Err(BdrError::field(format!(
            "evidence-template: class counts sum to {sum}, `total` says {total}"
        )));
    }
    let table = req_obj(obj, "source_table", "evidence-template")?;
    exact_fields(table, &["path", "sha256"], "evidence-template.source_table")?;
    req_str(table, "path", "evidence-template.source_table")?;
    let sha = req_str(table, "sha256", "evidence-template.source_table")?;
    if sha.len() != 64 || !sha.chars().all(|c| c.is_ascii_hexdigit()) {
        return Err(BdrError::field(
            "evidence-template.source_table: `sha256` must be 64 hex characters".to_string(),
        ));
    }
    Ok(())
}

/// Validate a native-family document (anything but the
/// clothing family, which `garment.rs` owns).
pub fn validate_document(document: &Value) -> BdrResult<NativeDoc> {
    let (format, id, family) = envelope(document)?;
    match format.as_str() {
        "expression-template/1" => validate_expression(document)?,
        "character-spec-template/1" => validate_character_spec(document)?,
        "interaction-template/1" => validate_interaction(document)?,
        "evidence-template/1" => validate_evidence(document)?,
        other => {
            return Err(BdrError::format(format!(
                "`{other}` is not a native boudoir format"
            )));
        }
    }
    Ok(NativeDoc {
        document: document.clone(),
        id,
        format,
        family,
    })
}
