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
//! V2 (Owner ruling 2026-12-01) adds the instance kinds —
//! the documents authored *against* an enrolled
//! structure, refused by V1's taxonomy for having no
//! kind of their own:
//!
//! - `expression-adaptation/1` — a per-girl Fac_ panel
//!   subset: names its base expression template by id +
//!   freeze and carries a delta only (additions /
//!   removals / deviations) against that base.
//! - `interaction-entry/1` — a Kama catalogue entry,
//!   validated against the enrolled entry structure
//!   (`kama-entry-structure`), its fields verbatim, its
//!   source catalogue pinned by freeze.
//! - `interaction-scene-template/1` — a filled scene
//!   template under the MoonDeep interaction standard:
//!   the standard's own field law (its `format` name in
//!   the standard's dialect collided with the entry-
//!   structure kind's, so the filled kind carries its
//!   own name here), its freeze carried in a
//!   `freeze_hash` field that is omitted from the
//!   hashed form — the standard's own discipline.
//!
//! Instance law is two-pass. The intrinsic pass (this
//! module) checks the document's own shape. The
//! relational pass (`validate_instance_against_base`,
//! driven by the store, which alone can resolve names)
//! checks it against its enrolled base: an instance
//! enrols only against an already-enrolled structure,
//! and a base whose freeze differs from the one the
//! instance names is a refusal (`BDR-FREEZE`) — the
//! level-record founding rule, applied at home.
//!
//! Every native document is field-strict and carries
//! manifest-grade provenance: `{source_workflow, record,
//! date}`, all non-empty. Missing or thin provenance is
//! refused by name (`BDR-PROVENANCE`) — the same law the
//! enrolment path enforces. The one exception is the
//! scene kind, whose in-document `provenance` is the
//! interaction standard's own dialect (validated
//! against the standard relationally); its manifest-
//! grade provenance rides the enrolment argument, as
//! the clothing family's does.

use serde_json::{Map, Value};

use crate::canonical::{sha256_hex, to_canonical_json};
use crate::error::{BdrError, BdrResult};

/// The catalogue family a format belongs to.
pub fn family_of(format: &str) -> Option<&'static str> {
    match format {
        "garment-template/1" | "hair-template/1" => Some("clothing"),
        "expression-template/1" | "expression-adaptation/1" => Some("expression"),
        "character-spec-template/1" => Some("character-spec"),
        "interaction-template/1" | "interaction-entry/1" | "interaction-scene-template/1" => {
            Some("interaction")
        }
        "evidence-template/1" => Some("evidence"),
        _ => None,
    }
}

/// The V2 instance kinds: documents whose law is
/// relational — each names a base structure in a
/// `base_template` reference and is meaningless (and
/// unenrollable) without it.
pub fn is_instance_format(format: &str) -> bool {
    matches!(
        format,
        "expression-adaptation/1" | "interaction-entry/1" | "interaction-scene-template/1"
    )
}

