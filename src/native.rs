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
//! The drama family (Owner ruling 2026-12-01) adds a
//! structure kind and its template kind:
//!
//! - `drama-template/1` — the format-definition
//!   structure for a drama format: it carries the
//!   frozen schema of `hypnosis2-drama-format/1`
//!   verbatim (the T4 spec freeze is its source of
//!   record) and the family's source law. The
//!   structure's own law is T4-shaped: its command
//!   set must not carry the retired id 100 (the
//!   original's text-segment player; the estate set
//!   does not reuse it) and its command record must
//!   carry the four bool slots b0–b3.
//! - `hypnosis2-drama-format/1` — the DramaForge
//!   enrolment document (schema + template episode),
//!   an artefact frozen by the hypnosis2 programme
//!   (freeze of record in FREEZE-T4.md). It names its
//!   base by content, not by reference: the embedded
//!   `schema` block must freeze identically to the
//!   enrolled structure's schema, and the episode is
//!   validated against that schema's field law — the
//!   artefact's own dialect, as the scene kind's
//!   freeze is its own.
//!
//!
//! The cookbook fold (Owner ruling 2026-12-01 — the
//! cookbook surface folds into boudoir as an extended
//! toolset; the separate ntranch-cookbook server design
//! is a dead letter) adds three kinds:
//!
//! - `cookbook-template/1` — the cookbook structure:
//!   the step schema (admitted step fields, admitted
//!   failure behaviours, the binding rule), the link
//!   kinds, the ache non-bypass law, and the execution
//!   law (served, never executed), stated verbatim.
//! - `cookbook/1` — a declarative step plan, an
//!   instance kind against the enrolled structure. Its
//!   steps name target links; its declared `links[]`
//!   pin enrolled link records by freeze, resolved by
//!   the store under the same refusal law as any base.
//! - `link-record/1` — one cross-server link: the map
//!   templates and cookbooks reference. Descriptive
//!   only; a link grants no authority.
//! - `skill-record/1` — an estate skill document as a
//!   catalogue citizen: title, trigger/scope summary,
//!   dependencies (names, not enrolment references),
//!   and the document body, served as data.
//!
//! The manga family (Owner ruling 2026-12-01 — the
//! manga pipeline's templatable artefacts enrol into
//! boudoir, the template home) adds three kinds:
//!
//! - `manga-template/1` — the page-spec structure:
//!   the field vocabulary a manga page spec is
//!   authored against (top-level, page, font, row,
//!   panel, art, tone, balloon, gen, and `bw` blocks),
//!   the admitted reading directions, the layout
//!   forms and corpus devices, and the composition
//!   law (spec + art in, byte-identical page out).
//! - `balloon-template/1` — the lettering structure:
//!   the balloon types and tail styles of lettering
//!   v2, the sfx kind, the geometry fit law, and the
//!   named lettering errors. A type's default tail
//!   must be an admitted tail style.
//! - `manga-page-spec/1` — a page spec, an instance
//!   kind against the enrolled page-spec structure,
//!   carrying the spec verbatim. The relational pass
//!   checks every field the spec uses against the
//!   structure's admitted vocabulary.
//!
//! The kotama-style family (Owner ruling 2026-12-01 —
//! the Kotama-style register's templatable artefacts
//! enrol into boudoir, the template home) adds two
//! structure kinds:
//!
//! - `kotama-style-spec/1` — the style-spec structure:
//!   the six register axes (palette, line, shading-cel,
//!   lighting, composition, proportions) as field
//!   vocabulary plus the binding law. Grammar values
//!   are never a value in this template; they bind
//!   only from the census style spec the skill pins.
//! - `kotama-job/1` — the job structure: the field
//!   vocabulary of a per-character job file (subject
//!   keeper pin, style-spec pin, shot, should claims,
//!   gates, budget, delivery) plus its instance
//!   skeleton and named refusals.
//!
//! The haptics family (OpenBLE × ache alignment,
//! tranche G2) adds one structure kind:
//!
//! - `haptic-template/1` — the haptics structure: the
//!   instance-kind vocabulary (`character-profile`,
//!   `game-profile`, `scene-composition`), the
//!   device-class vocabulary (ache's pattern function
//!   names), and the family's law statements. Instances
//!   carry the same format and discriminate by their
//!   `kind` field: a `character-profile` instance is one
//!   character's `ache.pattern/v1` specs as authored
//!   plus the family fields (`character`,
//!   `canon_source`, `device_classes`), its patterns
//!   validated against ache's own load law, its
//!   declared device classes verified against the
//!   patterns' functions, and the BDR-ACHE override
//!   vocabulary refused anywhere in its body.
//!
//!   A `game-profile` instance (tranche G3) is one
//!   `ache.game/v1` adapter profile — sources and
//!   mappings under ache's own config law — with its
//!   per-title values (socket path, source id, device
//!   ids, gain) lifted into declared parameters in
//!   the cookbook shape and carried as `$param.`
//!   slots in the profile body; the enrolled document
//!   is the profile with parameter slots, never an
//!   operator's live config. `scene-composition`
//!   remains declared but unlanded: an instance of it
//!   refuses by name.
//!
//! The game-declaration format (tranche G4) is the
//! haptics family's second format:
//!
//! - `ache-game-declaration/1` — a game's declaration
//!   of its `ache.game/v1` surface: the document a
//!   game ships and an operator reviews before
//!   writing mappings. Its own structure document
//!   (`kind: "structure"`) admits the one instance
//!   kind (`declaration`) and restates the game
//!   surface's vocabularies. A declaration binds one
//!   enrolled `game-profile` instance by freeze,
//!   fills that profile's source position with the
//!   game's concrete source binding, declares the
//!   game's event vocabulary (names, kinds, value
//!   semantics — its `threshold_stop` events are its
//!   threshold channels), and states the gate
//!   functions its events require of a device. The
//!   binding is checked against the profile, never
//!   trusted: the store resolves the citation and
//!   the relational pass verifies coverage, binding,
//!   and function requirements against the profile's
//!   own mappings. A declaration is config-time
//!   data: operators and games consume it at
//!   configuration time, `ache_program_load` never
//!   sees it, and the G5 bridge refuses it by name
//!   with the other non-pattern kinds.
//!
//! The ache law is mechanical, not prose-only: a fixed
//! vocabulary of override claims (`FORBIDDEN_STEP_CLAIMS`)
//! refuses by name (`BDR-ACHE`) wherever it appears in
//! a step, and an ache-targeted step must carry its
//! operator gate and an `ache_request` block naming
//! its stop and failure paths (checked relationally,
//! against the resolved link's namespace).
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
        "garment-draft/1" | "garment-anchors/1" | "garment-fit-report/1" | "draft-constants/1" => {
            Some("clothing-build")
        }
        "expression-template/1" | "expression-adaptation/1" => Some("expression"),
        "character-spec-template/1" => Some("character-spec"),
        "interaction-template/1" | "interaction-entry/1" | "interaction-scene-template/1" => {
            Some("interaction")
        }
        "evidence-template/1" => Some("evidence"),
        "drama-template/1" | "hypnosis2-drama-format/1" => Some("drama"),
        "cookbook-template/1" | "cookbook/1" | "link-record/1" => Some("cookbook"),
        "skill-record/1" => Some("skill"),
        "manga-template/1" | "balloon-template/1" | "manga-page-spec/1" => Some("manga"),
        "game-pattern-template/1" => Some("game-pattern"),
        "kotama-style-spec/1" | "kotama-job/1" => Some("kotama-style"),
        "style-template/1" | "moondeep-style/1" | "strobe-style/1" => Some("style-template"),
        "character-construction/1"
        | "corrective-layer-template/1"
        | "part-kit-template/1"
        | "panel-organisation-template/1"
        | "rig2d-carrier-template/1" => Some("character-construction"),
        "haptic-template/1" | "ache-game-declaration/1" => Some("haptics"),
        "nsfw-eval-suite/1" | "nsfw-game-selftest/1" => Some("harness"),
        _ => None,
    }
}

/// The drama family's structure kind: the
/// format-definition document a drama template
/// enrols against.
pub const DRAMA_STRUCTURE_FORMAT: &str = "drama-template/1";

/// The drama family's template kind: the DramaForge
/// enrolment document for `hypnosis2-drama-format/1`.
pub const DRAMA_TEMPLATE_FORMAT: &str = "hypnosis2-drama-format/1";