/// The freeze hash of a document under its kind's law.
/// Every kind freezes over its whole canonical form
/// except the scene kind, whose `freeze_hash` field is
/// omitted from the hashed form (see the module docs).
pub fn freeze_of(document: &Value) -> String {
    if document.get("format").and_then(Value::as_str) == Some("interaction-scene-template/1") {
        let mut stripped = document.clone();
        if let Some(obj) = stripped.as_object_mut() {
            obj.remove("freeze_hash");
        }
        return sha256_hex(to_canonical_json(&stripped).as_bytes());
    }
    sha256_hex(to_canonical_json(document).as_bytes())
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
        freeze_of(&self.document)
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
    if format == "interaction-scene-template/1" {
        // The scene kind's in-document provenance is the
        // interaction standard's own dialect (origin_lane
        // / content_label / authored / sources), checked
        // against the enrolled standard in the relational
        // pass. The envelope's law here is presence +
        // object shape; manifest-grade provenance rides
        // the enrolment argument.
        if !provenance.is_object() {
            return Err(BdrError::provenance(
                "document: `provenance` must be an object".to_string(),
            ));
        }
    } else {
        read_provenance(provenance, "document")?;
    }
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

fn req_sha256(obj: &Map<String, Value>, field: &str, ctx: &str) -> BdrResult<String> {
    let text = req_str(obj, field, ctx)?;
    if text.len() != 64 || !text.chars().all(|c| c.is_ascii_hexdigit()) {
        return Err(BdrError::field(format!(
            "{ctx}: `{field}` must be 64 hex characters"
        )));
    }
    Ok(text.to_string())
}

/// A string array that may be empty (a delta's additions
/// or removals legitimately are, e.g. the identity
/// adaptation whose panel *is* the base panel).
fn str_arr_maybe_empty(value: &Value, ctx: &str) -> BdrResult<Vec<String>> {
    let arr = value
        .as_array()
        .ok_or_else(|| BdrError::field(format!("{ctx}: must be an array of strings")))?;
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

/// Unknown-field check without the presence half of
/// `exact_fields` — for documents whose field set has
/// optional members.
fn fields_within(obj: &Map<String, Value>, allowed: &[&str], ctx: &str) -> BdrResult<()> {
    for key in obj.keys() {
        if !allowed.contains(&key.as_str()) {
            return Err(BdrError::field(format!("{ctx}: unknown field `{key}`")));
        }
    }
    Ok(())
}

/// The instance kinds' shared base reference:
/// `{id, format, sha256}` naming an enrolled structure
/// document. Returns (base id, base format, base freeze).
fn read_base_template(
    document: &Value,
    ctx: &str,
    expected_format: &str,
) -> BdrResult<(String, String, String)> {
    let obj = document.as_object().expect("envelope checked object");
    let base = req_obj(obj, "base_template", ctx)?;
    exact_fields(
        base,
        &["id", "format", "sha256"],
        &format!("{ctx}.base_template"),
    )?;
    let base_id = req_str(base, "id", &format!("{ctx}.base_template"))?.to_string();
    let base_format = req_str(base, "format", &format!("{ctx}.base_template"))?.to_string();
    if base_format != expected_format {
        return Err(BdrError::field(format!(
            "{ctx}.base_template: `format` must be `{expected_format}`, got `{base_format}`"
        )));
    }
    let base_sha = req_sha256(base, "sha256", &format!("{ctx}.base_template"))?;
    Ok((base_id, base_format, base_sha))
}

fn validate_expression_adaptation(document: &Value) -> BdrResult<()> {
    let ctx = "expression-adaptation";
    let obj = document.as_object().expect("envelope checked object");
    exact_fields(
        obj,
        &[
            "format",
            "id",
            "version",
            "provenance",
            "base_template",
            "delta",
            "panel",
            "pin",
            "subject",
        ],
        ctx,
    )?;
    read_base_template(document, ctx, "expression-template/1")?;
    let panel = req_str(obj, "panel", ctx)?.to_string();
    req_str(obj, "subject", ctx)?;
    let delta = req_obj(obj, "delta", ctx)?;
    fields_within(
        delta,
        &[
            "added_keys",
            "base_key_count",
            "deviations",
            "inherited_flags",
            "note",
            "panel_key_count",
            "removed_keys",
        ],
        &format!("{ctx}.delta"),
    )?;
    for field in [
        "added_keys",
        "base_key_count",
        "deviations",
        "inherited_flags",
        "panel_key_count",
        "removed_keys",
    ] {
        if !delta.contains_key(field) {
            return Err(BdrError::field(format!(
                "{ctx}.delta: missing field `{field}`"
            )));
        }
    }
    let added = str_arr_maybe_empty(
        delta.get("added_keys").expect("field present"),
        &format!("{ctx}.delta.added_keys"),
    )?;
    let removed = str_arr_maybe_empty(
        delta.get("removed_keys").expect("field present"),
        &format!("{ctx}.delta.removed_keys"),
    )?;
    for (name, keys) in [("added_keys", &added), ("removed_keys", &removed)] {
        let mut seen = std::collections::BTreeSet::new();
        for key in keys {
            if !seen.insert(key.clone()) {
                return Err(BdrError::field(format!(
                    "{ctx}.delta.{name}: duplicate key `{key}`"
                )));
            }
        }
    }
    for key in &added {
        if removed.contains(key) {
            return Err(BdrError::field(format!(
                "{ctx}.delta: key `{key}` is both added and removed"
            )));
        }
        if !key.starts_with(&panel) {
            return Err(BdrError::field(format!(
                "{ctx}.delta.added_keys: key `{key}` does not carry the panel prefix `{panel}`"
            )));
        }
    }
    let count = |field: &str| -> BdrResult<i64> {
        delta
            .get(field)
            .and_then(Value::as_i64)
            .ok_or_else(|| BdrError::field(format!("{ctx}.delta: `{field}` must be an integer")))
    };
    let base_count = count("base_key_count")?;
    let panel_count = count("panel_key_count")?;
    let expected = base_count + added.len() as i64 - removed.len() as i64;
    if panel_count != expected {
        return Err(BdrError::field(format!(
            "{ctx}.delta: `panel_key_count` is {panel_count} but base {base_count} + {} added - {} removed = {expected}",
            added.len(),
            removed.len()
        )));
    }
    let deviations = delta
        .get("deviations")
        .and_then(Value::as_array)
        .ok_or_else(|| BdrError::field(format!("{ctx}.delta: `deviations` must be an array")))?;
    for (i, deviation) in deviations.iter().enumerate() {
        let dctx = format!("{ctx}.delta.deviations[{i}]");
        let deviation = deviation
            .as_object()
            .ok_or_else(|| BdrError::field(format!("{dctx}: must be an object")))?;
        exact_fields(deviation, &["name", "detail", "evidence"], &dctx)?;
        req_str(deviation, "name", &dctx)?;
        req_str(deviation, "detail", &dctx)?;
        req_str(deviation, "evidence", &dctx)?;
    }
    req_str(delta, "inherited_flags", &format!("{ctx}.delta"))?;
    if let Some(note) = delta.get("note")
        && note.as_str().is_none_or(|s| s.trim().is_empty())
    {
        return Err(BdrError::field(format!(
            "{ctx}.delta: `note` must be a non-empty string"
        )));
    }
    let pin = req_obj(obj, "pin", ctx)?;
    fields_within(
        pin,
        &["artefact", "glb_sha256", "pin_target_count"],
        &format!("{ctx}.pin"),
    )?;
    req_str(pin, "artefact", &format!("{ctx}.pin"))?;
    // The pin hash is carried as recorded in the source
    // record — one subset's pin predates the full-hash
    // discipline and carries a recorded prefix, so the
    // law here is a non-empty string, not 64 hex.
    req_str(pin, "glb_sha256", &format!("{ctx}.pin"))?;
    if let Some(target) = pin.get("pin_target_count")
        && target.as_u64().is_none_or(|n| n < 1)
    {
        return Err(BdrError::field(format!(
            "{ctx}.pin: `pin_target_count` must be an integer >= 1"
        )));
    }
    Ok(())
}

fn validate_interaction_entry(document: &Value) -> BdrResult<()> {
    let ctx = "interaction-entry";
    let obj = document.as_object().expect("envelope checked object");
    read_base_template(document, ctx, "interaction-template/1")?;
    req_sha256(obj, "catalogue_sha256", ctx)?;
    // The entry's field vocabulary is the enrolled
    // structure's law, checked in the relational pass;
    // intrinsically the two structured blocks must be
    // present as objects.
    req_obj(obj, "template", ctx)?;
    req_obj(obj, "ratings_estate_assigned", ctx)?;
    Ok(())
}

/// The scene kind's field set: the MoonDeep interaction
/// standard's §7.1 record fields (its enrolled
/// `entry_schema.entry_fields`) plus the boudoir
/// envelope members. The relational pass re-checks the
/// set against the enrolled standard itself, so a
/// standard that moves is caught there.
const SCENE_FIELDS: [&str; 13] = [
    "beats",
    "carriers",
    "consent",
    "deviations",
    "expression_arc",
    "format",
    "freeze_hash",
    "geometry",
    "id",
    "kama_ref",
    "loop",
    "provenance",
    "spectacle_attestation",
];

fn validate_interaction_scene(document: &Value) -> BdrResult<()> {
    let ctx = "interaction-scene-template";
    let obj = document.as_object().expect("envelope checked object");
    let mut allowed: Vec<&str> = SCENE_FIELDS.to_vec();
    allowed.extend(["version", "base_template", "origin_freeze"]);
    fields_within(obj, &allowed, ctx)?;
    for field in SCENE_FIELDS {
        if !obj.contains_key(field) {
            return Err(BdrError::field(format!("{ctx}: missing field `{field}`")));
        }
    }
    read_base_template(document, ctx, "interaction-template/1")?;
    if let Some(origin) = obj.get("origin_freeze") {
        let text = origin
            .as_str()
            .ok_or_else(|| BdrError::field(format!("{ctx}: `origin_freeze` must be a string")))?;
        if text.len() != 64 || !text.chars().all(|c| c.is_ascii_hexdigit()) {
            return Err(BdrError::field(format!(
                "{ctx}: `origin_freeze` must be 64 hex characters"
            )));
        }
    }
    let stated = req_sha256(obj, "freeze_hash", ctx)?;
    let computed = freeze_of(document);
    if stated != computed {
        return Err(BdrError::freeze(format!(
            "{ctx}: `freeze_hash` mismatch — document states {stated}, canonical form (freeze field omitted) computes {computed}"
        )));
    }
    req_arr(obj, "beats", ctx)?;
    let carriers = obj.get("carriers").expect("field present").clone();
    str_arr(&carriers, &format!("{ctx}.carriers"))?;
    req_obj(obj, "geometry", ctx)?;
    req_obj(obj, "loop", ctx)?;
    req_obj(obj, "consent", ctx)?;
    req_obj(obj, "spectacle_attestation", ctx)?;
    match obj.get("kama_ref") {
        Some(Value::Object(_)) | Some(Value::Null) => {}
        _ => {
            return Err(BdrError::field(format!(
                "{ctx}: `kama_ref` must be an object or null"
            )));
        }
    }
    for field in ["deviations", "expression_arc"] {
        if !obj.get(field).is_some_and(Value::is_array) {
            return Err(BdrError::field(format!(
                "{ctx}: `{field}` must be an array"
            )));
        }
    }
    Ok(())
}

/// The Kama catalogue of record attests entry fields
/// beyond the entry structure's core `entry_fields`
/// list — cross-reference and provenance fields the
/// catalogue's own series carry (`sos_variants` on the
/// main series, `lily_source` on the Lily series,
/// `producibility` / `stage_arc` on the audited
/// series). They are part of the entry kind's admitted
/// vocabulary, named here and in FORMATS.md; a field
/// outside the structure's list *and* this set refuses
/// by name in the relational pass.
pub const ENTRY_EXTENSION_FIELDS: [&str; 6] = [
    "audit_source",
    "lily_source",
    "producibility",
    "sos_source",
    "sos_variants",
    "stage_arc",
];

/// Entry fields every catalogue entry carries (attested
/// 56/56 in the catalogue of record); an entry missing
/// one refuses by name in the relational pass.
pub const ENTRY_REQUIRED_FIELDS: [&str; 8] = [
    "ache_toy_applicability",
    "confidence",
    "confidence_basis",
    "id",
    "name_en",
    "name_en_provenance",
    "ratings_estate_assigned",
    "template",
];

fn entry_schema_sets(base: &Value) -> BdrResult<(Vec<String>, Vec<String>, Vec<String>)> {
    let schema = base
        .get("entry_schema")
        .and_then(Value::as_object)
        .ok_or_else(|| {
            BdrError::field("base structure: missing `entry_schema` object".to_string())
        })?;
    let read = |field: &str| -> BdrResult<Vec<String>> {
        let value = schema.get(field).cloned().unwrap_or(Value::Null);
        str_arr(&value, &format!("base structure entry_schema.{field}"))
    };
    Ok((
        read("entry_fields")?,
        read("template_block")?,
        read("rating_fields")?,
    ))
}

fn check_block_fields(block: &Map<String, Value>, admitted: &[String], ctx: &str) -> BdrResult<()> {
    for key in block.keys() {
        if !admitted.contains(key) {
            return Err(BdrError::field(format!(
                "{ctx}: unknown field `{key}` (not admitted by the base structure)"
            )));
        }
    }
    Ok(())
}

/// The relational pass: validate an instance document
/// against its enrolled base document (already
/// freeze-verified and resolved by the store, which
/// owns name resolution and the freeze-equality law).
pub fn validate_instance_against_base(document: &Value, base: &Value) -> BdrResult<()> {
    let format = document
        .get("format")
        .and_then(Value::as_str)
        .unwrap_or_default();
    match format {
        "expression-adaptation/1" => {
            let ctx = "expression-adaptation";
            let base_keys: Vec<String> = base
                .get("relations")
                .and_then(Value::as_array)
                .map(|relations| {
                    relations
                        .iter()
                        .filter_map(|r| r.get("key").and_then(Value::as_str).map(str::to_string))
                        .collect()
                })
                .unwrap_or_default();
            let delta = document
                .get("delta")
                .and_then(Value::as_object)
                .expect("intrinsic pass checked delta");
            let keys = |field: &str| -> Vec<String> {
                delta
                    .get(field)
                    .and_then(Value::as_array)
                    .map(|arr| {
                        arr.iter()
                            .filter_map(|v| v.as_str().map(str::to_string))
                            .collect()
                    })
                    .unwrap_or_default()
            };
            for key in keys("removed_keys") {
                if !base_keys.contains(&key) {
                    return Err(BdrError::field(format!(
                        "{ctx}: removed key `{key}` is not a key of the base algebra"
                    )));
                }
            }
            for key in keys("added_keys") {
                if base_keys.contains(&key) {
                    return Err(BdrError::field(format!(
                        "{ctx}: added key `{key}` already exists in the base algebra — it is not an addition"
                    )));
                }
            }
            Ok(())
        }
        "interaction-entry/1" => {
            let ctx = "interaction-entry";
            let (entry_fields, template_block, rating_fields) = entry_schema_sets(base)?;
            let obj = document.as_object().expect("envelope checked object");
            const ENVELOPE: [&str; 6] = [
                "format",
                "id",
                "version",
                "provenance",
                "base_template",
                "catalogue_sha256",
            ];
            for key in obj.keys() {
                if ENVELOPE.contains(&key.as_str()) {
                    continue;
                }
                if !entry_fields.contains(key) && !ENTRY_EXTENSION_FIELDS.contains(&key.as_str()) {
                    return Err(BdrError::field(format!(
                        "{ctx}: unknown field `{key}` (not in the entry structure's field law)"
                    )));
                }
            }
            for field in ENTRY_REQUIRED_FIELDS {
                if !obj.contains_key(field) {
                    return Err(BdrError::field(format!(
                        "{ctx}: missing field `{field}` (carried by every catalogue entry)"
                    )));
                }
            }
            let template = obj
                .get("template")
                .and_then(Value::as_object)
                .expect("intrinsic pass checked template");
            check_block_fields(template, &template_block, &format!("{ctx}.template"))?;
            for field in &template_block {
                if !template.contains_key(field.as_str()) {
                    return Err(BdrError::field(format!(
                        "{ctx}.template: missing field `{field}` (the structure's template block)"
                    )));
                }
            }
            let ratings = obj
                .get("ratings_estate_assigned")
                .and_then(Value::as_object)
                .expect("intrinsic pass checked ratings");
            check_block_fields(
                ratings,
                &rating_fields,
                &format!("{ctx}.ratings_estate_assigned"),
            )?;
            for field in &rating_fields {
                if !ratings.contains_key(field.as_str()) {
                    return Err(BdrError::field(format!(
                        "{ctx}.ratings_estate_assigned: missing rating field `{field}`"
                    )));
                }
            }
            Ok(())
        }
        "interaction-scene-template/1" => {
            let ctx = "interaction-scene-template";
            let (entry_fields, template_block, _) = entry_schema_sets(base)?;
            let obj = document.as_object().expect("envelope checked object");
            for key in obj.keys() {
                if ["version", "base_template", "origin_freeze"].contains(&key.as_str()) {
                    continue;
                }
                if !entry_fields.contains(key) {
                    return Err(BdrError::field(format!(
                        "{ctx}: unknown field `{key}` (not in the interaction standard's field law)"
                    )));
                }
            }
            for field in &entry_fields {
                if !obj.contains_key(field.as_str()) {
                    return Err(BdrError::field(format!(
                        "{ctx}: missing field `{field}` (the interaction standard's field law)"
                    )));
                }
            }
            // Nested law: the standard's template_block
            // names admitted subfields as dotted paths.
            let mut blocks: std::collections::BTreeMap<String, Vec<String>> =
                std::collections::BTreeMap::new();
            for path in &template_block {
                if let Some((block, sub)) = path.split_once('.') {
                    blocks
                        .entry(block.to_string())
                        .or_default()
                        .push(sub.to_string());
                }
            }
            for (block, admitted) in &blocks {
                let bctx = format!("{ctx}.{block}");
                match obj.get(block) {
                    Some(Value::Object(map)) => check_block_fields(map, admitted, &bctx)?,
                    Some(Value::Array(items)) => {
                        for (i, item) in items.iter().enumerate() {
                            let map = item.as_object().ok_or_else(|| {
                                BdrError::field(format!("{bctx}[{i}]: must be an object"))
                            })?;
                            check_block_fields(map, admitted, &format!("{bctx}[{i}]"))?;
                        }
                    }
                    Some(Value::Null) => {}
                    _ => {
                        return Err(BdrError::field(format!(
                            "{bctx}: must be an object or an array of objects"
                        )));
                    }
                }
            }
            Ok(())
        }
        other => Err(BdrError::format(format!(
            "`{other}` is not an instance format"
        ))),
    }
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
        "expression-adaptation/1" => validate_expression_adaptation(document)?,
        "interaction-entry/1" => validate_interaction_entry(document)?,
        "interaction-scene-template/1" => validate_interaction_scene(document)?,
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