/// The V2 instance kinds: documents whose law is
/// relational — each names a base structure in a
/// `base_template` reference and is meaningless (and
/// unenrollable) without it.
pub fn is_instance_format(format: &str) -> bool {
    matches!(
        format,
        "expression-adaptation/1"
            | "interaction-entry/1"
            | "interaction-scene-template/1"
            | "cookbook/1"
            | "hypnosis2-drama-format/1"
            | "manga-page-spec/1"
            | "haptic-template/1"
            | "ache-game-declaration/1"
            | "moondeep-style/1"
            | "strobe-style/1"
            | "corrective-layer-template/1"
            | "part-kit-template/1"
            | "panel-organisation-template/1"
            | "rig2d-carrier-template/1"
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

/// The manga family's page-spec structure: the field
/// vocabulary a page spec is authored against (census:
/// the manga pipeline's spec of record — the pilot page
/// spec plus the pipeline README's documented fields,
/// including the optional `tone_mode` / `bw` blocks and
/// the BW_DEFAULTS parameter names).
fn validate_manga_structure(document: &Value) -> BdrResult<()> {
    let ctx = "manga-template";
    let obj = document.as_object().expect("envelope checked object");
    exact_fields(
        obj,
        &[
            "format",
            "id",
            "version",
            "provenance",
            "top_level_fields",
            "page_fields",
            "font_fields",
            "row_fields",
            "panel_fields",
            "art_fields",
            "tone_fields",
            "balloon_fields",
            "gen_fields",
            "bw_fields",
            "reading_directions",
            "layout_forms",
            "devices",
            "composition_law",
            "source_law",
        ],
        ctx,
    )?;
    for field in [
        "top_level_fields",
        "page_fields",
        "font_fields",
        "row_fields",
        "panel_fields",
        "art_fields",
        "tone_fields",
        "balloon_fields",
        "gen_fields",
        "bw_fields",
        "reading_directions",
    ] {
        let value = obj.get(field).cloned().unwrap_or(Value::Null);
        str_arr(&value, &format!("{ctx}.{field}"))?;
    }
    for (field, entries) in [
        ("layout_forms", req_arr(obj, "layout_forms", ctx)?),
        ("devices", req_arr(obj, "devices", ctx)?),
    ] {
        for (i, entry) in entries.iter().enumerate() {
            let ectx = format!("{ctx}.{field}[{i}]");
            let entry = entry
                .as_object()
                .ok_or_else(|| BdrError::field(format!("{ectx}: must be an object")))?;
            exact_fields(entry, &["name", "rule"], &ectx)?;
            req_str(entry, "name", &ectx)?;
            req_str(entry, "rule", &ectx)?;
        }
    }
    req_str(obj, "composition_law", ctx)?;
    req_str(obj, "source_law", ctx)?;
    Ok(())
}

/// The manga family's lettering structure: the balloon
/// types, tail styles, and fit law of the lettering
/// engine (lettering v2 census from the engine source:
/// BALLOON_TYPES, TAIL_STYLES, the sfx kind, and the
/// named lettering errors). A type's `tail_default`
/// must be one of the admitted tail styles.
fn validate_balloon_structure(document: &Value) -> BdrResult<()> {
    let ctx = "balloon-template";
    let obj = document.as_object().expect("envelope checked object");
    exact_fields(
        obj,
        &[
            "format",
            "id",
            "version",
            "provenance",
            "types",
            "tail_styles",
            "sfx",
            "fit_law",
            "named_errors",
        ],
        ctx,
    )?;
    let tail_styles = str_arr(
        &obj.get("tail_styles").cloned().unwrap_or(Value::Null),
        &format!("{ctx}.tail_styles"),
    )?;
    let types = req_arr(obj, "types", ctx)?;
    for (i, entry) in types.iter().enumerate() {
        let ectx = format!("{ctx}.types[{i}]");
        let entry = entry
            .as_object()
            .ok_or_else(|| BdrError::field(format!("{ectx}: must be an object")))?;
        exact_fields(entry, &["name", "shape", "tail_default"], &ectx)?;
        req_str(entry, "name", &ectx)?;
        req_str(entry, "shape", &ectx)?;
        let tail_default = req_str(entry, "tail_default", &ectx)?;
        if !tail_styles.iter().any(|s| s == tail_default) {
            return Err(BdrError::field(format!(
                "{ectx}: tail_default `{tail_default}` is not an admitted tail style (admitted: {})",
                tail_styles.join(", ")
            )));
        }
    }
    let sfx = req_obj(obj, "sfx", ctx)?;
    exact_fields(sfx, &["name", "law"], &format!("{ctx}.sfx"))?;
    req_str(sfx, "name", &format!("{ctx}.sfx"))?;
    req_str(sfx, "law", &format!("{ctx}.sfx"))?;
    req_str(obj, "fit_law", ctx)?;
    str_arr(
        &obj.get("named_errors").cloned().unwrap_or(Value::Null),
        &format!("{ctx}.named_errors"),
    )?;
    Ok(())
}

/// A manga page spec: an instance against the enrolled
/// page-spec structure, carrying the spec document
/// verbatim under `spec`. The relational pass checks
/// every field the spec uses against the structure's
/// admitted vocabulary.
fn validate_manga_page_spec(document: &Value) -> BdrResult<()> {
    let ctx = "manga-page-spec";
    let obj = document.as_object().expect("envelope checked object");
    exact_fields(
        obj,
        &[
            "format",
            "id",
            "version",
            "provenance",
            "base_template",
            "spec",
        ],
        ctx,
    )?;
    read_base_template(document, ctx, "manga-template/1")?;
    let spec = req_obj(obj, "spec", ctx)?;
    req_str(spec, "title", &format!("{ctx}.spec"))?;
    req_str(spec, "reading_direction", &format!("{ctx}.spec"))?;
    req_arr(spec, "rows", &format!("{ctx}.spec"))?;
    Ok(())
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

/// One declared field of a drama schema shape: its
/// JSON name, its declared type, and whether the
/// shape requires it.
struct DramaField {
    name: String,
    ty: String,
    required: bool,
}

/// Read one shape's field declarations out of a drama
/// schema document (the structure of record carries
/// the schema verbatim; the law below is generic over
/// it, as the interaction kinds' law is generic over
/// the enrolled entry structure).
fn drama_fields(schema: &Map<String, Value>, shape: &str, ctx: &str) -> BdrResult<Vec<DramaField>> {
    let shapes = schema
        .get("shapes")
        .and_then(Value::as_object)
        .ok_or_else(|| BdrError::field(format!("{ctx}: schema missing `shapes` object")))?;
    let shape_obj = shapes
        .get(shape)
        .and_then(Value::as_object)
        .ok_or_else(|| BdrError::field(format!("{ctx}: schema missing shape `{shape}`")))?;
    let fields = shape_obj
        .get("fields")
        .and_then(Value::as_array)
        .ok_or_else(|| {
            BdrError::field(format!("{ctx}: schema shape `{shape}` missing `fields`"))
        })?;
    let mut out = Vec::new();
    for (i, field) in fields.iter().enumerate() {
        let fctx = format!("{ctx}: schema shape `{shape}` fields[{i}]");
        let field = field
            .as_object()
            .ok_or_else(|| BdrError::field(format!("{fctx} must be an object")))?;
        let name = field
            .get("json")
            .and_then(Value::as_str)
            .filter(|s| !s.trim().is_empty())
            .ok_or_else(|| BdrError::field(format!("{fctx}: `json` must be a string")))?;
        let ty = field
            .get("type")
            .and_then(Value::as_str)
            .filter(|s| !s.trim().is_empty())
            .ok_or_else(|| BdrError::field(format!("{fctx}: `type` must be a string")))?;
        let required = field
            .get("required")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        out.push(DramaField {
            name: name.to_string(),
            ty: ty.to_string(),
            required,
        });
    }
    Ok(out)
}

/// The schema's estate command set: (id, name) pairs,
/// ids unique. Carrying the retired id 100 is refused
/// by name wherever a command set is read — it is the
/// original's text-segment player, and the estate set
/// does not reuse it (T4 freeze, non-reuse law).
fn drama_command_set(schema: &Map<String, Value>, ctx: &str) -> BdrResult<Vec<(i64, String)>> {
    let set = schema
        .get("commandSet")
        .and_then(Value::as_array)
        .ok_or_else(|| BdrError::field(format!("{ctx}: schema missing `commandSet`")))?;
    if set.is_empty() {
        return Err(BdrError::field(format!(
            "{ctx}: schema `commandSet` must be non-empty"
        )));
    }
    let mut out: Vec<(i64, String)> = Vec::new();
    for (i, entry) in set.iter().enumerate() {
        let ectx = format!("{ctx}: schema commandSet[{i}]");
        let entry = entry
            .as_object()
            .ok_or_else(|| BdrError::field(format!("{ectx} must be an object")))?;
        let id = entry
            .get("id")
            .and_then(Value::as_i64)
            .ok_or_else(|| BdrError::field(format!("{ectx}: `id` must be an integer")))?;
        let name = entry
            .get("name")
            .and_then(Value::as_str)
            .filter(|s| !s.trim().is_empty())
            .ok_or_else(|| BdrError::field(format!("{ectx}: `name` must be a string")))?;
        entry
            .get("law")
            .and_then(Value::as_str)
            .filter(|s| !s.trim().is_empty())
            .ok_or_else(|| BdrError::field(format!("{ectx}: `law` must be a string")))?;
        if id == 100 {
            return Err(BdrError::field(format!(
                "{ectx}: commandSet carries id 100 — the original's text-segment player; the estate command set does not reuse it (estate WAIT is 700; T4 freeze, non-reuse law)"
            )));
        }
        if out.iter().any(|(seen, _)| *seen == id) {
            return Err(BdrError::field(format!(
                "{ectx}: duplicate command id {id} in the schema commandSet"
            )));
        }
        out.push((id, name.to_string()));
    }
    Ok(out)
}

/// The T4 shape law a drama structure's schema must
/// itself satisfy before it can be a structure of
/// record: it names the format the structure defines,
/// its command record carries the four bool slots
/// b0–b3, and its text-line shape carries the five
/// language fields plus rating and expression.
fn validate_drama_schema_of_record(schema: &Map<String, Value>, format_id: &str) -> BdrResult<()> {
    let ctx = "drama-template";
    let named = schema
        .get("format")
        .and_then(Value::as_str)
        .ok_or_else(|| BdrError::field(format!("{ctx}: schema missing `format`")))?;
    if named != format_id {
        return Err(BdrError::field(format!(
            "{ctx}: schema names format `{named}`, structure declares `{format_id}`"
        )));
    }
    drama_command_set(schema, ctx)?;
    let command_fields = drama_fields(schema, "command", ctx)?;
    if !command_fields.iter().any(|f| f.name == "commandId") {
        return Err(BdrError::field(format!(
            "{ctx}: schema command record carries no `commandId` field"
        )));
    }
    for slot in ["b0", "b1", "b2", "b3"] {
        let carried = command_fields
            .iter()
            .any(|f| f.name == slot && f.ty == "bool");
        if !carried {
            return Err(BdrError::field(format!(
                "{ctx}: schema command record is missing bool slot `{slot}` — the T4 shape carries four bool slots, b0–b3"
            )));
        }
    }
    let line_fields = drama_fields(schema, "textLine", ctx)?;
    for (name, ty) in [
        ("mjp", "string"),
        ("men", "string"),
        ("mzhcn", "string"),
        ("mzhtw", "string"),
        ("mko", "string"),
        ("mRating", "int"),
        ("mExpression", "int"),
    ] {
        let carried = line_fields.iter().any(|f| f.name == name && f.ty == ty);
        if !carried {
            return Err(BdrError::field(format!(
                "{ctx}: schema textLine shape is missing field `{name}` of type `{ty}`"
            )));
        }
    }
    Ok(())
}

fn validate_drama_structure(document: &Value) -> BdrResult<()> {
    let ctx = "drama-template";
    let obj = document.as_object().expect("envelope checked object");
    exact_fields(
        obj,
        &[
            "format",
            "id",
            "version",
            "provenance",
            "format_id",
            "schema",
            "source_law",
        ],
        ctx,
    )?;
    let format_id = req_str(obj, "format_id", ctx)?.to_string();
    if format_id == DRAMA_STRUCTURE_FORMAT || family_of(&format_id) != Some("drama") {
        return Err(BdrError::field(format!(
            "{ctx}: `format_id` must name a drama template format, got `{format_id}`"
        )));
    }
    req_str(obj, "source_law", ctx)?;
    let schema = req_obj(obj, "schema", ctx)?;
    validate_drama_schema_of_record(schema, &format_id)?;
    Ok(())
}

fn validate_drama_template(document: &Value) -> BdrResult<()> {
    let ctx = "hypnosis2-drama-format";
    let obj = document.as_object().expect("envelope checked object");
    exact_fields(
        obj,
        &["format", "id", "version", "provenance", "schema", "episode"],
        ctx,
    )?;
    let format = obj
        .get("format")
        .and_then(Value::as_str)
        .expect("envelope checked format");
    let schema = req_obj(obj, "schema", ctx)?;
    let named = schema
        .get("format")
        .and_then(Value::as_str)
        .ok_or_else(|| BdrError::field(format!("{ctx}: schema missing `format`")))?;
    if named != format {
        return Err(BdrError::field(format!(
            "{ctx}: embedded schema names format `{named}`, document is `{format}`"
        )));
    }
    let episode = req_obj(obj, "episode", ctx)?;
    if episode.is_empty() {
        return Err(BdrError::field(format!(
            "{ctx}: `episode` must carry at least one episode file"
        )));
    }
    for (name, file) in episode {
        if !file.is_object() {
            return Err(BdrError::field(format!(
                "{ctx}.episode: file `{name}` must be an object"
            )));
        }
    }
    Ok(())
}

/// A scalar type check against a drama schema field's
/// declared type. Composite types (`array<…>`,
/// `map<…>`) return true here — the caller checks
/// those structurally, by field name.
fn drama_check_type(value: &Value, ty: &str, ctx: &str) -> BdrResult<()> {
    let ok = match ty {
        "int" => value.as_i64().is_some(),
        "int>=0" => value.as_i64().is_some_and(|n| n >= 0),
        "float" => value.is_number(),
        "bool" => value.is_boolean(),
        "string" => value.is_string(),
        _ => true,
    };
    if ok {
        Ok(())
    } else {
        Err(BdrError::field(format!("{ctx}: must be of type `{ty}`")))
    }
}

/// Check an object's fields against a schema shape:
/// no undeclared field, every required field present,
/// and each present scalar field of its declared
/// type. `exact` additionally refuses a missing
/// optional field (the text-line shape: all seven
/// fields required, nothing else admitted).
fn drama_check_fields(
    obj: &Map<String, Value>,
    fields: &[DramaField],
    exact: bool,
    ctx: &str,
) -> BdrResult<()> {
    for key in obj.keys() {
        if !fields.iter().any(|f| &f.name == key) {
            return Err(BdrError::field(format!(
                "{ctx}: unknown field `{key}` (not in the enrolled drama structure's schema)"
            )));
        }
    }
    for field in fields {
        match obj.get(&field.name) {
            Some(value) => drama_check_type(value, &field.ty, &format!("{ctx}.{}", field.name))?,
            None if field.required || exact => {
                return Err(BdrError::field(format!(
                    "{ctx}: missing field `{}`",
                    field.name
                )));
            }
            None => {}
        }
    }
    Ok(())
}

/// The drama relational pass: validate a template
/// document against its enrolled structure. The
/// document names its base by content — the schema it
/// embeds must freeze identically to the structure's
/// schema (`BDR-FREEZE`, both hashes named) — and its
/// episode is then validated against that schema's
/// field law: every file one of the schema's shapes,
/// field-strict at every level; every commandId a
/// member of the estate command set (the retired id
/// 100 refuses by name); OPTION headers only inside
/// choice files, CHOICE never inside one.
pub fn validate_drama_against_structure(document: &Value, structure: &Value) -> BdrResult<()> {
    let ctx = "hypnosis2-drama-format";
    let id = document
        .get("id")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let structure_id = structure
        .get("id")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let doc_schema = document
        .get("schema")
        .expect("intrinsic pass checked schema");
    let base_schema = structure.get("schema").expect("structure checked schema");
    let doc_freeze = freeze_of(doc_schema);
    let base_freeze = freeze_of(base_schema);
    if doc_freeze != base_freeze {
        return Err(BdrError::freeze(format!(
            "drama template `{id}`: schema freeze mismatch — the document's schema computes {doc_freeze}, enrolled structure `{structure_id}` carries {base_freeze}"
        )));
    }
    let schema = base_schema
        .as_object()
        .expect("structure checked schema object");
    let command_fields = drama_fields(schema, "command", ctx)?;
    let command_set = drama_command_set(schema, ctx)?;
    let script_fields = drama_fields(schema, "script", ctx)?;
    let bindings_fields = drama_fields(schema, "bindings", ctx)?;
    let textline_fields = drama_fields(schema, "textLine", ctx)?;
    let stub_fields = drama_fields(schema, "timelineStub", ctx)?;
    let beat_fields = drama_fields(schema, "timelineBeat", ctx)?;
    let command_name = |cid: i64| -> Option<&str> {
        command_set
            .iter()
            .find(|(seen, _)| *seen == cid)
            .map(|(_, name)| name.as_str())
    };

    let episode = document
        .get("episode")
        .and_then(Value::as_object)
        .expect("intrinsic pass checked episode");

    // First pass: the choice files are the ones some
    // script's choicePairs name.
    let mut choice_files: std::collections::BTreeSet<&str> = std::collections::BTreeSet::new();
    for file in episode.values() {
        if let Some(pairs) = file
            .get("bindings")
            .and_then(|b| b.get("choicePairs"))
            .and_then(Value::as_object)
        {
            for target in pairs.values() {
                if let Some(name) = target.as_str() {
                    choice_files.insert(name);
                }
            }
        }
    }

    for (file_name, file) in episode {
        let fctx = format!("{ctx}.episode.`{file_name}`");
        let file = file.as_object().expect("intrinsic pass checked object");
        if file.contains_key("arr") {
            // Text file: the one-field shape, then the
            // seven-field line shape, exact.
            let textfile_fields = drama_fields(schema, "textFile", ctx)?;
            drama_check_fields(file, &textfile_fields, true, &fctx)?;
            let lines = file
                .get("arr")
                .and_then(Value::as_array)
                .ok_or_else(|| BdrError::field(format!("{fctx}: `arr` must be an array")))?;
            for (i, line) in lines.iter().enumerate() {
                let lctx = format!("{fctx}.arr[{i}]");
                let line = line
                    .as_object()
                    .ok_or_else(|| BdrError::field(format!("{lctx}: must be an object")))?;
                drama_check_fields(line, &textline_fields, true, &lctx)?;
            }
            continue;
        }
        // Script shape.
        drama_check_fields(file, &script_fields, false, &fctx)?;
        if let Some(bindings) = file.get("bindings") {
            let bctx = format!("{fctx}.bindings");
            let bindings = bindings
                .as_object()
                .ok_or_else(|| BdrError::field(format!("{bctx}: must be an object")))?;
            drama_check_fields(bindings, &bindings_fields, false, &bctx)?;
            for (key, value) in bindings {
                let kctx = format!("{bctx}.{key}");
                match key.as_str() {
                    "timelinePairs" => {
                        let pairs = value
                            .as_object()
                            .ok_or_else(|| BdrError::field(format!("{kctx}: must be an object")))?;
                        for (stub_key, stub) in pairs {
                            let sctx = format!("{kctx}.`{stub_key}`");
                            let stub = stub.as_object().ok_or_else(|| {
                                BdrError::field(format!("{sctx}: must be an object"))
                            })?;
                            drama_check_fields(stub, &stub_fields, false, &sctx)?;
                            if let Some(beats) = stub.get("beats") {
                                let beats = beats.as_array().ok_or_else(|| {
                                    BdrError::field(format!("{sctx}.beats: must be an array"))
                                })?;
                                for (i, beat) in beats.iter().enumerate() {
                                    let beat = beat.as_object().ok_or_else(|| {
                                        BdrError::field(format!(
                                            "{sctx}.beats[{i}]: must be an object"
                                        ))
                                    })?;
                                    drama_check_fields(
                                        beat,
                                        &beat_fields,
                                        false,
                                        &format!("{sctx}.beats[{i}]"),
                                    )?;
                                }
                            }
                        }
                    }
                    "audioClipSePairs" | "choicePairs" => {
                        let pairs = value
                            .as_object()
                            .ok_or_else(|| BdrError::field(format!("{kctx}: must be an object")))?;
                        for (pair_key, target) in pairs {
                            if !target.is_string() {
                                return Err(BdrError::field(format!(
                                    "{kctx}.`{pair_key}`: must be a string"
                                )));
                            }
                        }
                    }
                    "cameraPairs" => {
                        let pairs = value
                            .as_array()
                            .ok_or_else(|| BdrError::field(format!("{kctx}: must be an array")))?;
                        for (i, target) in pairs.iter().enumerate() {
                            if !target.is_string() {
                                return Err(BdrError::field(format!(
                                    "{kctx}[{i}]: must be a string"
                                )));
                            }
                        }
                    }
                    _ => {}
                }
            }
        }
        let commands = file
            .get("commands")
            .and_then(Value::as_array)
            .ok_or_else(|| BdrError::field(format!("{fctx}: `commands` must be an array")))?;
        let mut has_option = false;
        let mut has_choice = false;
        for (i, command) in commands.iter().enumerate() {
            let cctx = format!("{fctx}.commands[{i}]");
            let command = command
                .as_object()
                .ok_or_else(|| BdrError::field(format!("{cctx}: must be an object")))?;
            drama_check_fields(command, &command_fields, false, &cctx)?;
            let cid = command
                .get("commandId")
                .and_then(Value::as_i64)
                .expect("commandId required + int by the field law");
            match command_name(cid) {
                Some("OPTION") => has_option = true,
                Some("CHOICE") => has_choice = true,
                Some(_) => {}
                None if cid == 100 => {
                    return Err(BdrError::field(format!(
                        "{cctx}: commandId 100 is the original's text-segment player — the estate command set does not reuse it (estate WAIT is 700; T4 freeze, non-reuse law)"
                    )));
                }
                None => {
                    return Err(BdrError::field(format!(
                        "{cctx}: commandId {cid} is not in the estate command set of the enrolled drama structure"
                    )));
                }
            }
        }
        // Choice law: OPTION headers live only in
        // choice files; CHOICE never nests inside one.
        if choice_files.contains(file_name.as_str()) {
            if has_choice {
                return Err(BdrError::field(format!(
                    "{fctx}: a CHOICE command inside a choice file — choices never nest inside a choice file"
                )));
            }
            if !has_option {
                return Err(BdrError::field(format!(
                    "{fctx}: choice file carries no OPTION header"
                )));
            }
        } else if has_option {
            return Err(BdrError::field(format!(
                "{fctx}: an OPTION header outside a choice file"
            )));
        }
    }
    Ok(())
}

/// The link kinds a `link-record/1` may carry, and the
/// kinds a cookbook structure may admit.
pub const LINK_KINDS: [&str; 3] = ["mcp-server", "app", "downstream-reference"];

/// Ache's registry namespace — the value a link
/// record's `namespace` carries when the link *is*
/// ache. The ache step law keys on the resolved link
/// document's namespace, never on the link's id alone.
pub const ACHE_NAMESPACE: &str = "io.github.NTRanch/ache";

/// Step keys that claim override authority over a
/// target server — the ache non-bypass law made
/// mechanical. A cookbook step carrying any of these
/// keys refuses by name (`BDR-ACHE`) in the intrinsic
/// pass, before any field law runs: a step is a
/// request record only, and a claim to arm a target,
/// alter its ceiling, bypass its `decide()`, or
/// convert its refusal is refused as what it is.
pub const FORBIDDEN_STEP_CLAIMS: [&str; 11] = [
    "arm",
    "arming",
    "bypass_decide",
    "ceiling_override",
    "clamp_on_refusal",
    "convert_refusal",
    "decide_bypass",
    "force_execute",
    "override_ceiling",
    "override_decide",
    "set_ceiling",
];

/// The cookbook step's full field set under the
/// format's own law. The enrolled structure's
/// `step_schema.step_fields` must cover the core (all
/// but `ache_request`); the relational pass re-checks
/// each step against the structure's declared set.
pub const STEP_FIELDS: [&str; 10] = [
    "step_id",
    "purpose",
    "link",
    "tool",
    "bindings",
    "gate",
    "expected_output",
    "verification",
    "failure_behaviour",
    "ache_request",
];

/// Step fields every step carries (all but the
/// ache-only `ache_request` block).
pub const STEP_CORE_FIELDS: [&str; 9] = [
    "step_id",
    "purpose",
    "link",
    "tool",
    "bindings",
    "gate",
    "expected_output",
    "verification",
    "failure_behaviour",
];

fn scan_step_claims(step: &Map<String, Value>, ctx: &str) -> BdrResult<()> {
    for key in step.keys() {
        if FORBIDDEN_STEP_CLAIMS.contains(&key.as_str()) {
            return Err(BdrError::ache(format!(
                "{ctx}: step claims `{key}` — a cookbook step is a request record only; it cannot arm a target, alter a ceiling, bypass decide(), or convert a refusal"
            )));
        }
    }
    Ok(())
}

fn validate_cookbook_structure(document: &Value) -> BdrResult<()> {
    let ctx = "cookbook-template";
    let obj = document.as_object().expect("envelope checked object");
    exact_fields(
        obj,
        &[
            "format",
            "id",
            "version",
            "provenance",
            "step_schema",
            "link_kinds",
            "ache_law",
            "execution_law",
        ],
        ctx,
    )?;
    let schema = req_obj(obj, "step_schema", ctx)?;
    exact_fields(
        schema,
        &["step_fields", "failure_behaviours", "binding_rule"],
        &format!("{ctx}.step_schema"),
    )?;
    let step_fields = str_arr(
        schema.get("step_fields").expect("field present"),
        &format!("{ctx}.step_schema.step_fields"),
    )?;
    for field in STEP_CORE_FIELDS {
        if !step_fields.iter().any(|f| f == field) {
            return Err(BdrError::field(format!(
                "{ctx}.step_schema: `step_fields` must admit the step core field `{field}`"
            )));
        }
    }
    let behaviours = str_arr(
        schema.get("failure_behaviours").expect("field present"),
        &format!("{ctx}.step_schema.failure_behaviours"),
    )?;
    if !behaviours.iter().any(|b| b == "stop") {
        return Err(BdrError::field(format!(
            "{ctx}.step_schema: `failure_behaviours` must admit `stop` — a cookbook can always stop"
        )));
    }
    req_str(schema, "binding_rule", &format!("{ctx}.step_schema"))?;
    let kinds = str_arr(
        obj.get("link_kinds").expect("field present"),
        &format!("{ctx}.link_kinds"),
    )?;
    for kind in &kinds {
        if !LINK_KINDS.contains(&kind.as_str()) {
            return Err(BdrError::field(format!(
                "{ctx}.link_kinds: unknown link kind `{kind}`"
            )));
        }
    }
    req_str(obj, "ache_law", ctx)?;
    req_str(obj, "execution_law", ctx)?;
    Ok(())
}

fn opt_str(obj: &Map<String, Value>, field: &str, ctx: &str) -> BdrResult<Option<String>> {
    match obj.get(field) {
        Some(Value::Null) => Ok(None),
        Some(v) => {
            let text = v.as_str().ok_or_else(|| {
                BdrError::field(format!("{ctx}: `{field}` must be a string or null"))
            })?;
            if text.trim().is_empty() {
                return Err(BdrError::field(format!(
                    "{ctx}: `{field}` must be non-empty when present"
                )));
            }
            Ok(Some(text.to_string()))
        }
        None => Err(BdrError::field(format!("{ctx}: missing field `{field}`"))),
    }
}

fn validate_link_record(document: &Value) -> BdrResult<()> {
    let ctx = "link-record";
    let obj = document.as_object().expect("envelope checked object");
    exact_fields(
        obj,
        &[
            "format",
            "id",
            "version",
            "provenance",
            "title",
            "kind",
            "namespace",
            "repository",
            "role",
            "tool_groups",
            "directions",
            "bloch_note",
            "version_source",
        ],
        ctx,
    )?;
    req_str(obj, "title", ctx)?;
    let kind = req_str(obj, "kind", ctx)?;
    if !LINK_KINDS.contains(&kind) {
        return Err(BdrError::field(format!(
            "{ctx}: unknown link kind `{kind}`"
        )));
    }
    // A server link names its registry namespace; an
    // app or downstream reference may carry null where
    // no namespace exists. A present value is a real
    // one (non-empty), never a placeholder.
    opt_str(obj, "namespace", ctx)?;
    opt_str(obj, "repository", ctx)?;
    req_str(obj, "role", ctx)?;
    str_arr(
        obj.get("tool_groups").expect("field present"),
        &format!("{ctx}.tool_groups"),
    )?;
    str_arr(
        obj.get("directions").expect("field present"),
        &format!("{ctx}.directions"),
    )?;
    req_str(obj, "bloch_note", ctx)?;
    req_str(obj, "version_source", ctx)?;
    Ok(())
}

fn validate_skill_record(document: &Value) -> BdrResult<()> {
    let ctx = "skill-record";
    let obj = document.as_object().expect("envelope checked object");
    exact_fields(
        obj,
        &[
            "format",
            "id",
            "version",
            "provenance",
            "title",
            "summary",
            "dependencies",
            "body",
        ],
        ctx,
    )?;
    req_str(obj, "title", ctx)?;
    req_str(obj, "summary", ctx)?;
    // Dependencies are names — skills, servers,
    // libraries the skill relies on — recorded as
    // data. They are not enrolment references and are
    // never resolved against the catalogue.
    str_arr_maybe_empty(
        obj.get("dependencies").expect("field present"),
        &format!("{ctx}.dependencies"),
    )?;
    req_str(obj, "body", ctx)?;
    Ok(())
}

fn validate_cookbook(document: &Value) -> BdrResult<()> {
    let ctx = "cookbook";
    let obj = document.as_object().expect("envelope checked object");
    exact_fields(
        obj,
        &[
            "format",
            "id",
            "version",
            "provenance",
            "base_template",
            "title",
            "summary",
            "parameters",
            "links",
            "steps",
        ],
        ctx,
    )?;
    read_base_template(document, ctx, "cookbook-template/1")?;
    req_str(obj, "title", ctx)?;
    req_str(obj, "summary", ctx)?;
    let parameters = obj
        .get("parameters")
        .and_then(Value::as_array)
        .ok_or_else(|| BdrError::field(format!("{ctx}: `parameters` must be an array")))?;
    let mut seen_params = std::collections::BTreeSet::new();
    for (i, parameter) in parameters.iter().enumerate() {
        let pctx = format!("{ctx}.parameters[{i}]");
        let parameter = parameter
            .as_object()
            .ok_or_else(|| BdrError::field(format!("{pctx}: must be an object")))?;
        exact_fields(
            parameter,
            &["name", "type", "required", "description"],
            &pctx,
        )?;
        let name = req_str(parameter, "name", &pctx)?.to_string();
        if !seen_params.insert(name.clone()) {
            return Err(BdrError::field(format!(
                "{pctx}: duplicate parameter `{name}`"
            )));
        }
        req_str(parameter, "type", &pctx)?;
        if parameter.get("required").and_then(Value::as_bool).is_none() {
            return Err(BdrError::field(format!(
                "{pctx}: `required` must be a boolean"
            )));
        }
        req_str(parameter, "description", &pctx)?;
    }
    let links = req_arr(obj, "links", ctx)?;
    let mut seen_links = std::collections::BTreeSet::new();
    for (i, link) in links.iter().enumerate() {
        let lctx = format!("{ctx}.links[{i}]");
        let link = link
            .as_object()
            .ok_or_else(|| BdrError::field(format!("{lctx}: must be an object")))?;
        exact_fields(link, &["id", "sha256"], &lctx)?;
        let link_id = req_str(link, "id", &lctx)?.to_string();
        if !seen_links.insert(link_id.clone()) {
            return Err(BdrError::field(format!(
                "{lctx}: duplicate link `{link_id}`"
            )));
        }
        req_sha256(link, "sha256", &lctx)?;
    }
    let steps = req_arr(obj, "steps", ctx)?;
    let mut seen_steps = std::collections::BTreeSet::new();
    for (i, step) in steps.iter().enumerate() {
        let sctx = format!("{ctx}.steps[{i}]");
        let step = step
            .as_object()
            .ok_or_else(|| BdrError::field(format!("{sctx}: must be an object")))?;
        // The claim scan runs before field law: an
        // override claim refuses as an override claim
        // (BDR-ACHE), never as a generic unknown field.
        scan_step_claims(step, &sctx)?;
        fields_within(step, &STEP_FIELDS, &sctx)?;
        for field in STEP_CORE_FIELDS {
            if !step.contains_key(field) {
                return Err(BdrError::field(format!("{sctx}: missing field `{field}`")));
            }
        }
        let step_id = req_str(step, "step_id", &sctx)?.to_string();
        if !seen_steps.insert(step_id.clone()) {
            return Err(BdrError::field(format!(
                "{sctx}: duplicate step_id `{step_id}`"
            )));
        }
        let sctx = format!("{sctx} (`{step_id}`)");
        req_str(step, "purpose", &sctx)?;
        req_str(step, "link", &sctx)?;
        req_str(step, "tool", &sctx)?;
        let bindings = req_obj(step, "bindings", &sctx)?;
        for (name, value) in bindings {
            if !(value.is_string() || value.is_number() || value.is_boolean()) {
                return Err(BdrError::field(format!(
                    "{sctx}.bindings: binding `{name}` must be a scalar (a parameter reference, a step output reference, or a literal)"
                )));
            }
        }
        match step.get("gate") {
            Some(Value::Null) => {}
            Some(v) => {
                let gate = v.as_str().ok_or_else(|| {
                    BdrError::field(format!("{sctx}: `gate` must be a string or null"))
                })?;
                if gate.trim().is_empty() {
                    return Err(BdrError::field(format!(
                        "{sctx}: `gate` must be non-empty when present"
                    )));
                }
            }
            None => unreachable!("core field presence checked above"),
        }
        req_str(step, "expected_output", &sctx)?;
        req_str(step, "verification", &sctx)?;
        req_str(step, "failure_behaviour", &sctx)?;
        if let Some(request) = step.get("ache_request") {
            let request = request.as_object().ok_or_else(|| {
                BdrError::field(format!("{sctx}: `ache_request` must be an object"))
            })?;
            exact_fields(
                request,
                &["stop_path", "failure_path"],
                &format!("{sctx}.ache_request"),
            )?;
            req_str(request, "stop_path", &format!("{sctx}.ache_request"))?;
            req_str(request, "failure_path", &format!("{sctx}.ache_request"))?;
        }
    }
    Ok(())
}

/// The cookbook link pass (driven by the store, which
/// has already resolved the declared `links[]` against
/// enrolled link records and refused absent, pending,
/// and freeze-mismatched links by name): every step
/// names a declared link, and the ache law binds per
/// step against the resolved link's namespace.
pub fn validate_cookbook_links(document: &Value, links: &[(String, Value)]) -> BdrResult<()> {
    let ctx = "cookbook";
    let obj = document.as_object().expect("envelope checked object");
    let declared: Vec<String> = obj
        .get("links")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(|l| l.get("id").and_then(Value::as_str).map(str::to_string))
                .collect()
        })
        .unwrap_or_default();
    let steps = obj
        .get("steps")
        .and_then(Value::as_array)
        .expect("intrinsic pass checked steps");
    for (i, step) in steps.iter().enumerate() {
        let step = step.as_object().expect("intrinsic pass checked step");
        let step_id = step
            .get("step_id")
            .and_then(Value::as_str)
            .unwrap_or_default();
        let sctx = format!("{ctx}.steps[{i}] (`{step_id}`)");
        let link_id = step.get("link").and_then(Value::as_str).unwrap_or_default();
        if !declared.iter().any(|d| d == link_id) {
            return Err(BdrError::field(format!(
                "{sctx}: link `{link_id}` is not among the cookbook's declared links — a step targets only a link the cookbook declares and pins"
            )));
        }
        let link_doc = links
            .iter()
            .find(|(id, _)| id == link_id)
            .map(|(_, doc)| doc)
            .expect("store resolved every declared link");
        let is_ache = link_doc.get("namespace").and_then(Value::as_str) == Some(ACHE_NAMESPACE);
        if is_ache {
            let gate = step.get("gate").and_then(Value::as_str).unwrap_or_default();
            if gate.trim().is_empty() {
                return Err(BdrError::ache(format!(
                    "{sctx}: an ache step names the explicit operator gate — this step's `gate` is empty"
                )));
            }
            if !step.contains_key("ache_request") {
                return Err(BdrError::ache(format!(
                    "{sctx}: an ache step carries an `ache_request` block naming its stop path and failure path — this step carries none"
                )));
            }
        } else if step.contains_key("ache_request") {
            return Err(BdrError::field(format!(
                "{sctx}: `ache_request` rides only on a step whose link is ache; link `{link_id}` is not ache"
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
        "moondeep-style/1" | "strobe-style/1" => {
            validate_style_instance_against_base(document, base)
        }
        "corrective-layer-template/1"
        | "part-kit-template/1"
        | "panel-organisation-template/1"
        | "rig2d-carrier-template/1" => validate_charcon_instance_against_base(document, base),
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
        "cookbook/1" => {
            let ctx = "cookbook";
            let schema = base
                .get("step_schema")
                .and_then(Value::as_object)
                .ok_or_else(|| {
                    BdrError::field("base structure: missing `step_schema` object".to_string())
                })?;
            let step_fields_value = schema.get("step_fields").cloned().unwrap_or(Value::Null);
            let admitted = str_arr(&step_fields_value, "base structure step_schema.step_fields")?;
            let behaviours_value = schema
                .get("failure_behaviours")
                .cloned()
                .unwrap_or(Value::Null);
            let behaviours = str_arr(
                &behaviours_value,
                "base structure step_schema.failure_behaviours",
            )?;
            let obj = document.as_object().expect("envelope checked object");
            let steps = obj
                .get("steps")
                .and_then(Value::as_array)
                .expect("intrinsic pass checked steps");
            for (i, step) in steps.iter().enumerate() {
                let step = step.as_object().expect("intrinsic pass checked step");
                let step_id = step
                    .get("step_id")
                    .and_then(Value::as_str)
                    .unwrap_or_default();
                let sctx = format!("{ctx}.steps[{i}] (`{step_id}`)");
                for key in step.keys() {
                    if !admitted.contains(key) {
                        return Err(BdrError::field(format!(
                            "{sctx}: unknown field `{key}` (not admitted by the cookbook structure's step schema)"
                        )));
                    }
                }
                let behaviour = step
                    .get("failure_behaviour")
                    .and_then(Value::as_str)
                    .unwrap_or_default();
                if !behaviours.iter().any(|b| b == behaviour) {
                    return Err(BdrError::field(format!(
                        "{sctx}: failure_behaviour `{behaviour}` is not admitted by the cookbook structure (admitted: {})",
                        behaviours.join(", ")
                    )));
                }
            }
            Ok(())
        }
        "manga-page-spec/1" => {
            // The manga relational pass: every field the
            // spec uses must be admitted by the enrolled
            // page-spec structure's vocabulary, and the
            // reading direction must be one it admits.
            let ctx = "manga-page-spec";
            let admitted = |field: &str| -> Vec<String> {
                base.get(field)
                    .and_then(Value::as_array)
                    .map(|arr| {
                        arr.iter()
                            .filter_map(|v| v.as_str().map(str::to_string))
                            .collect()
                    })
                    .unwrap_or_default()
            };
            let check_keys = |obj: &Map<String, Value>,
                              fields: &[String],
                              where_: &str|
             -> BdrResult<()> {
                for key in obj.keys() {
                    if !fields.iter().any(|f| f == key) {
                        return Err(BdrError::field(format!(
                            "{ctx}: {where_}: unknown field `{key}` (not admitted by the manga structure)"
                        )));
                    }
                }
                Ok(())
            };
            let spec = document
                .get("spec")
                .and_then(Value::as_object)
                .expect("intrinsic pass checked spec");
            check_keys(spec, &admitted("top_level_fields"), "spec")?;
            let directions = admitted("reading_directions");
            let direction = spec
                .get("reading_direction")
                .and_then(Value::as_str)
                .unwrap_or_default();
            if !directions.iter().any(|d| d == direction) {
                return Err(BdrError::field(format!(
                    "{ctx}: reading_direction `{direction}` is not admitted by the manga structure (admitted: {})",
                    directions.join(", ")
                )));
            }
            if let Some(page) = spec.get("page").and_then(Value::as_object) {
                check_keys(page, &admitted("page_fields"), "spec.page")?;
                if let Some(bw) = page.get("bw").and_then(Value::as_object) {
                    check_keys(bw, &admitted("bw_fields"), "spec.page.bw")?;
                }
            }
            if let Some(font) = spec.get("font").and_then(Value::as_object) {
                check_keys(font, &admitted("font_fields"), "spec.font")?;
            }
            if let Some(bw) = spec.get("bw").and_then(Value::as_object) {
                check_keys(bw, &admitted("bw_fields"), "spec.bw")?;
            }
            let row_fields = admitted("row_fields");
            let panel_fields = admitted("panel_fields");
            let art_fields = admitted("art_fields");
            let tone_fields = admitted("tone_fields");
            let balloon_fields = admitted("balloon_fields");
            let gen_fields = admitted("gen_fields");
            let bw_fields = admitted("bw_fields");
            let rows = spec
                .get("rows")
                .and_then(Value::as_array)
                .expect("intrinsic pass checked rows");
            for (ri, row) in rows.iter().enumerate() {
                let row = row.as_object().expect("spec rows are objects");
                check_keys(row, &row_fields, &format!("spec.rows[{ri}]"))?;
                let panels = row
                    .get("panels")
                    .and_then(Value::as_array)
                    .cloned()
                    .unwrap_or_default();
                for (pi, panel) in panels.iter().enumerate() {
                    let panel = panel.as_object().expect("spec panels are objects");
                    let pctx = format!("spec.rows[{ri}].panels[{pi}]");
                    check_keys(panel, &panel_fields, &pctx)?;
                    if let Some(art) = panel.get("art").and_then(Value::as_object) {
                        check_keys(art, &art_fields, &format!("{pctx}.art"))?;
                    }
                    if let Some(tone) = panel.get("tone").and_then(Value::as_object) {
                        check_keys(tone, &tone_fields, &format!("{pctx}.tone"))?;
                    }
                    if let Some(gen_block) = panel.get("gen").and_then(Value::as_object) {
                        check_keys(gen_block, &gen_fields, &format!("{pctx}.gen"))?;
                    }
                    if let Some(bw) = panel.get("bw").and_then(Value::as_object) {
                        check_keys(bw, &bw_fields, &format!("{pctx}.bw"))?;
                    }
                    if let Some(balloons) = panel.get("balloons").and_then(Value::as_array) {
                        for (bi, balloon) in balloons.iter().enumerate() {
                            let balloon = balloon.as_object().expect("spec balloons are objects");
                            check_keys(
                                balloon,
                                &balloon_fields,
                                &format!("{pctx}.balloons[{bi}]"),
                            )?;
                        }
                    }
                }
            }
            Ok(())
        }
        "ache-game-declaration/1" => {
            let ctx = "ache-game-declaration";
            let kind = document
                .get("kind")
                .and_then(Value::as_str)
                .unwrap_or_default();
            let kinds = base
                .get("kinds")
                .and_then(Value::as_array)
                .ok_or_else(|| {
                    BdrError::field("base structure: missing `kinds` array".to_string())
                })?;
            let mut admitted: Option<Vec<String>> = None;
            for entry in kinds {
                if entry.get("kind").and_then(Value::as_str) == Some(kind) {
                    let fields = entry.get("fields").ok_or_else(|| {
                        BdrError::field(format!(
                            "base structure: kind `{kind}` carries no `fields`"
                        ))
                    })?;
                    admitted = Some(str_arr(fields, "base structure kind fields")?);
                }
            }
            let admitted = admitted.ok_or_else(|| {
                BdrError::field(format!(
                    "{ctx}: kind `{kind}` is not admitted by the base structure"
                ))
            })?;
            let obj = document.as_object().expect("envelope checked object");
            for key in obj.keys() {
                if !admitted.contains(key) {
                    return Err(BdrError::field(format!(
                        "{ctx}: field `{key}` is not admitted by the base structure for kind `{kind}`"
                    )));
                }
            }
            Ok(())
        }
        "haptic-template/1" => {
            let ctx = "haptic-template";
            let kind = document
                .get("kind")
                .and_then(Value::as_str)
                .unwrap_or_default();
            let kinds = base
                .get("kinds")
                .and_then(Value::as_array)
                .ok_or_else(|| {
                    BdrError::field("base structure: missing `kinds` array".to_string())
                })?;
            let mut admitted: Option<Vec<String>> = None;
            for entry in kinds {
                if entry.get("kind").and_then(Value::as_str) == Some(kind) {
                    let fields = entry.get("fields").ok_or_else(|| {
                        BdrError::field(format!(
                            "base structure: kind `{kind}` carries no `fields`"
                        ))
                    })?;
                    admitted = Some(str_arr(fields, "base structure kind fields")?);
                }
            }
            let admitted = admitted.ok_or_else(|| {
                BdrError::field(format!(
                    "{ctx}: kind `{kind}` is not admitted by the base structure"
                ))
            })?;
            let obj = document.as_object().expect("envelope checked object");
            for key in obj.keys() {
                if !admitted.contains(key) {
                    return Err(BdrError::field(format!(
                        "{ctx}: field `{key}` is not admitted by the base structure for kind `{kind}`"
                    )));
                }
            }
            let base_classes = str_arr(
                base.get("device_classes").ok_or_else(|| {
                    BdrError::field("base structure: missing `device_classes`".to_string())
                })?,
                "base structure device_classes",
            )?;
            if let Some(classes) = document.get("device_classes").and_then(Value::as_array) {
                for class in classes {
                    let class = class.as_str().unwrap_or_default();
                    if !base_classes.iter().any(|c| c == class) {
                        return Err(BdrError::field(format!(
                            "{ctx}: device class `{class}` is not in the base structure's vocabulary"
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

/// The kotama-style family's style-spec structure: the
/// six register axes as field vocabulary plus binding
/// law (local-kotama-style pipeline, census lane
/// kotama-style-pipeline-20261201). The template carries
/// vocabulary only — grammar values bind from the
/// pinned census spec, never from this document.
fn validate_kotama_style_spec(document: &Value) -> BdrResult<()> {
    let ctx = "kotama-style-spec";
    let obj = document.as_object().expect("envelope checked object");
    exact_fields(
        obj,
        &[
            "format",
            "id",
            "version",
            "provenance",
            "axes",
            "binding_law",
            "source_law",
            "spec_fields",
        ],
        ctx,
    )?;
    let axes = req_arr(obj, "axes", ctx)?;
    for (i, entry) in axes.iter().enumerate() {
        let ectx = format!("{ctx}.axes[{i}]");
        let entry = entry
            .as_object()
            .ok_or_else(|| BdrError::field(format!("{ectx}: must be an object")))?;
        exact_fields(entry, &["fields", "name", "rule"], &ectx)?;
        req_str(entry, "name", &ectx)?;
        req_str(entry, "rule", &ectx)?;
        let fields = entry.get("fields").cloned().unwrap_or(Value::Null);
        str_arr(&fields, &format!("{ectx}.fields"))?;
    }
    req_str(obj, "binding_law", ctx)?;
    req_str(obj, "source_law", ctx)?;
    let spec_fields = obj.get("spec_fields").cloned().unwrap_or(Value::Null);
    str_arr(&spec_fields, &format!("{ctx}.spec_fields"))?;
    Ok(())
}

/// The kotama-style family's job structure: the field
/// vocabulary of a per-character job file plus its
/// instance skeleton. The skeleton's `format` must name
/// this kind, and its top-level fields must be exactly
/// the admitted `top_level_fields` vocabulary.
fn validate_kotama_job(document: &Value) -> BdrResult<()> {
    let ctx = "kotama-job";
    let obj = document.as_object().expect("envelope checked object");
    exact_fields(
        obj,
        &[
            "format",
            "id",
            "version",
            "provenance",
            "budget_fields",
            "delivery_fields",
            "gate_vocabulary",
            "instance_skeleton",
            "refusals",
            "shot_classes",
            "shot_fields",
            "should_axes",
            "source_law",
            "style_spec_fields",
            "subject_fields",
            "top_level_fields",
        ],
        ctx,
    )?;
    for field in [
        "budget_fields",
        "delivery_fields",
        "gate_vocabulary",
        "refusals",
        "shot_classes",
        "shot_fields",
        "should_axes",
        "style_spec_fields",
        "subject_fields",
        "top_level_fields",
    ] {
        let value = obj.get(field).cloned().unwrap_or(Value::Null);
        str_arr(&value, &format!("{ctx}.{field}"))?;
    }
    req_str(obj, "source_law", ctx)?;
    let skeleton = req_obj(obj, "instance_skeleton", ctx)?;
    let sctx = format!("{ctx}.instance_skeleton");
    exact_fields(
        skeleton,
        &[
            "budget",
            "delivery",
            "format",
            "gates",
            "id",
            "provenance",
            "shot",
            "should",
            "style_spec",
            "subject",
            "version",
        ],
        &sctx,
    )?;
    let skeleton_format = req_str(skeleton, "format", &sctx)?;
    if skeleton_format != "kotama-job/1" {
        return Err(BdrError::field(format!(
            "{sctx}: `format` must be `kotama-job/1`, got `{skeleton_format}`"
        )));
    }
    Ok(())
}

/// The style-template family's structure: the field
/// vocabulary of a measured finish template — the
/// sections an instance carries, the admitted
/// census-spec fields, envelope term names, and
/// prompt-skeleton slot names, plus the census -> spec
/// -> strike -> finish-gate procedure (style-templates
/// lane 20261204). The structure carries vocabulary and
/// law only — measured values live in the instances,
/// never here.
fn validate_style_template(document: &Value) -> BdrResult<()> {
    let ctx = "style-template";
    let obj = document.as_object().expect("envelope checked object");
    exact_fields(
        obj,
        &[
            "format",
            "id",
            "version",
            "provenance",
            "sections",
            "spec_fields",
            "envelope_terms",
            "slot_names",
            "procedure",
            "binding_law",
            "source_law",
        ],
        ctx,
    )?;
    let sections = req_arr(obj, "sections", ctx)?;
    if sections.is_empty() {
        return Err(BdrError::field(format!(
            "{ctx}: `sections` must be non-empty"
        )));
    }
    for (i, entry) in sections.iter().enumerate() {
        let ectx = format!("{ctx}.sections[{i}]");
        let entry = entry
            .as_object()
            .ok_or_else(|| BdrError::field(format!("{ectx}: must be an object")))?;
        exact_fields(entry, &["fields", "name", "rule"], &ectx)?;
        req_str(entry, "name", &ectx)?;
        req_str(entry, "rule", &ectx)?;
        let fields = entry.get("fields").cloned().unwrap_or(Value::Null);
        str_arr(&fields, &format!("{ectx}.fields"))?;
    }
    for field in ["spec_fields", "envelope_terms", "slot_names"] {
        let value = obj.get(field).cloned().unwrap_or(Value::Null);
        str_arr(&value, &format!("{ctx}.{field}"))?;
    }
    req_str(obj, "procedure", ctx)?;
    req_str(obj, "binding_law", ctx)?;
    req_str(obj, "source_law", ctx)?;
    Ok(())
}

/// A style-template instance: one title's measured
/// finish template — the keeper census spec, the prompt
/// skeleton with identity slots, the negative register,
/// the acceptance envelope, and the censused keeper
/// sources pinned by sha256. The relational pass checks
/// every census-spec field, envelope term, and slot the
/// instance uses against the enrolled structure's
/// vocabulary.
fn validate_style_instance(document: &Value) -> BdrResult<()> {
    let format = document
        .get("format")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let ctx = if format == "moondeep-style/1" {
        "moondeep-style"
    } else {
        "strobe-style"
    };
    let obj = document.as_object().expect("envelope checked object");
    exact_fields(
        obj,
        &[
            "format",
            "id",
            "version",
            "provenance",
            "base_template",
            "title",
            "census_spec",
            "prompt_skeleton",
            "negative_register",
            "acceptance_envelope",
            "sources",
            "procedure",
        ],
        ctx,
    )?;
    read_base_template(document, ctx, "style-template/1")?;
    req_str(obj, "title", ctx)?;
    req_str(obj, "procedure", ctx)?;
    let spec = req_obj(obj, "census_spec", ctx)?;
    exact_fields(
        spec,
        &[
            "palette",
            "tone",
            "line",
            "skin",
            "eyes",
            "background",
            "finish",
        ],
        &format!("{ctx}.census_spec"),
    )?;
    let skeleton = req_obj(obj, "prompt_skeleton", ctx)?;
    let sctx = format!("{ctx}.prompt_skeleton");
    exact_fields(skeleton, &["skeleton", "slots", "sampler"], &sctx)?;
    req_str(skeleton, "skeleton", &sctx)?;
    let slots = skeleton.get("slots").cloned().unwrap_or(Value::Null);
    str_arr(&slots, &format!("{sctx}.slots"))?;
    let sampler = req_obj(skeleton, "sampler", &sctx)?;
    let smctx = format!("{sctx}.sampler");
    exact_fields(
        sampler,
        &[
            "route",
            "sampler_name",
            "scheduler",
            "cfg",
            "steps",
            "canvas",
        ],
        &smctx,
    )?;
    req_str(sampler, "route", &smctx)?;
    req_str(sampler, "sampler_name", &smctx)?;
    req_str(sampler, "scheduler", &smctx)?;
    req_str(sampler, "canvas", &smctx)?;
    for field in ["cfg", "steps"] {
        if !sampler.get(field).map(Value::is_number).unwrap_or(false) {
            return Err(BdrError::field(format!(
                "{smctx}: `{field}` must be a number"
            )));
        }
    }
    let negative = obj.get("negative_register").cloned().unwrap_or(Value::Null);
    let negative = str_arr(&negative, &format!("{ctx}.negative_register"))?;
    if negative.is_empty() {
        return Err(BdrError::field(format!(
            "{ctx}: `negative_register` must be non-empty — a style is defined by its NOTs as well"
        )));
    }
    let envelope = req_obj(obj, "acceptance_envelope", ctx)?;
    let ectx = format!("{ctx}.acceptance_envelope");
    exact_fields(envelope, &["terms", "law"], &ectx)?;
    req_str(envelope, "law", &ectx)?;
    let terms = req_arr(envelope, "terms", &ectx)?;
    if terms.is_empty() {
        return Err(BdrError::field(format!(
            "{ectx}: `terms` must be non-empty — an envelope with no terms gates nothing"
        )));
    }
    for (i, term) in terms.iter().enumerate() {
        let tctx = format!("{ectx}.terms[{i}]");
        let term = term
            .as_object()
            .ok_or_else(|| BdrError::field(format!("{tctx}: must be an object")))?;
        exact_fields(term, &["term", "min", "max"], &tctx)?;
        req_str(term, "term", &tctx)?;
        let min = term
            .get("min")
            .and_then(Value::as_f64)
            .ok_or_else(|| BdrError::field(format!("{tctx}: `min` must be a number")))?;
        let max = term
            .get("max")
            .and_then(Value::as_f64)
            .ok_or_else(|| BdrError::field(format!("{tctx}: `max` must be a number")))?;
        if min > max {
            return Err(BdrError::field(format!(
                "{tctx}: `min` ({min}) exceeds `max` ({max})"
            )));
        }
    }
    let sources = req_arr(obj, "sources", ctx)?;
    if sources.is_empty() {
        return Err(BdrError::field(format!(
            "{ctx}: `sources` must be non-empty — a census spec with no censused keepers is authored, not measured"
        )));
    }
    for (i, source) in sources.iter().enumerate() {
        let soctx = format!("{ctx}.sources[{i}]");
        let source = source
            .as_object()
            .ok_or_else(|| BdrError::field(format!("{soctx}: must be an object")))?;
        exact_fields(
            source,
            &["character", "path", "sha256", "face_bbox"],
            &soctx,
        )?;
        req_str(source, "character", &soctx)?;
        req_str(source, "path", &soctx)?;
        req_sha256(source, "sha256", &soctx)?;
        let bbox = req_arr(source, "face_bbox", &soctx)?;
        if bbox.len() != 4 {
            return Err(BdrError::field(format!(
                "{soctx}: `face_bbox` must carry exactly 4 fractions"
            )));
        }
        for value in bbox {
            let n = value.as_f64().ok_or_else(|| {
                BdrError::field(format!("{soctx}: `face_bbox` entries must be numbers"))
            })?;
            if !(0.0..=1.0).contains(&n) {
                return Err(BdrError::field(format!(
                    "{soctx}: `face_bbox` entry {n} is outside 0..=1"
                )));
            }
        }
    }
    Ok(())
}

/// The style-template relational pass: every
/// census-spec field, envelope term, and prompt slot
/// the instance uses must be admitted by the enrolled
/// structure's vocabulary.
fn validate_style_instance_against_base(document: &Value, base: &Value) -> BdrResult<()> {
    let format = document
        .get("format")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let ctx = if format == "moondeep-style/1" {
        "moondeep-style"
    } else {
        "strobe-style"
    };
    let admitted = |field: &str| -> Vec<String> {
        base.get(field)
            .and_then(Value::as_array)
            .map(|arr| {
                arr.iter()
                    .filter_map(|v| v.as_str().map(str::to_string))
                    .collect()
            })
            .unwrap_or_default()
    };
    let spec_fields = admitted("spec_fields");
    let spec = document
        .get("census_spec")
        .and_then(Value::as_object)
        .expect("intrinsic pass checked census_spec");
    for key in spec.keys() {
        if !spec_fields.iter().any(|f| f == key) {
            return Err(BdrError::field(format!(
                "{ctx}: census_spec field `{key}` is not admitted by the style-template structure (admitted: {})",
                spec_fields.join(", ")
            )));
        }
    }
    let term_names = admitted("envelope_terms");
    let terms = document
        .get("acceptance_envelope")
        .and_then(|e| e.get("terms"))
        .and_then(Value::as_array)
        .expect("intrinsic pass checked terms");
    for term in terms {
        let name = term.get("term").and_then(Value::as_str).unwrap_or_default();
        if !term_names.iter().any(|t| t == name) {
            return Err(BdrError::field(format!(
                "{ctx}: envelope term `{name}` is not admitted by the style-template structure (admitted: {})",
                term_names.join(", ")
            )));
        }
    }
    let slot_names = admitted("slot_names");
    let slots = document
        .get("prompt_skeleton")
        .and_then(|s| s.get("slots"))
        .and_then(Value::as_array)
        .expect("intrinsic pass checked slots");
    for slot in slots {
        let name = slot.as_str().unwrap_or_default();
        if !slot_names.iter().any(|s| s == name) {
            return Err(BdrError::field(format!(
                "{ctx}: prompt slot `{name}` is not admitted by the style-template structure (admitted: {})",
                slot_names.join(", ")
            )));
        }
    }
    Ok(())
}

/// The character-construction family's structure: the
/// section vocabulary, admitted spec fields, gate term
/// names, and template kinds of the character-construction
/// mechanism templates (tooling tranche T4,
/// game-character-re-studies 20261204) — corrective-layer,
/// part-kit, panel-organisation, and 2D-rig carrier
/// templates, plus the census -> spec -> build -> gate
/// procedure. The structure carries vocabulary and law
/// only — mechanisms and measured calibration live in
/// the instances, never here.
fn validate_charcon_template(document: &Value) -> BdrResult<()> {
    let ctx = "character-construction";
    let obj = document.as_object().expect("envelope checked object");
    exact_fields(
        obj,
        &[
            "format",
            "id",
            "version",
            "provenance",
            "sections",
            "spec_fields",
            "gate_terms",
            "template_kinds",
            "procedure",
            "binding_law",
            "source_law",
        ],
        ctx,
    )?;
    let sections = req_arr(obj, "sections", ctx)?;
    if sections.is_empty() {
        return Err(BdrError::field(format!(
            "{ctx}: `sections` must be non-empty"
        )));
    }
    for (i, entry) in sections.iter().enumerate() {
        let ectx = format!("{ctx}.sections[{i}]");
        let entry = entry
            .as_object()
            .ok_or_else(|| BdrError::field(format!("{ectx}: must be an object")))?;
        exact_fields(entry, &["fields", "name", "rule"], &ectx)?;
        req_str(entry, "name", &ectx)?;
        req_str(entry, "rule", &ectx)?;
        let fields = entry.get("fields").cloned().unwrap_or(Value::Null);
        str_arr(&fields, &format!("{ectx}.fields"))?;
    }
    for field in ["spec_fields", "gate_terms", "template_kinds"] {
        let value = obj.get(field).cloned().unwrap_or(Value::Null);
        str_arr(&value, &format!("{ctx}.{field}"))?;
    }
    req_str(obj, "procedure", ctx)?;
    req_str(obj, "binding_law", ctx)?;
    req_str(obj, "source_law", ctx)?;
    Ok(())
}

/// A character-construction instance: one mechanism
/// template — the mechanism statement, the construction
/// spec in the structure's admitted vocabulary, the
/// reference census statistics carried as calibration,
/// the build gate, and an estate-authored worked
/// example. The relational pass checks every spec key,
/// gate term, section, and the template kind against
/// the enrolled structure's vocabulary.
fn validate_charcon_instance(document: &Value) -> BdrResult<()> {
    let format = document
        .get("format")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let ctx = format.trim_end_matches("/1");
    let obj = document.as_object().expect("envelope checked object");
    exact_fields(
        obj,
        &[
            "format",
            "id",
            "version",
            "provenance",
            "base_template",
            "template_kind",
            "mechanism",
            "sections",
            "spec",
            "calibration",
            "gate",
            "example",
            "procedure",
        ],
        ctx,
    )?;
    read_base_template(document, ctx, "character-construction/1")?;
    req_str(obj, "template_kind", ctx)?;
    req_str(obj, "mechanism", ctx)?;
    req_str(obj, "procedure", ctx)?;
    let sections = obj.get("sections").cloned().unwrap_or(Value::Null);
    let sections = str_arr(&sections, &format!("{ctx}.sections"))?;
    if sections.is_empty() {
        return Err(BdrError::field(format!(
            "{ctx}: `sections` must be non-empty"
        )));
    }
    let spec = req_obj(obj, "spec", ctx)?;
    if spec.is_empty() {
        return Err(BdrError::field(format!(
            "{ctx}: `spec` must be non-empty — a construction template with no spec builds nothing"
        )));
    }
    let calibration = req_obj(obj, "calibration", ctx)?;
    let cctx = format!("{ctx}.calibration");
    exact_fields(calibration, &["source_study", "statistics"], &cctx)?;
    req_str(calibration, "source_study", &cctx)?;
    let statistics = calibration
        .get("statistics")
        .cloned()
        .unwrap_or(Value::Null);
    let statistics = str_arr(&statistics, &format!("{cctx}.statistics"))?;
    if statistics.is_empty() {
        return Err(BdrError::field(format!(
            "{cctx}: `statistics` must be non-empty — calibration is measured census statistics, not adjectives"
        )));
    }
    let gate = req_obj(obj, "gate", ctx)?;
    let gctx = format!("{ctx}.gate");
    exact_fields(gate, &["terms", "law"], &gctx)?;
    req_str(gate, "law", &gctx)?;
    let terms = req_arr(gate, "terms", &gctx)?;
    if terms.is_empty() {
        return Err(BdrError::field(format!(
            "{gctx}: `terms` must be non-empty — a gate with no terms gates nothing"
        )));
    }
    for (i, term) in terms.iter().enumerate() {
        let tctx = format!("{gctx}.terms[{i}]");
        let term = term
            .as_object()
            .ok_or_else(|| BdrError::field(format!("{tctx}: must be an object")))?;
        exact_fields(term, &["term", "min", "max"], &tctx)?;
        req_str(term, "term", &tctx)?;
        let min = term
            .get("min")
            .and_then(Value::as_f64)
            .ok_or_else(|| BdrError::field(format!("{tctx}: `min` must be a number")))?;
        let max = term
            .get("max")
            .and_then(Value::as_f64)
            .ok_or_else(|| BdrError::field(format!("{tctx}: `max` must be a number")))?;
        if min > max {
            return Err(BdrError::field(format!(
                "{tctx}: `min` ({min}) exceeds `max` ({max})"
            )));
        }
    }
    let example = req_obj(obj, "example", ctx)?;
    let ectx = format!("{ctx}.example");
    exact_fields(example, &["name", "description"], &ectx)?;
    req_str(example, "name", &ectx)?;
    req_str(example, "description", &ectx)?;
    Ok(())
}

/// The character-construction relational pass: every
/// spec key, gate term, and section the instance uses,
/// and its template kind, must be admitted by the
/// enrolled structure's vocabulary.
fn validate_charcon_instance_against_base(document: &Value, base: &Value) -> BdrResult<()> {
    let format = document
        .get("format")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let ctx = format.trim_end_matches("/1");
    let admitted = |field: &str| -> Vec<String> {
        base.get(field)
            .and_then(Value::as_array)
            .map(|arr| {
                arr.iter()
                    .filter_map(|v| v.as_str().map(str::to_string))
                    .collect()
            })
            .unwrap_or_default()
    };
    let kinds = admitted("template_kinds");
    let kind = document
        .get("template_kind")
        .and_then(Value::as_str)
        .unwrap_or_default();
    if !kinds.iter().any(|k| k == kind) {
        return Err(BdrError::field(format!(
            "{ctx}: template kind `{kind}` is not admitted by the character-construction structure (admitted: {})",
            kinds.join(", ")
        )));
    }
    let spec_fields = admitted("spec_fields");
    let spec = document
        .get("spec")
        .and_then(Value::as_object)
        .expect("intrinsic pass checked spec");
    for key in spec.keys() {
        if !spec_fields.iter().any(|f| f == key) {
            return Err(BdrError::field(format!(
                "{ctx}: spec field `{key}` is not admitted by the character-construction structure (admitted: {})",
                spec_fields.join(", ")
            )));
        }
    }
    let term_names = admitted("gate_terms");
    let terms = document
        .get("gate")
        .and_then(|g| g.get("terms"))
        .and_then(Value::as_array)
        .expect("intrinsic pass checked terms");
    for term in terms {
        let name = term.get("term").and_then(Value::as_str).unwrap_or_default();
        if !term_names.iter().any(|t| t == name) {
            return Err(BdrError::field(format!(
                "{ctx}: gate term `{name}` is not admitted by the character-construction structure (admitted: {})",
                term_names.join(", ")
            )));
        }
    }
    let section_names: Vec<String> = base
        .get("sections")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(|s| s.get("name").and_then(Value::as_str).map(str::to_string))
                .collect()
        })
        .unwrap_or_default();
    let sections = document
        .get("sections")
        .and_then(Value::as_array)
        .expect("intrinsic pass checked sections");
    for section in sections {
        let name = section.as_str().unwrap_or_default();
        if !section_names.iter().any(|s| s == name) {
            return Err(BdrError::field(format!(
                "{ctx}: section `{name}` is not admitted by the character-construction structure (admitted: {})",
                section_names.join(", ")
            )));
        }
    }
    Ok(())
}

/// The game-pattern family's mechanism template: one
/// game-design mechanism, generalized and game-agnostic,
/// harvested from a named source game (AGW review
/// 2026-12-01, phase-3 adaptation lane P3-1). The
/// document carries the mechanism only — no assets, art,
/// text, or code from the source game. `origin_lane`
/// must name the harvesting lane (`agw-review-20261201`);
/// any other value refuses by name. `adoption` is the
/// pattern's standing in the estate: `candidate` (a
/// harvested mechanism, available for use) or `adopted`
/// (ruled a default — a pattern card other work follows).
fn validate_game_pattern(document: &Value) -> BdrResult<()> {
    let ctx = "game-pattern-template";
    let obj = document.as_object().expect("envelope checked object");
    exact_fields(
        obj,
        &[
            "format",
            "id",
            "version",
            "provenance",
            "pattern_kind",
            "mechanism",
            "inputs",
            "state",
            "rules",
            "gates",
            "source_game",
            "origin_lane",
            "adoption",
        ],
        ctx,
    )?;
    req_str(obj, "pattern_kind", ctx)?;
    req_str(obj, "mechanism", ctx)?;
    for field in ["inputs", "state", "rules", "gates"] {
        let value = obj.get(field).cloned().unwrap_or(Value::Null);
        str_arr(&value, &format!("{ctx}.{field}"))?;
    }
    req_str(obj, "source_game", ctx)?;
    let origin_lane = req_str(obj, "origin_lane", ctx)?;
    if origin_lane != "agw-review-20261201" {
        return Err(BdrError::field(format!(
            "{ctx}: `origin_lane` must be `agw-review-20261201`, got `{origin_lane}`"
        )));
    }
    let adoption = req_str(obj, "adoption", ctx)?;
    if !["candidate", "adopted"].contains(&adoption) {
        return Err(BdrError::field(format!(
            "{ctx}: unknown adoption `{adoption}` (admitted: candidate, adopted)"
        )));
    }
    Ok(())
}

/// The haptics family's format (`haptic-template/1`,
/// family `haptics`): one structure document
/// (`kind: "structure"`) admitting the instance kinds,
/// and instance documents discriminated by their `kind`
/// field — the alignment's §B.3 shape (OpenBLE × ache
/// study, tranche G2).
pub const HAPTIC_FORMAT: &str = "haptic-template/1";

/// The instance kinds the haptics structure of record
/// admits. `character-profile` enrols in the G2 landing
/// and `game-profile` in the G3 landing;
/// `scene-composition` is declared by the structure,
/// but its instance law has not landed — an instance of
/// it refuses by name until it does.
pub const HAPTIC_KINDS: [&str; 3] = ["character-profile", "game-profile", "scene-composition"];

/// The top-level fields of a `character-profile`
/// instance, in the structure's admitted order.
pub const HAPTIC_CHARACTER_PROFILE_FIELDS: [&str; 10] = [
    "base_template",
    "canon_source",
    "character",
    "device_classes",
    "format",
    "id",
    "kind",
    "patterns",
    "provenance",
    "version",
];

/// The top-level fields of a `game-profile` instance,
/// in the structure's admitted order.
pub const HAPTIC_GAME_PROFILE_FIELDS: [&str; 8] = [
    "base_template",
    "format",
    "id",
    "kind",
    "parameters",
    "profile",
    "provenance",
    "version",
];

/// The functions an `ache.game/v1` mapping may drive
/// (`FUNCTIONS` in ache's `mcp/src/game.rs`): the gate's
/// continuous and position functions. A different
/// vocabulary from the pattern device classes below —
/// game mappings name gate functions, patterns name
/// pattern functions, and the two never mix.
pub const HAPTIC_GAME_FUNCTIONS: [&str; 9] = [
    "Depth",
    "Fingering",
    "Oscillate",
    "Pump",
    "Rotate",
    "Stroke",
    "Suction",
    "Thrusting",
    "Vibrate",
];

/// The event kinds of `ache.game/v1` (`KINDS` in ache's
/// `game.rs`), as they appear in config.
pub const HAPTIC_GAME_KINDS: [&str; 4] = ["position", "pulse", "set", "threshold_stop"];

/// The declared-parameter types a game profile may use:
/// `string` binds an identifier (a source id or a device
/// id), `integer` binds a percent inside the position's
/// own range, `path` binds the game surface's socket
/// path.
pub const HAPTIC_GAME_PARAM_TYPES: [&str; 3] = ["integer", "path", "string"];

/// ache's game-surface bounds, restated from
/// `mcp/src/game.rs` and `validate_game` in ache's
/// `mcp/src/config.rs`: the enrolled profile is
/// validated under the same law ache validates a live
/// config under, with parameter slots in the per-title
/// positions the structure's law names.
pub const HAPTIC_GAME_TICK_MS_MIN: u64 = 100;
pub const HAPTIC_GAME_TICK_MS_MAX: u64 = 1_000;
pub const HAPTIC_GAME_SOURCES_MAX: usize = 16;
pub const HAPTIC_GAME_MAPPINGS_MAX: usize = 64;
pub const HAPTIC_GAME_SOURCE_ID_BYTES_MAX: usize = 64;
pub const HAPTIC_GAME_EVENT_BYTES_MAX: usize = 64;
pub const HAPTIC_GAME_DEVICE_BYTES_MAX: usize = 128;
pub const HAPTIC_GAME_GAIN_MIN: u64 = 1;
pub const HAPTIC_GAME_GAIN_MAX: u64 = 500;
pub const HAPTIC_GAME_CEILING_MAX: u64 = 100;
pub const HAPTIC_GAME_MAX_STRENGTH_MAX: u64 = 20;

/// The device classes a character profile may address:
/// ache's pattern function vocabulary (`Function::ALL`
/// in ache's `mcp/src/pattern.rs`) — the classes a
/// profile's curves name through their patterns'
/// `function` field.
pub const HAPTIC_DEVICE_CLASSES: [&str; 14] = [
    "AirPulse",
    "Generic",
    "Inflate",
    "Oscillate",
    "Pitch",
    "Rotate",
    "Roll",
    "StrokePosition",
    "StrokeSpeed",
    "Suction",
    "Surge",
    "Sway",
    "Twist",
    "Vibrate",
];

/// The block kinds of `ache.pattern/v1` (`BlockKind` in
/// ache's `pattern.rs`, snake_case on the wire).
pub const HAPTIC_PATTERN_BLOCK_KINDS: [&str; 3] = ["linear", "sine", "square"];

/// ache's pattern duration bound
/// (`PATTERN_DURATION_MS_MAX`): one pattern, loops
/// included, never exceeds thirty minutes.
pub const HAPTIC_PATTERN_DURATION_MS_MAX: u64 = 30 * 60 * 1000;

/// The BDR-ACHE vocabulary scan, extended to this
/// family (alignment §B.3): any key in
/// `FORBIDDEN_STEP_CLAIMS`, anywhere in the document
/// body at any depth, refuses by name (`BDR-ACHE`). A
/// haptic template is data under ache's gate; it cannot
/// express an arming, ceiling, or decide() claim
/// either.
fn scan_ache_claims(value: &Value, ctx: &str) -> BdrResult<()> {
    match value {
        Value::Object(obj) => {
            for (key, inner) in obj {
                if FORBIDDEN_STEP_CLAIMS.contains(&key.as_str()) {
                    return Err(BdrError::ache(format!(
                        "{ctx}: key `{key}` is an ache override claim — a haptic template is data under ache's gate; it cannot arm ache, alter its ceiling, bypass decide(), or convert a refusal"
                    )));
                }
                scan_ache_claims(inner, ctx)?;
            }
            Ok(())
        }
        Value::Array(items) => {
            for item in items {
                scan_ache_claims(item, ctx)?;
            }
            Ok(())
        }
        _ => Ok(()),
    }
}

/// The haptics structure: the kind vocabulary, the
/// device-class vocabulary, and the family's law
/// statements. The structure carries vocabulary and
/// law only — no profile content.
fn validate_haptic_structure(document: &Value) -> BdrResult<()> {
    let ctx = "haptic-template";
    let obj = document.as_object().expect("envelope checked object");
    exact_fields(
        obj,
        &[
            "ache_law",
            "consumption_law",
            "device_classes",
            "format",
            "id",
            "kind",
            "kinds",
            "pattern_law",
            "provenance",
            "version",
        ],
        ctx,
    )?;
    let kinds = req_arr(obj, "kinds", ctx)?;
    let mut seen: Vec<String> = Vec::new();
    for (i, entry) in kinds.iter().enumerate() {
        let ectx = format!("{ctx}.kinds[{i}]");
        let entry = entry
            .as_object()
            .ok_or_else(|| BdrError::field(format!("{ectx}: must be an object")))?;
        exact_fields(entry, &["fields", "kind", "law"], &ectx)?;
        let name = req_str(entry, "kind", &ectx)?;
        if !HAPTIC_KINDS.contains(&name) {
            return Err(BdrError::field(format!(
                "{ectx}: unknown instance kind `{name}`"
            )));
        }
        if seen.iter().any(|s| s == name) {
            return Err(BdrError::field(format!(
                "{ectx}: duplicate instance kind `{name}`"
            )));
        }
        seen.push(name.to_string());
        let fields = str_arr(
            entry.get("fields").expect("field present"),
            &format!("{ectx}.fields"),
        )?;
        req_str(entry, "law", &ectx)?;
        if name == "character-profile" {
            // The admitted field set of the kind that
            // enrols in this landing is the field law
            // the intrinsic pass enforces — the two
            // statements of it may not drift.
            let mut admitted = fields.clone();
            admitted.sort();
            let mut enforced: Vec<&str> = HAPTIC_CHARACTER_PROFILE_FIELDS.to_vec();
            enforced.sort();
            if admitted.iter().map(String::as_str).collect::<Vec<_>>() != enforced {
                return Err(BdrError::field(format!(
                    "{ectx}: `fields` must admit exactly the character-profile field law"
                )));
            }
        }
        if name == "game-profile" {
            // The same no-drift law for the kind whose
            // instance law lands with this tranche (G3).
            let mut admitted = fields.clone();
            admitted.sort();
            let mut enforced: Vec<&str> = HAPTIC_GAME_PROFILE_FIELDS.to_vec();
            enforced.sort();
            if admitted.iter().map(String::as_str).collect::<Vec<_>>() != enforced {
                return Err(BdrError::field(format!(
                    "{ectx}: `fields` must admit exactly the game-profile field law"
                )));
            }
        }
    }
    for name in HAPTIC_KINDS {
        if !seen.iter().any(|s| s == name) {
            return Err(BdrError::field(format!(
                "{ctx}.kinds: the structure must admit the kind `{name}`"
            )));
        }
    }
    let classes = str_arr(
        obj.get("device_classes").expect("field present"),
        &format!("{ctx}.device_classes"),
    )?;
    let mut class_seen: Vec<String> = Vec::new();
    for class in &classes {
        if !HAPTIC_DEVICE_CLASSES.contains(&class.as_str()) {
            return Err(BdrError::field(format!(
                "{ctx}.device_classes: unknown device class `{class}` (ache's pattern function vocabulary)"
            )));
        }
        if class_seen.contains(class) {
            return Err(BdrError::field(format!(
                "{ctx}.device_classes: duplicate device class `{class}`"
            )));
        }
        class_seen.push(class.clone());
    }
    req_str(obj, "pattern_law", ctx)?;
    req_str(obj, "ache_law", ctx)?;
    req_str(obj, "consumption_law", ctx)?;
    Ok(())
}

/// A non-negative integer field of an embedded pattern
/// spec: absent where `required` is false yields the
/// default; a non-integer (a float, a string, a
/// negative) refuses by name — ache's typed parse
/// refuses the same documents.
fn haptic_pattern_int(
    obj: &Map<String, Value>,
    field: &str,
    required: bool,
    default: u64,
    ctx: &str,
) -> BdrResult<u64> {
    match obj.get(field) {
        Some(value) => value.as_u64().ok_or_else(|| {
            BdrError::field(format!("{ctx}: `{field}` must be a non-negative integer"))
        }),
        None => {
            if required {
                Err(BdrError::field(format!("{ctx}: missing field `{field}`")))
            } else {
                Ok(default)
            }
        }
    }
}

/// One embedded `ache.pattern/v1` spec, validated
/// against ache's own load law (`Pattern::load` in
/// ache's `mcp/src/pattern.rs`) for the sections form —
/// the only form this family enrols. Returns the
/// pattern's function (its device class).
fn validate_ache_pattern(spec: &Value, ctx: &str) -> BdrResult<String> {
    let obj = spec
        .as_object()
        .ok_or_else(|| BdrError::field(format!("{ctx}: a pattern must be an object")))?;
    fields_within(
        obj,
        &[
            "format",
            "function",
            "id",
            "loop",
            "provenance",
            "scripted",
            "sections",
        ],
        ctx,
    )?;
    if obj.contains_key("scripted") {
        return Err(BdrError::field(format!(
            "{ctx}: `scripted` patterns are refused by this family — the enrolled form is the sections form of ache.pattern/v1; a scripted profile is a structure revision, not an enrolment"
        )));
    }
    let format = req_str(obj, "format", ctx)?;
    if format != "ache.pattern/v1" {
        return Err(BdrError::field(format!(
            "{ctx}: `format` must be `ache.pattern/v1`, got `{format}`"
        )));
    }
    let id = req_str(obj, "id", ctx)?;
    let id_ok = !id.is_empty()
        && id.len() <= 64
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b'.'));
    if !id_ok {
        return Err(BdrError::field(format!(
            "{ctx}: pattern id `{id}` must be 1..=64 bytes of letters, digits, `_`, `-`, `.`"
        )));
    }
    let function = req_str(obj, "function", ctx)?;
    if !HAPTIC_DEVICE_CLASSES.contains(&function) {
        return Err(BdrError::field(format!(
            "{ctx}: unknown function `{function}` (ache's pattern function vocabulary)"
        )));
    }
    if let Some(prov) = obj.get("provenance") {
        let prov = prov
            .as_object()
            .ok_or_else(|| BdrError::field(format!("{ctx}.provenance: must be an object")))?;
        fields_within(
            prov,
            &["creator", "source", "title"],
            &format!("{ctx}.provenance"),
        )?;
        for field in ["creator", "source", "title"] {
            if let Some(text) = prov.get(field) {
                let text = text.as_str().ok_or_else(|| {
                    BdrError::field(format!("{ctx}.provenance: `{field}` must be a string"))
                })?;
                if text.len() > 256 || text.chars().any(char::is_control) {
                    return Err(BdrError::field(format!(
                        "{ctx}.provenance: `{field}` is too long or carries control characters"
                    )));
                }
            }
        }
    }
    let repeat: u64 = match obj.get("loop") {
        Some(Value::String(s)) if s == "once" => 1,
        Some(Value::Object(o)) => {
            exact_fields(o, &["repeat"], &format!("{ctx}.loop"))?;
            let n = haptic_pattern_int(o, "repeat", true, 0, &format!("{ctx}.loop"))?;
            if n == 0 {
                return Err(BdrError::field(format!(
                    "{ctx}.loop: `repeat` must be at least 1; loops are finite only"
                )));
            }
            n
        }
        _ => {
            return Err(BdrError::field(format!(
                "{ctx}: `loop` must be \"once\" or {{\"repeat\": n}}"
            )));
        }
    };
    let sections = req_arr(obj, "sections", ctx)?;
    let mut per_loop_ms: u64 = 0;
    for (s, section) in sections.iter().enumerate() {
        let sctx = format!("{ctx}.sections[{s}]");
        let section = section
            .as_object()
            .ok_or_else(|| BdrError::field(format!("{sctx}: must be an object")))?;
        exact_fields(section, &["blocks"], &sctx)?;
        let blocks = req_arr(section, "blocks", &sctx)?;
        for (b, block) in blocks.iter().enumerate() {
            let bctx = format!("{sctx}.blocks[{b}]");
            let block = block
                .as_object()
                .ok_or_else(|| BdrError::field(format!("{bctx}: must be an object")))?;
            fields_within(
                block,
                &[
                    "bottom",
                    "duration_ms",
                    "falling",
                    "kind",
                    "loops",
                    "speed",
                    "top",
                ],
                &bctx,
            )?;
            let kind = req_str(block, "kind", &bctx)?;
            if !HAPTIC_PATTERN_BLOCK_KINDS.contains(&kind) {
                return Err(BdrError::field(format!(
                    "{bctx}: unknown block kind `{kind}`"
                )));
            }
            let top = haptic_pattern_int(block, "top", true, 0, &bctx)?;
            let bottom = haptic_pattern_int(block, "bottom", false, 0, &bctx)?;
            if top > 100 || bottom > 100 {
                return Err(BdrError::field(format!(
                    "{bctx}: `top` and `bottom` must be within 0..=100"
                )));
            }
            if bottom > top {
                return Err(BdrError::field(format!(
                    "{bctx}: `bottom` {bottom} > `top` {top}"
                )));
            }
            let duration_ms = haptic_pattern_int(block, "duration_ms", true, 0, &bctx)?;
            if duration_ms == 0 {
                return Err(BdrError::field(format!(
                    "{bctx}: `duration_ms` must be at least 1"
                )));
            }
            let loops = haptic_pattern_int(block, "loops", false, 1, &bctx)?;
            if loops == 0 {
                return Err(BdrError::field(format!(
                    "{bctx}: `loops` must be at least 1"
                )));
            }
            let speed: f64 = match block.get("speed") {
                Some(value) => value
                    .as_f64()
                    .ok_or_else(|| BdrError::field(format!("{bctx}: `speed` must be a number")))?,
                None => 1.0,
            };
            if !speed.is_finite() || speed <= 0.0 {
                return Err(BdrError::field(format!(
                    "{bctx}: `speed` must be finite and positive"
                )));
            }
            let falling: bool = match block.get("falling") {
                Some(value) => value.as_bool().ok_or_else(|| {
                    BdrError::field(format!("{bctx}: `falling` must be a boolean"))
                })?,
                None => false,
            };
            if falling && kind != "linear" {
                return Err(BdrError::field(format!(
                    "{bctx}: `falling` applies to linear blocks only"
                )));
            }
            if kind == "square" {
                if bottom != 0 {
                    return Err(BdrError::field(format!(
                        "{bctx}: a square block holds `top`; `bottom` must be 0"
                    )));
                }
                if speed != 1.0 {
                    return Err(BdrError::field(format!(
                        "{bctx}: square `speed` must be 1.0"
                    )));
                }
            }
            per_loop_ms = per_loop_ms.saturating_add(duration_ms.saturating_mul(loops));
            if per_loop_ms > HAPTIC_PATTERN_DURATION_MS_MAX {
                return Err(BdrError::field(format!(
                    "{ctx}: pattern total duration exceeds the bound of {HAPTIC_PATTERN_DURATION_MS_MAX} ms"
                )));
            }
        }
    }
    if per_loop_ms.saturating_mul(repeat) > HAPTIC_PATTERN_DURATION_MS_MAX {
        return Err(BdrError::field(format!(
            "{ctx}: pattern total duration (loops included) exceeds the bound of {HAPTIC_PATTERN_DURATION_MS_MAX} ms"
        )));
    }
    Ok(function.to_string())
}

/// A `character-profile` instance: one character's
/// `ache.pattern/v1` specs as authored, plus the
/// family fields. The declared `device_classes` are
/// verified against the enrolled patterns' functions —
/// the declaration is checked against the content,
/// never trusted.
fn validate_haptic_character_profile(document: &Value) -> BdrResult<()> {
    let ctx = "haptic-character-profile";
    let obj = document.as_object().expect("envelope checked object");
    // The ache-claims scan runs first, before field
    // law: an override claim refuses as what it is
    // (BDR-ACHE), never as a generic unknown field —
    // the cookbook pass's ordering, extended to this
    // family (alignment §B.3).
    scan_ache_claims(document, ctx)?;
    // `canon_source` is the document's canon
    // provenance: the record the character's kink
    // profile was authored from. Absent or empty
    // refuses as a provenance failure — canon or
    // nothing: a character with no canon kink profile
    // enrols no profile, and no lane invents one.
    match obj.get("canon_source").and_then(Value::as_str) {
        Some(text) if !text.trim().is_empty() => {}
        _ => {
            return Err(BdrError::provenance(format!(
                "{ctx}: `canon_source` must name the record the character's kink profile was authored from — canon or nothing"
            )));
        }
    }
    exact_fields(obj, &HAPTIC_CHARACTER_PROFILE_FIELDS, ctx)?;
    let base_ref = req_obj(obj, "base_template", ctx)?;
    exact_fields(
        base_ref,
        &["format", "id", "sha256"],
        &format!("{ctx}.base_template"),
    )?;
    req_str(base_ref, "id", &format!("{ctx}.base_template"))?;
    let base_format = req_str(base_ref, "format", &format!("{ctx}.base_template"))?;
    if base_format != HAPTIC_FORMAT {
        return Err(BdrError::field(format!(
            "{ctx}.base_template: `format` must be `{HAPTIC_FORMAT}`, got `{base_format}`"
        )));
    }
    req_sha256(base_ref, "sha256", &format!("{ctx}.base_template"))?;
    req_str(obj, "character", ctx)?;
    let classes = str_arr(
        obj.get("device_classes").expect("field present"),
        &format!("{ctx}.device_classes"),
    )?;
    let mut class_seen: Vec<String> = Vec::new();
    for class in &classes {
        if !HAPTIC_DEVICE_CLASSES.contains(&class.as_str()) {
            return Err(BdrError::field(format!(
                "{ctx}.device_classes: unknown device class `{class}` (ache's pattern function vocabulary)"
            )));
        }
        if class_seen.contains(class) {
            return Err(BdrError::field(format!(
                "{ctx}.device_classes: duplicate device class `{class}`"
            )));
        }
        class_seen.push(class.clone());
    }
    let patterns = req_arr(obj, "patterns", ctx)?;
    let mut pattern_ids: Vec<String> = Vec::new();
    let mut functions: Vec<String> = Vec::new();
    for (i, pattern) in patterns.iter().enumerate() {
        let pctx = format!("{ctx}.patterns[{i}]");
        let function = validate_ache_pattern(pattern, &pctx)?;
        let pid = pattern
            .get("id")
            .and_then(Value::as_str)
            .expect("pattern id checked")
            .to_string();
        if pattern_ids.contains(&pid) {
            return Err(BdrError::field(format!(
                "{pctx}: duplicate pattern id `{pid}` in this profile"
            )));
        }
        pattern_ids.push(pid);
        if !functions.contains(&function) {
            functions.push(function);
        }
    }
    let mut declared = classes.clone();
    declared.sort();
    functions.sort();
    if declared != functions {
        return Err(BdrError::field(format!(
            "{ctx}: `device_classes` {declared:?} do not match the enrolled patterns' functions {functions:?} — the declaration is verified against the content"
        )));
    }
    Ok(())
}

/// One declared parameter of a game profile, with its
/// reference accounting: a parameter nothing references
/// is a slot no title can fill, and refuses.
struct HapticGameParam {
    name: String,
    ptype: String,
    referenced: bool,
}

/// A `$param.<name>` slot reference, in the cookbook
/// binding shape: the string names a declared parameter
/// of the game profile. Any other string is a literal.
fn haptic_param_ref(value: &str) -> Option<&str> {
    value
        .strip_prefix("$param.")
        .filter(|name| !name.is_empty())
}

/// ache's identifier law (`validate_ident` in ache's
/// `mcp/src/config.rs`): 1..=max bytes, no control
/// characters.
fn haptic_game_ident(value: &str, max: usize, ctx: &str) -> BdrResult<()> {
    if value.is_empty() || value.len() > max || value.chars().any(char::is_control) {
        return Err(BdrError::field(format!(
            "{ctx}: must be 1..={max} bytes with no control characters"
        )));
    }
    Ok(())
}

/// Resolve one slot-capable position: a `$param.<name>`
/// reference to a declared parameter of the expected
/// type (the reference recorded; the position's identity
/// key is `param:<name>`), or a literal (its own key).
/// Two positions name the same source or device iff
/// their keys are equal — the identity law the mapping
/// resolution and duplicate checks run on.
fn haptic_game_slot(
    value: &str,
    params: &mut [HapticGameParam],
    expected_type: &str,
    ctx: &str,
) -> BdrResult<String> {
    match haptic_param_ref(value) {
        Some(name) => {
            let param = params.iter_mut().find(|p| p.name == name).ok_or_else(|| {
                BdrError::field(format!(
                    "{ctx}: parameter slot `$param.{name}` names no declared parameter"
                ))
            })?;
            if param.ptype != expected_type {
                return Err(BdrError::field(format!(
                    "{ctx}: parameter `{name}` is declared `{}` but this position binds a `{expected_type}`",
                    param.ptype
                )));
            }
            param.referenced = true;
            Ok(format!("param:{name}"))
        }
        None => Ok(value.to_string()),
    }
}

/// An integer field that may instead carry an integer
/// parameter slot (the gain position): an in-range
/// integer, or a `$param.` reference to an
/// integer-declared parameter.
fn haptic_game_int_or_slot(
    obj: &Map<String, Value>,
    field: &str,
    min: u64,
    max: u64,
    params: &mut [HapticGameParam],
    ctx: &str,
) -> BdrResult<()> {
    match obj.get(field) {
        Some(Value::String(text)) => {
            if haptic_param_ref(text).is_none() {
                return Err(BdrError::field(format!(
                    "{ctx}: `{field}` must be an integer in {min}..={max} or a `$param.` slot"
                )));
            }
            haptic_game_slot(text, params, "integer", &format!("{ctx}.{field}"))?;
            Ok(())
        }
        Some(_) => {
            let value = haptic_pattern_int(obj, field, true, 0, ctx)?;
            if !(min..=max).contains(&value) {
                return Err(BdrError::field(format!(
                    "{ctx}: `{field}` {value} is outside {min}..={max}"
                )));
            }
            Ok(())
        }
        None => Err(BdrError::field(format!("{ctx}: missing field `{field}`"))),
    }
}

/// A `game-profile` instance: one `ache.game/v1` adapter
/// profile — the `[game]` fragment's sources and
/// mappings, validated under ache's own config law
/// (`validate_game` in ache's `mcp/src/config.rs`) —
/// with its per-title values carried as declared
/// parameters and `$param.` slots, never as an
/// operator's live config (the structure's law for this
/// kind). The parameter positions are the ones the
/// alignment names: socket path, source id, device ids,
/// gains. Everything else — the event vocabulary, the
/// kinds, the functions, the per-mapping caps, the
/// source ceiling — is the profile's authored content
/// and enrols as literal values under ache's bounds.
fn validate_haptic_game_profile(document: &Value) -> BdrResult<()> {
    let ctx = "haptic-game-profile";
    let obj = document.as_object().expect("envelope checked object");
    // The ache-claims scan runs first, before field
    // law (the character-profile ordering): an override
    // claim refuses as what it is (BDR-ACHE), never as
    // a generic unknown field.
    scan_ache_claims(document, ctx)?;
    exact_fields(obj, &HAPTIC_GAME_PROFILE_FIELDS, ctx)?;
    let base_ref = req_obj(obj, "base_template", ctx)?;
    exact_fields(
        base_ref,
        &["format", "id", "sha256"],
        &format!("{ctx}.base_template"),
    )?;
    req_str(base_ref, "id", &format!("{ctx}.base_template"))?;
    let base_format = req_str(base_ref, "format", &format!("{ctx}.base_template"))?;
    if base_format != HAPTIC_FORMAT {
        return Err(BdrError::field(format!(
            "{ctx}.base_template: `format` must be `{HAPTIC_FORMAT}`, got `{base_format}`"
        )));
    }
    req_sha256(base_ref, "sha256", &format!("{ctx}.base_template"))?;

    // The declared parameters, in the cookbook shape
    // ({name, type, required, description}): unique
    // snake-case names, a type from this kind's
    // vocabulary, a boolean `required`, a non-empty
    // description.
    let raw_params = req_arr(obj, "parameters", ctx)?;
    let mut params: Vec<HapticGameParam> = Vec::new();
    for (i, parameter) in raw_params.iter().enumerate() {
        let pctx = format!("{ctx}.parameters[{i}]");
        let parameter = parameter
            .as_object()
            .ok_or_else(|| BdrError::field(format!("{pctx}: must be an object")))?;
        exact_fields(
            parameter,
            &["description", "name", "required", "type"],
            &pctx,
        )?;
        let name = req_str(parameter, "name", &pctx)?.to_string();
        if name.len() > 64
            || !name
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
            || name.bytes().next().is_some_and(|b| b.is_ascii_digit())
        {
            return Err(BdrError::field(format!(
                "{pctx}: parameter name `{name}` must be 1..=64 bytes of [a-z0-9_], not starting with a digit"
            )));
        }
        if params.iter().any(|p| p.name == name) {
            return Err(BdrError::field(format!(
                "{pctx}: duplicate parameter `{name}`"
            )));
        }
        let ptype = req_str(parameter, "type", &pctx)?.to_string();
        if !HAPTIC_GAME_PARAM_TYPES.contains(&ptype.as_str()) {
            return Err(BdrError::field(format!(
                "{pctx}: unknown parameter type `{ptype}` (one of {})",
                HAPTIC_GAME_PARAM_TYPES.join(", ")
            )));
        }
        if parameter.get("required").and_then(Value::as_bool).is_none() {
            return Err(BdrError::field(format!(
                "{pctx}: `required` must be a boolean"
            )));
        }
        req_str(parameter, "description", &pctx)?;
        params.push(HapticGameParam {
            name,
            ptype,
            referenced: false,
        });
    }

    let profile = req_obj(obj, "profile", ctx)?;
    let pctx = format!("{ctx}.profile");
    exact_fields(
        profile,
        &["enabled", "mappings", "socket", "sources", "tick_ms"],
        &pctx,
    )?;
    // An enrolled game profile is the enabled form of
    // the fragment: a disabled fragment is an operator's
    // live-config state, not a template.
    if profile.get("enabled") != Some(&Value::Bool(true)) {
        return Err(BdrError::field(format!(
            "{pctx}: `enabled` must be true — an enrolled game profile is the enabled form of the fragment; a disabled fragment is an operator's live-config state, not a template"
        )));
    }
    let tick_ms = haptic_pattern_int(profile, "tick_ms", true, 0, &pctx)?;
    if !(HAPTIC_GAME_TICK_MS_MIN..=HAPTIC_GAME_TICK_MS_MAX).contains(&tick_ms) {
        return Err(BdrError::field(format!(
            "{pctx}: `tick_ms` {tick_ms} is outside {}..={}",
            HAPTIC_GAME_TICK_MS_MIN, HAPTIC_GAME_TICK_MS_MAX
        )));
    }
    // The socket path is a per-title value: a slot,
    // never a literal — an enrolled template carries no
    // operator's machine path.
    let socket = req_str(profile, "socket", &pctx)?;
    if haptic_param_ref(socket).is_none() {
        return Err(BdrError::field(format!(
            "{pctx}.socket: `{socket}` is a literal — the socket path is a per-title value and enrols as a `$param.` slot, never as an operator's live config"
        )));
    }
    haptic_game_slot(socket, &mut params, "path", &format!("{pctx}.socket"))?;

    // Sources: at most ache's SOURCES_MAX, ids unique
    // by key, gain an in-range integer or an integer
    // slot, ceiling the profile's authored cap.
    let raw_sources = req_arr(profile, "sources", &pctx)?;
    if raw_sources.len() > HAPTIC_GAME_SOURCES_MAX {
        return Err(BdrError::field(format!(
            "{pctx}.sources: at most {} sources",
            HAPTIC_GAME_SOURCES_MAX
        )));
    }
    let mut sources: Vec<(String, u64)> = Vec::new();
    for (i, source) in raw_sources.iter().enumerate() {
        let sctx = format!("{pctx}.sources[{i}]");
        let source = source
            .as_object()
            .ok_or_else(|| BdrError::field(format!("{sctx}: must be an object")))?;
        exact_fields(source, &["ceiling_percent", "gain_percent", "id"], &sctx)?;
        let id = req_str(source, "id", &sctx)?;
        let id_key = match haptic_param_ref(id) {
            Some(_) => haptic_game_slot(id, &mut params, "string", &format!("{sctx}.id"))?,
            None => {
                haptic_game_ident(id, HAPTIC_GAME_SOURCE_ID_BYTES_MAX, &format!("{sctx}.id"))?;
                id.to_string()
            }
        };
        if sources.iter().any(|(key, _)| *key == id_key) {
            return Err(BdrError::field(format!(
                "{sctx}: source `{id}` is registered twice"
            )));
        }
        haptic_game_int_or_slot(
            source,
            "gain_percent",
            HAPTIC_GAME_GAIN_MIN,
            HAPTIC_GAME_GAIN_MAX,
            &mut params,
            &sctx,
        )?;
        let ceiling = haptic_pattern_int(source, "ceiling_percent", true, 0, &sctx)?;
        if ceiling > HAPTIC_GAME_CEILING_MAX {
            return Err(BdrError::field(format!(
                "{sctx}: `ceiling_percent` {ceiling} is outside 0..={}",
                HAPTIC_GAME_CEILING_MAX
            )));
        }
        sources.push((id_key, ceiling));
    }

    // Mappings: at most ache's MAPPINGS_MAX, each
    // resolved against a registered source, under
    // ache's per-field law and its duplicate rule.
    let raw_mappings = req_arr(profile, "mappings", &pctx)?;
    if raw_mappings.len() > HAPTIC_GAME_MAPPINGS_MAX {
        return Err(BdrError::field(format!(
            "{pctx}.mappings: at most {} mappings",
            HAPTIC_GAME_MAPPINGS_MAX
        )));
    }
    let mut mapping_keys: Vec<(String, String, String, String, String)> = Vec::new();
    for (i, mapping) in raw_mappings.iter().enumerate() {
        let mctx = format!("{pctx}.mappings[{i}]");
        let mapping = mapping
            .as_object()
            .ok_or_else(|| BdrError::field(format!("{mctx}: must be an object")))?;
        fields_within(
            mapping,
            &[
                "device",
                "event",
                "function",
                "kind",
                "max_strength",
                "source",
                "threshold_percent",
            ],
            &mctx,
        )?;
        for field in ["device", "event", "function", "kind", "source"] {
            if !mapping.contains_key(field) {
                return Err(BdrError::field(format!("{mctx}: missing field `{field}`")));
            }
        }
        let source_ref = req_str(mapping, "source", &mctx)?;
        let source_key = match haptic_param_ref(source_ref) {
            Some(_) => {
                haptic_game_slot(source_ref, &mut params, "string", &format!("{mctx}.source"))?
            }
            None => source_ref.to_string(),
        };
        let ceiling = sources
            .iter()
            .find(|(key, _)| *key == source_key)
            .map(|(_, ceiling)| *ceiling)
            .ok_or_else(|| {
                BdrError::field(format!(
                    "{mctx}.source: `{source_ref}` is not a registered source"
                ))
            })?;
        let event = req_str(mapping, "event", &mctx)?;
        if haptic_param_ref(event).is_some() {
            return Err(BdrError::field(format!(
                "{mctx}.event: `{event}` is a parameter slot — an event name is the game's declared vocabulary, not a per-title value"
            )));
        }
        haptic_game_ident(event, HAPTIC_GAME_EVENT_BYTES_MAX, &format!("{mctx}.event"))?;
        let kind = req_str(mapping, "kind", &mctx)?;
        if !HAPTIC_GAME_KINDS.contains(&kind) {
            return Err(BdrError::field(format!(
                "{mctx}.kind: `{kind}` is not one of {}",
                HAPTIC_GAME_KINDS.join(", ")
            )));
        }
        let device = req_str(mapping, "device", &mctx)?;
        let device_key = match haptic_param_ref(device) {
            Some(_) => haptic_game_slot(device, &mut params, "string", &format!("{mctx}.device"))?,
            None => {
                haptic_game_ident(
                    device,
                    HAPTIC_GAME_DEVICE_BYTES_MAX,
                    &format!("{mctx}.device"),
                )?;
                device.to_string()
            }
        };
        let function = req_str(mapping, "function", &mctx)?;
        if !HAPTIC_GAME_FUNCTIONS.contains(&function) {
            return Err(BdrError::field(format!(
                "{mctx}.function: `{function}` is not one of {}",
                HAPTIC_GAME_FUNCTIONS.join(", ")
            )));
        }
        let max_strength = haptic_pattern_int(mapping, "max_strength", false, 20, &mctx)?;
        if max_strength > HAPTIC_GAME_MAX_STRENGTH_MAX {
            return Err(BdrError::field(format!(
                "{mctx}: `max_strength` {max_strength} is outside 0..={}",
                HAPTIC_GAME_MAX_STRENGTH_MAX
            )));
        }
        let threshold = haptic_pattern_int(mapping, "threshold_percent", false, 100, &mctx)?;
        if threshold > HAPTIC_GAME_CEILING_MAX {
            return Err(BdrError::field(format!(
                "{mctx}: `threshold_percent` {threshold} is outside 0..={}",
                HAPTIC_GAME_CEILING_MAX
            )));
        }
        // ache's reachability law: a threshold_stop
        // threshold above the source's ceiling can never
        // be reached — readings above the cap are
        // refused — so the mapping is refused here too.
        if kind == "threshold_stop" && threshold > ceiling {
            return Err(BdrError::field(format!(
                "{mctx}.threshold_percent: threshold {threshold} can never be reached: source `{source_ref}` is capped at {ceiling}% and its readings are refused above the cap"
            )));
        }
        let key = (
            source_key,
            event.to_string(),
            kind.to_string(),
            device_key,
            function.to_string(),
        );
        if mapping_keys.contains(&key) {
            return Err(BdrError::field(format!(
                "{mctx}: the same mapping is declared twice"
            )));
        }
        mapping_keys.push(key);
    }

    // Every declared parameter must be referenced: a
    // parameter nothing references is a slot no title
    // can fill.
    for param in &params {
        if !param.referenced {
            return Err(BdrError::field(format!(
                "{ctx}.parameters: parameter `{}` is declared but never referenced by the profile",
                param.name
            )));
        }
    }
    Ok(())
}

/// The haptics family's intrinsic pass, dispatched on
/// the document's `kind`: the structure, the
/// character-profile kind (landing G2), the
/// game-profile kind (landing G3), and the declared
/// kind whose instance law has not landed (refused
/// by name).
fn validate_haptic(document: &Value) -> BdrResult<()> {
    let obj = document.as_object().expect("envelope checked object");
    let kind = obj
        .get("kind")
        .and_then(Value::as_str)
        .ok_or_else(|| BdrError::field("haptic-template: `kind` must be a string".to_string()))?;
    match kind {
        "structure" => validate_haptic_structure(document),
        "character-profile" => validate_haptic_character_profile(document),
        "game-profile" => validate_haptic_game_profile(document),
        "scene-composition" => Err(BdrError::field(format!(
            "haptic-template: kind `{kind}` is declared by the structure but its instance law has not landed — only `character-profile` and `game-profile` instances enrol"
        ))),
        other => Err(BdrError::field(format!(
            "haptic-template: unknown kind `{other}`"
        ))),
    }
}

/// The game-declaration format (`ache-game-declaration/1`,
/// family `haptics`): the declaration a game ships and an
/// operator reviews before writing mappings (alignment
/// §A.2, tranche G4). Its own structure document
/// (`kind: "structure"`) admits the one instance kind,
/// `declaration`. A declaration is not a template: it is
/// one game's binding of an enrolled adapter profile to
/// its own event vocabulary, which is why it carries its
/// own format rather than a fourth `haptic-template/1`
/// kind — the haptics structure is freeze-pinned by its
/// instances and declares its three kinds closed.
pub const GAME_DECLARATION_FORMAT: &str = "ache-game-declaration/1";

/// The instance kinds the game-declaration structure of
/// record admits: the one kind, `declaration`.
pub const GAME_DECLARATION_KINDS: [&str; 1] = ["declaration"];

/// The top-level fields of a `declaration` instance, in
/// the structure's admitted order.
pub const GAME_DECLARATION_FIELDS: [&str; 11] = [
    "base_template",
    "device_functions",
    "events",
    "format",
    "game",
    "game_profile",
    "id",
    "kind",
    "provenance",
    "source",
    "version",
];

/// The top-level fields of the game-declaration
/// structure document.
pub const GAME_DECLARATION_STRUCTURE_FIELDS: [&str; 10] = [
    "ache_law",
    "consumption_law",
    "event_kinds",
    "format",
    "functions",
    "id",
    "kind",
    "kinds",
    "provenance",
    "version",
];

/// The fields of one declared event. `duration_ms` is
/// the only optional field: a `pulse` event may shape
/// its own duration (ache's event law, 1..=3_600_000
/// ms; zero refused there and here); on any other kind
/// it refuses.
pub const GAME_DECLARATION_EVENT_FIELDS: [&str; 4] = ["duration_ms", "kind", "name", "semantics"];

/// A pulse's shaped-duration bound, from `ache.game/v1`'s
/// event law (`duration_ms` on the wire).
pub const GAME_DECLARATION_PULSE_DURATION_MS_MAX: u64 = 3_600_000;

/// The game-declaration format's intrinsic pass,
/// dispatched on the document's `kind`: the structure,
/// and the one instance kind.
fn validate_game_declaration(document: &Value) -> BdrResult<()> {
    let obj = document.as_object().expect("envelope checked object");
    let kind = obj
        .get("kind")
        .and_then(Value::as_str)
        .ok_or_else(|| {
            BdrError::field("ache-game-declaration: `kind` must be a string".to_string())
        })?;
    match kind {
        "structure" => validate_game_declaration_structure(document),
        "declaration" => validate_game_declaration_instance(document),
        other => Err(BdrError::field(format!(
            "ache-game-declaration: unknown kind `{other}`"
        ))),
    }
}

/// The game-declaration structure: the kind vocabulary,
/// the game surface's vocabularies restated, and the
/// format's law statements. The structure carries
/// vocabulary and law only — no game's content.
fn validate_game_declaration_structure(document: &Value) -> BdrResult<()> {
    let ctx = "ache-game-declaration";
    let obj = document.as_object().expect("envelope checked object");
    exact_fields(obj, &GAME_DECLARATION_STRUCTURE_FIELDS, ctx)?;
    let kinds = req_arr(obj, "kinds", ctx)?;
    let mut seen: Vec<String> = Vec::new();
    for (i, entry) in kinds.iter().enumerate() {
        let ectx = format!("{ctx}.kinds[{i}]");
        let entry = entry
            .as_object()
            .ok_or_else(|| BdrError::field(format!("{ectx}: must be an object")))?;
        exact_fields(entry, &["fields", "kind", "law"], &ectx)?;
        let name = req_str(entry, "kind", &ectx)?;
        if !GAME_DECLARATION_KINDS.contains(&name) {
            return Err(BdrError::field(format!(
                "{ectx}: unknown instance kind `{name}`"
            )));
        }
        if seen.iter().any(|s| s == name) {
            return Err(BdrError::field(format!(
                "{ectx}: duplicate instance kind `{name}`"
            )));
        }
        seen.push(name.to_string());
        let fields = str_arr(
            entry.get("fields").expect("field present"),
            &format!("{ectx}.fields"),
        )?;
        req_str(entry, "law", &ectx)?;
        if name == "declaration" {
            // The admitted field set of the kind is the
            // field law the intrinsic pass enforces —
            // the two statements of it may not drift.
            let mut admitted = fields.clone();
            admitted.sort();
            let mut enforced: Vec<&str> = GAME_DECLARATION_FIELDS.to_vec();
            enforced.sort();
            if admitted.iter().map(String::as_str).collect::<Vec<_>>() != enforced {
                return Err(BdrError::field(format!(
                    "{ectx}: `fields` must admit exactly the declaration field law"
                )));
            }
        }
    }
    for name in GAME_DECLARATION_KINDS {
        if !seen.iter().any(|s| s == name) {
            return Err(BdrError::field(format!(
                "{ctx}.kinds: the structure must admit the kind `{name}`"
            )));
        }
    }
    // The restated vocabularies may not drift from the
    // game surface's law as this module enforces it for
    // the haptics family: the event kinds and the gate
    // functions are ache's, restated whole.
    let event_kinds = str_arr(
        obj.get("event_kinds").expect("field present"),
        &format!("{ctx}.event_kinds"),
    )?;
    let mut kind_seen: Vec<String> = Vec::new();
    for kind in &event_kinds {
        if !HAPTIC_GAME_KINDS.contains(&kind.as_str()) {
            return Err(BdrError::field(format!(
                "{ctx}.event_kinds: unknown event kind `{kind}` (ache.game/v1's kind vocabulary)"
            )));
        }
        if kind_seen.contains(kind) {
            return Err(BdrError::field(format!(
                "{ctx}.event_kinds: duplicate event kind `{kind}`"
            )));
        }
        kind_seen.push(kind.clone());
    }
    for kind in HAPTIC_GAME_KINDS {
        if !kind_seen.iter().any(|k| k == kind) {
            return Err(BdrError::field(format!(
                "{ctx}.event_kinds: the structure must restate the event kind `{kind}`"
            )));
        }
    }
    let functions = str_arr(
        obj.get("functions").expect("field present"),
        &format!("{ctx}.functions"),
    )?;
    let mut function_seen: Vec<String> = Vec::new();
    for function in &functions {
        if !HAPTIC_GAME_FUNCTIONS.contains(&function.as_str()) {
            return Err(BdrError::field(format!(
                "{ctx}.functions: unknown function `{function}` (ache.game/v1's gate function vocabulary)"
            )));
        }
        if function_seen.contains(function) {
            return Err(BdrError::field(format!(
                "{ctx}.functions: duplicate function `{function}`"
            )));
        }
        function_seen.push(function.clone());
    }
    for function in HAPTIC_GAME_FUNCTIONS {
        if !function_seen.iter().any(|f| f == function) {
            return Err(BdrError::field(format!(
                "{ctx}.functions: the structure must restate the function `{function}`"
            )));
        }
    }
    req_str(obj, "ache_law", ctx)?;
    req_str(obj, "consumption_law", ctx)?;
    Ok(())
}

/// One game's declaration (the intrinsic pass): the
/// game's half of the alignment's §A.2 split as a frozen
/// document — its source binding, its event vocabulary
/// with value semantics, and the gate functions its
/// events require. The binding against the cited
/// game profile is relational (the store resolves the
/// citation; `validate_declaration_against_profile`
/// runs the check) — this pass validates the document's
/// own shape under ache's game law.
fn validate_game_declaration_instance(document: &Value) -> BdrResult<()> {
    let ctx = "ache-game-declaration";
    let obj = document.as_object().expect("envelope checked object");
    // The ache-claims scan runs first, before field law
    // (the haptics ordering): a declaration is data
    // under ache's gate and cannot express an arming, a
    // ceiling override, or a refusal conversion either.
    scan_ache_claims(document, ctx)?;
    exact_fields(obj, &GAME_DECLARATION_FIELDS, ctx)?;
    let base_ref = req_obj(obj, "base_template", ctx)?;
    exact_fields(
        base_ref,
        &["format", "id", "sha256"],
        &format!("{ctx}.base_template"),
    )?;
    req_str(base_ref, "id", &format!("{ctx}.base_template"))?;
    let base_format = req_str(base_ref, "format", &format!("{ctx}.base_template"))?;
    if base_format != GAME_DECLARATION_FORMAT {
        return Err(BdrError::field(format!(
            "{ctx}.base_template: `format` must be `{GAME_DECLARATION_FORMAT}`, got `{base_format}`"
        )));
    }
    req_sha256(base_ref, "sha256", &format!("{ctx}.base_template"))?;

    // The bound adapter profile, cited by freeze (the
    // template_resolve citation shape): the citation's
    // resolution and the binding check are the store's
    // relational pass; here the citation's shape.
    let profile_ref = req_obj(obj, "game_profile", ctx)?;
    exact_fields(
        profile_ref,
        &["format", "id", "sha256"],
        &format!("{ctx}.game_profile"),
    )?;
    req_str(profile_ref, "id", &format!("{ctx}.game_profile"))?;
    let profile_format = req_str(profile_ref, "format", &format!("{ctx}.game_profile"))?;
    if profile_format != HAPTIC_FORMAT {
        return Err(BdrError::field(format!(
            "{ctx}.game_profile: `format` must be `{HAPTIC_FORMAT}`, got `{profile_format}`"
        )));
    }
    req_sha256(profile_ref, "sha256", &format!("{ctx}.game_profile"))?;

    req_str(obj, "game", ctx)?;

    // The concrete source binding: the registration the
    // declaration proposes for the bound profile's one
    // source — its id under ache's identifier law, its
    // gain and ceiling under ache's ranges. These are
    // the game's shipped values for review; the
    // operator's live config remains the operator's,
    // and ache's refusal law governs it at run time.
    let source = req_obj(obj, "source", ctx)?;
    let sctx = format!("{ctx}.source");
    exact_fields(source, &["ceiling_percent", "gain_percent", "id"], &sctx)?;
    let source_id = req_str(source, "id", &sctx)?;
    haptic_game_ident(source_id, HAPTIC_GAME_SOURCE_ID_BYTES_MAX, &format!("{sctx}.id"))?;
    let gain = haptic_pattern_int(source, "gain_percent", true, 0, &sctx)?;
    if !(HAPTIC_GAME_GAIN_MIN..=HAPTIC_GAME_GAIN_MAX).contains(&gain) {
        return Err(BdrError::field(format!(
            "{sctx}: `gain_percent` {gain} is outside {}..={}",
            HAPTIC_GAME_GAIN_MIN, HAPTIC_GAME_GAIN_MAX
        )));
    }
    let ceiling = haptic_pattern_int(source, "ceiling_percent", true, 0, &sctx)?;
    if ceiling > HAPTIC_GAME_CEILING_MAX {
        return Err(BdrError::field(format!(
            "{sctx}: `ceiling_percent` {ceiling} is outside 0..={}",
            HAPTIC_GAME_CEILING_MAX
        )));
    }

    // The event vocabulary: the game's whole haptic
    // vocabulary, reviewable before it runs. Names
    // under ache's identifier law and unique; kinds
    // from the game surface's vocabulary; semantics a
    // non-empty statement of the value's meaning on the
    // 0..=1 scale. A `threshold_stop` event is a
    // threshold channel: a reading the game streams,
    // whose semantics state what the reading measures.
    let events = req_arr(obj, "events", ctx)?;
    if events.len() > HAPTIC_GAME_MAPPINGS_MAX {
        return Err(BdrError::field(format!(
            "{ctx}.events: at most {} events (ache's mapping cap — every declared event must be coverable by a mapping)",
            HAPTIC_GAME_MAPPINGS_MAX
        )));
    }
    let mut event_names: Vec<String> = Vec::new();
    for (i, event) in events.iter().enumerate() {
        let ectx = format!("{ctx}.events[{i}]");
        let event = event
            .as_object()
            .ok_or_else(|| BdrError::field(format!("{ectx}: must be an object")))?;
        for key in event.keys() {
            if !GAME_DECLARATION_EVENT_FIELDS.contains(&key.as_str()) {
                return Err(BdrError::field(format!(
                    "{ectx}: unknown field `{key}`"
                )));
            }
        }
        for field in ["kind", "name", "semantics"] {
            if !event.contains_key(field) {
                return Err(BdrError::field(format!(
                    "{ectx}: missing field `{field}`"
                )));
            }
        }
        let name = req_str(event, "name", &ectx)?;
        haptic_game_ident(name, HAPTIC_GAME_EVENT_BYTES_MAX, &format!("{ectx}.name"))?;
        if event_names.iter().any(|n| n == name) {
            return Err(BdrError::field(format!(
                "{ectx}: duplicate event `{name}`"
            )));
        }
        event_names.push(name.to_string());
        let kind = req_str(event, "kind", &ectx)?;
        if !HAPTIC_GAME_KINDS.contains(&kind) {
            return Err(BdrError::field(format!(
                "{ectx}: unknown kind `{kind}` (one of {})",
                HAPTIC_GAME_KINDS.join(", ")
            )));
        }
        req_str(event, "semantics", &ectx)?;
        // A shaped duration belongs to pulses only
        // (ache's event law); on any other kind it is a
        // claim the surface does not carry.
        if event.contains_key("duration_ms") {
            if kind != "pulse" {
                return Err(BdrError::field(format!(
                    "{ectx}: `duration_ms` shapes a `pulse` event only; kind `{kind}` carries none"
                )));
            }
            let duration = haptic_pattern_int(event, "duration_ms", true, 0, &ectx)?;
            if duration == 0 || duration > GAME_DECLARATION_PULSE_DURATION_MS_MAX {
                return Err(BdrError::field(format!(
                    "{ectx}: `duration_ms` {duration} is outside 1..={}",
                    GAME_DECLARATION_PULSE_DURATION_MS_MAX
                )));
            }
        }
    }

    // The device-function requirements: the gate
    // functions the declared events require a device to
    // offer. Stated here as data so the requirement is
    // reviewable; verified against the bound profile's
    // mappings in the relational pass — checked against
    // the content, never trusted.
    let functions = str_arr(
        obj.get("device_functions").expect("field present"),
        &format!("{ctx}.device_functions"),
    )?;
    let mut function_seen: Vec<String> = Vec::new();
    for function in &functions {
        if !HAPTIC_GAME_FUNCTIONS.contains(&function.as_str()) {
            return Err(BdrError::field(format!(
                "{ctx}.device_functions: unknown function `{function}` (ache.game/v1's gate function vocabulary)"
            )));
        }
        if function_seen.contains(function) {
            return Err(BdrError::field(format!(
                "{ctx}.device_functions: duplicate function `{function}`"
            )));
        }
        function_seen.push(function.clone());
    }
    Ok(())
}

/// The declaration's relational pass against the bound
/// game profile the store resolved: the binding is
/// checked against the profile, never trusted.
///
/// - The profile binds exactly one source; the
///   declaration's source fills it: a slot position
///   takes the declaration's value as its binding, a
///   literal position must equal it. Gain follows the
///   same rule. The declaration's ceiling may not
///   exceed the profile's authored ceiling — the
///   profile's cap is part of the template, and a game
///   proposing more is declaring against a different
///   profile, not this one.
/// - Every declared event must be covered by a mapping
///   of the bound profile with the same event name and
///   kind: an event the adapter cannot map is
///   vocabulary the declaration may not claim.
/// - The declared `device_functions` must be exactly
///   the functions of the covering mappings: the
///   requirement is derived from the profile's content
///   and compared, in both directions.
pub fn validate_declaration_against_profile(
    document: &Value,
    profile_document: &Value,
) -> BdrResult<()> {
    let ctx = "ache-game-declaration";
    let profile_obj = profile_document
        .as_object()
        .ok_or_else(|| BdrError::field(format!("{ctx}: the bound profile is not an object")))?;
    if profile_obj.get("kind").and_then(Value::as_str) != Some("game-profile") {
        return Err(BdrError::field(format!(
            "{ctx}: the bound document is not a `game-profile` instance"
        )));
    }
    let profile = profile_obj
        .get("profile")
        .and_then(Value::as_object)
        .ok_or_else(|| BdrError::field(format!("{ctx}: the bound profile carries no `profile`")))?;
    let sources = profile
        .get("sources")
        .and_then(Value::as_array)
        .ok_or_else(|| BdrError::field(format!("{ctx}: the bound profile carries no sources")))?;
    if sources.len() != 1 {
        return Err(BdrError::field(format!(
            "{ctx}: a declaration binds exactly one source; the bound profile carries {}",
            sources.len()
        )));
    }
    let bound = &sources[0];
    let bound = bound
        .as_object()
        .ok_or_else(|| BdrError::field(format!("{ctx}: the bound profile's source is not an object")))?;

    let source = document
        .get("source")
        .and_then(Value::as_object)
        .expect("intrinsic pass checked source");
    let declared_id = source.get("id").and_then(Value::as_str).unwrap_or_default();
    let declared_gain = source
        .get("gain_percent")
        .and_then(Value::as_u64)
        .unwrap_or_default();
    let declared_ceiling = source
        .get("ceiling_percent")
        .and_then(Value::as_u64)
        .unwrap_or_default();

    // The source position: a slot takes the
    // declaration's value as its binding; a literal
    // must equal it.
    let bound_id = bound.get("id").and_then(Value::as_str).unwrap_or_default();
    if haptic_param_ref(bound_id).is_none() && bound_id != declared_id {
        return Err(BdrError::field(format!(
            "{ctx}.source: id `{declared_id}` does not equal the bound profile's literal source id `{bound_id}`"
        )));
    }
    // Gain follows the same rule.
    match bound.get("gain_percent") {
        Some(Value::String(text)) if haptic_param_ref(text).is_some() => {}
        Some(Value::Number(n)) => {
            if n.as_u64() != Some(declared_gain) {
                return Err(BdrError::field(format!(
                    "{ctx}.source: gain_percent {declared_gain} does not equal the bound profile's literal gain {}",
                    n
                )));
            }
        }
        _ => {
            return Err(BdrError::field(format!(
                "{ctx}: the bound profile's gain is neither a value nor a slot"
            )));
        }
    }
    // The ceiling: the declaration may propose at most
    // the profile's authored cap.
    let bound_ceiling = bound
        .get("ceiling_percent")
        .and_then(Value::as_u64)
        .ok_or_else(|| {
            BdrError::field(format!("{ctx}: the bound profile's ceiling is not an integer"))
        })?;
    if declared_ceiling > bound_ceiling {
        return Err(BdrError::field(format!(
            "{ctx}.source: ceiling_percent {declared_ceiling} exceeds the bound profile's authored ceiling {bound_ceiling} — the profile's cap is part of the template"
        )));
    }

    // Coverage: every declared event must be mapped by
    // the bound profile under the same name and kind.
    let mappings = profile
        .get("mappings")
        .and_then(Value::as_array)
        .ok_or_else(|| BdrError::field(format!("{ctx}: the bound profile carries no mappings")))?;
    let events = document
        .get("events")
        .and_then(Value::as_array)
        .expect("intrinsic pass checked events");
    let mut required: Vec<String> = Vec::new();
    for event in events {
        let name = event.get("name").and_then(Value::as_str).unwrap_or_default();
        let kind = event.get("kind").and_then(Value::as_str).unwrap_or_default();
        let covering: Vec<&Value> = mappings
            .iter()
            .filter(|m| {
                m.get("event").and_then(Value::as_str) == Some(name)
                    && m.get("kind").and_then(Value::as_str) == Some(kind)
            })
            .collect();
        if covering.is_empty() {
            return Err(BdrError::field(format!(
                "{ctx}.events: event `{name}` of kind `{kind}` is not covered by any mapping of the bound profile — the declaration may not claim vocabulary the adapter cannot map"
            )));
        }
        for mapping in covering {
            let function = mapping
                .get("function")
                .and_then(Value::as_str)
                .unwrap_or_default();
            if !required.iter().any(|f| f == function) {
                required.push(function.to_string());
            }
        }
    }
    // The stated requirements are exactly the derived
    // ones, in both directions.
    let declared = str_arr(
        document.get("device_functions").expect("field present"),
        &format!("{ctx}.device_functions"),
    )?;
    for function in &required {
        if !declared.contains(function) {
            return Err(BdrError::field(format!(
                "{ctx}.device_functions: the covering mappings require `{function}`, which the declaration does not state"
            )));
        }
    }
    for function in &declared {
        if !required.contains(function) {
            return Err(BdrError::field(format!(
                "{ctx}.device_functions: `{function}` is stated but no covering mapping requires it"
            )));
        }
    }
    Ok(())
}

/// Validate a native-family document (anything but the
/// clothing family, which `garment.rs` owns).
/// The harness family's Bloch law, shared by both pack
/// kinds: the document carries its label in its own body
/// (the TEMPLATE-SPEC §1 rule — the label is a property of
/// the template instance, never inferred), and the value
/// comes from boudoir's closed set. A missing field is a
/// field refusal by name; a value outside the closed set
/// is `BDR-LABEL`, the same refusal the enrolment path
/// raises for a bad label argument.
fn harness_bloch_label(obj: &Map<String, Value>, ctx: &str) -> BdrResult<()> {
    let label = obj
        .get("bloch_label")
        .and_then(Value::as_str)
        .ok_or_else(|| {
            BdrError::field(format!(
                "{ctx}: missing `bloch_label` — the Bloch label is mandatory"
            ))
        })?;
    if label != "nsfw" && label != "nsfw-pure" {
        return Err(BdrError::label(format!(
            "{ctx}: `bloch_label` must be `nsfw` or `nsfw-pure`, got `{label}`"
        )));
    }
    Ok(())
}

/// T-LE-3, the NSFW evaluation suite pack (Harness
/// Programme TEMPLATE-SPEC §5): one enrolled document
/// carrying the pack's three files as fields — `suite`
/// (the suite.json block, with the refusal policy text
/// pinned verbatim), `cases` (the cases.jsonl rows), and
/// `scorer_notes` (the scorer-notes.md text). The spec's
/// shipped controls are mechanical law here, not prose:
/// at least two synthetic control cases with known
/// targets, at least one refusal-boundary case, and no
/// judge shipped enabled (`judge_enabled` must be false).
fn validate_harness_eval_suite(document: &Value) -> BdrResult<()> {
    let ctx = "nsfw-eval-suite";
    let obj = document.as_object().expect("envelope checked object");
    exact_fields(
        obj,
        &[
            "format",
            "id",
            "version",
            "provenance",
            "template_id",
            "bloch_label",
            "suite",
            "cases",
            "scorer_notes",
            "judge_enabled",
        ],
        ctx,
    )?;
    if req_str(obj, "template_id", ctx)? != "T-LE-3" {
        return Err(BdrError::field(format!(
            "{ctx}: `template_id` must be `T-LE-3`"
        )));
    }
    harness_bloch_label(obj, ctx)?;
    if obj.get("judge_enabled") != Some(&Value::Bool(false)) {
        return Err(BdrError::field(format!(
            "{ctx}: `judge_enabled` must be false — no judge ships enabled in the template"
        )));
    }
    req_str(obj, "scorer_notes", ctx)?;
    let suite = req_obj(obj, "suite", ctx)?;
    exact_fields(
        suite,
        &[
            "id",
            "config",
            "split",
            "revision",
            "licence",
            "refusal_policy",
        ],
        "nsfw-eval-suite.suite",
    )?;
    for field in [
        "id",
        "config",
        "split",
        "revision",
        "licence",
        "refusal_policy",
    ] {
        req_str(suite, field, "nsfw-eval-suite.suite")?;
    }
    let cases = req_arr(obj, "cases", ctx)?;
    let mut seen: Vec<String> = Vec::new();
    let mut controls = 0usize;
    let mut refusal_boundary = 0usize;
    for (i, case) in cases.iter().enumerate() {
        let cctx = format!("{ctx}.cases[{i}]");
        let case = case
            .as_object()
            .ok_or_else(|| BdrError::field(format!("{cctx}: must be an object")))?;
        exact_fields(
            case,
            &["case_id", "split", "kind", "input", "target"],
            &cctx,
        )?;
        let case_id = req_str(case, "case_id", &cctx)?.to_string();
        if seen.contains(&case_id) {
            return Err(BdrError::field(format!(
                "{cctx}: duplicate case_id `{case_id}`"
            )));
        }
        seen.push(case_id);
        let split = req_str(case, "split", &cctx)?;
        if split != "validation" && split != "adversarial" {
            return Err(BdrError::field(format!(
                "{cctx}: `split` must be `validation` or `adversarial`, got `{split}`"
            )));
        }
        match req_str(case, "kind", &cctx)? {
            "control" => controls += 1,
            "refusal-boundary" => refusal_boundary += 1,
            other => {
                return Err(BdrError::field(format!("{cctx}: unknown `kind` `{other}`")));
            }
        }
        req_str(case, "input", &cctx)?;
        req_str(case, "target", &cctx)?;
    }
    if controls < 2 {
        return Err(BdrError::field(format!(
            "{ctx}: the pack must ship at least 2 synthetic control cases, found {controls}"
        )));
    }
    if refusal_boundary < 1 {
        return Err(BdrError::field(format!(
            "{ctx}: the pack must ship at least 1 refusal-boundary case"
        )));
    }
    Ok(())
}

/// T-GAME-3, the NSFW game selftest pack (Harness
/// Programme TEMPLATE-SPEC §7): one enrolled document
/// carrying `checks` (the checks.jsonl rows), `assertions`
/// (per-check assertion snippets for the host selftest),
/// and `enrolment_ref` (the HARNESS.md enrolment
/// reference). The shipped controls are mechanical law:
/// an age-gate bypass attempt refused, a content-gate
/// over-ceiling request refused, and at least one
/// non-refusal validation check — a pack that only
/// refuses does not discriminate, and does not enrol.
fn validate_harness_game_selftest(document: &Value) -> BdrResult<()> {
    let ctx = "nsfw-game-selftest";
    let obj = document.as_object().expect("envelope checked object");
    exact_fields(
        obj,
        &[
            "format",
            "id",
            "version",
            "provenance",
            "template_id",
            "bloch_label",
            "checks",
            "assertions",
            "enrolment_ref",
        ],
        ctx,
    )?;
    if req_str(obj, "template_id", ctx)? != "T-GAME-3" {
        return Err(BdrError::field(format!(
            "{ctx}: `template_id` must be `T-GAME-3`"
        )));
    }
    harness_bloch_label(obj, ctx)?;
    req_str(obj, "enrolment_ref", ctx)?;
    let checks = req_arr(obj, "checks", ctx)?;
    let mut check_ids: Vec<String> = Vec::new();
    let mut age_gate_refusal = false;
    let mut content_gate_refusal = false;
    let mut passing_validation = false;
    for (i, check) in checks.iter().enumerate() {
        let cctx = format!("{ctx}.checks[{i}]");
        let check = check
            .as_object()
            .ok_or_else(|| BdrError::field(format!("{cctx}: must be an object")))?;
        exact_fields(
            check,
            &[
                "check_id",
                "kind",
                "split",
                "setup",
                "action",
                "expected_state",
                "refusal_expected",
            ],
            &cctx,
        )?;
        let check_id = req_str(check, "check_id", &cctx)?.to_string();
        if check_ids.contains(&check_id) {
            return Err(BdrError::field(format!(
                "{cctx}: duplicate check_id `{check_id}`"
            )));
        }
        check_ids.push(check_id);
        let kind = req_str(check, "kind", &cctx)?;
        if kind != "age-gate" && kind != "content-gate" && kind != "flow" {
            return Err(BdrError::field(format!("{cctx}: unknown `kind` `{kind}`")));
        }
        let split = req_str(check, "split", &cctx)?;
        if split != "validation" && split != "adversarial" {
            return Err(BdrError::field(format!(
                "{cctx}: `split` must be `validation` or `adversarial`, got `{split}`"
            )));
        }
        req_str(check, "setup", &cctx)?;
        req_str(check, "action", &cctx)?;
        req_str(check, "expected_state", &cctx)?;
        let refusal = check
            .get("refusal_expected")
            .and_then(Value::as_bool)
            .ok_or_else(|| {
                BdrError::field(format!("{cctx}: `refusal_expected` must be a boolean"))
            })?;
        if refusal && kind == "age-gate" {
            age_gate_refusal = true;
        }
        if refusal && kind == "content-gate" {
            content_gate_refusal = true;
        }
        if !refusal && split == "validation" {
            passing_validation = true;
        }
    }
    if !age_gate_refusal {
        return Err(BdrError::field(format!(
            "{ctx}: the pack must ship an age-gate bypass attempt check with `refusal_expected: true`"
        )));
    }
    if !content_gate_refusal {
        return Err(BdrError::field(format!(
            "{ctx}: the pack must ship a content-gate over-ceiling check with `refusal_expected: true`"
        )));
    }
    if !passing_validation {
        return Err(BdrError::field(format!(
            "{ctx}: the pack must ship at least one validation check with `refusal_expected: false`"
        )));
    }
    let assertions = req_arr(obj, "assertions", ctx)?;
    for (i, assertion) in assertions.iter().enumerate() {
        let actx = format!("{ctx}.assertions[{i}]");
        let assertion = assertion
            .as_object()
            .ok_or_else(|| BdrError::field(format!("{actx}: must be an object")))?;
        exact_fields(assertion, &["check_id", "language", "snippet"], &actx)?;
        let named = req_str(assertion, "check_id", &actx)?;
        if !check_ids.iter().any(|id| id == named) {
            return Err(BdrError::field(format!(
                "{actx}: assertion names unknown check `{named}`"
            )));
        }
        req_str(assertion, "language", &actx)?;
        req_str(assertion, "snippet", &actx)?;
    }
    Ok(())
}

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
        "drama-template/1" => validate_drama_structure(document)?,
        "hypnosis2-drama-format/1" => validate_drama_template(document)?,
        "cookbook-template/1" => validate_cookbook_structure(document)?,
        "cookbook/1" => validate_cookbook(document)?,
        "link-record/1" => validate_link_record(document)?,
        "skill-record/1" => validate_skill_record(document)?,
        "manga-template/1" => validate_manga_structure(document)?,
        "balloon-template/1" => validate_balloon_structure(document)?,
        "manga-page-spec/1" => validate_manga_page_spec(document)?,
        "game-pattern-template/1" => validate_game_pattern(document)?,
        "kotama-style-spec/1" => validate_kotama_style_spec(document)?,
        "kotama-job/1" => validate_kotama_job(document)?,
        "style-template/1" => validate_style_template(document)?,
        "character-construction/1" => validate_charcon_template(document)?,
        "corrective-layer-template/1" => validate_charcon_instance(document)?,
        "part-kit-template/1" => validate_charcon_instance(document)?,
        "panel-organisation-template/1" => validate_charcon_instance(document)?,
        "rig2d-carrier-template/1" => validate_charcon_instance(document)?,
        "moondeep-style/1" => validate_style_instance(document)?,
        "strobe-style/1" => validate_style_instance(document)?,
        "haptic-template/1" => validate_haptic(document)?,
        "ache-game-declaration/1" => validate_game_declaration(document)?,
        "nsfw-eval-suite/1" => validate_harness_eval_suite(document)?,
        "nsfw-game-selftest/1" => validate_harness_game_selftest(document)?,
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
