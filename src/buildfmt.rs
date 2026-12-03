//! The clothing-build family: the G-W1 clothing foundry's
//! four document formats, enrolled as exemplars on the
//! foundry's landing (design of record:
//! `~/workspace/clothing-foundry-design-20261201/DESIGN.md`
//! §5; enrolment record:
//! `~/workspace/fleet-buildout-20261201/GARMENTS-RECORD.md`).
//!
//! The formats' executing law is the builder itself —
//! since 2026-12-02 the builder is homed in this repo as
//! the `garment-build` crate (`crates/garment-build`), and
//! this reader executes the crate's own document readers
//! beside the registry law below, so an enrolled document
//! is validated by the machinery that produced it:
//! `garment-draft/1` must parse under the crate's draft
//! reader, `garment-anchors/1` under the crate's anchors
//! reader, and `draft-constants/1` must agree with the
//! constants the crate carries embedded. One named
//! exception: `garment-fit-report/1` — the builder carries
//! no report document reader (its verify path checks a
//! report's freeze against a built GLB's embedded extras),
//! so the registry law below remains the fit report's
//! executing law until the crate grows one.
//!
//! Boudoir's reader is the registry law for the family:
//! field-strict at the top level (every field the builder
//! emits is named; unknown fields refuse), version pinned
//! at 1, and each format's identity derived by its own
//! rule:
//!
//! - `garment-draft/1` and `garment-anchors/1` carry `id`;
//! - `garment-fit-report/1` is identified by the resolved
//!   document it reports on: `<resolved id>-fit-report`;
//! - `draft-constants/1` is a singleton: `draft-constants`.

use serde_json::Value;

use crate::error::{BdrError, BdrResult};

fn strict_fields(doc: &Value, format: &str, allowed: &[&str]) -> BdrResult<()> {
    let obj = doc.as_object().ok_or_else(|| {
        BdrError::field(format!("{format}: document must be an object"))
    })?;
    for key in obj.keys() {
        if !allowed.contains(&key.as_str()) {
            return Err(BdrError::field(format!(
                "{format}: unknown field `{key}`"
            )));
        }
    }
    for key in allowed {
        if !obj.contains_key(*key) {
            return Err(BdrError::field(format!(
                "{format}: missing field `{key}`"
            )));
        }
    }
    Ok(())
}

fn version_1(doc: &Value, format: &str) -> BdrResult<()> {
    match doc.get("version").and_then(Value::as_i64) {
        Some(1) => Ok(()),
        _ => Err(BdrError::field(format!(
            "{format}: `version` must be 1"
        ))),
    }
}

fn id_field(doc: &Value, format: &str) -> BdrResult<String> {
    match doc.get("id").and_then(Value::as_str) {
        Some(id) if !id.is_empty() => Ok(id.to_string()),
        _ => Err(BdrError::field(format!(
            "{format}: `id` must be a non-empty string"
        ))),
    }
}

fn non_empty_array(doc: &Value, format: &str, key: &str) -> BdrResult<()> {
    match doc.get(key).and_then(Value::as_array) {
        Some(a) if !a.is_empty() => Ok(()),
        _ => Err(BdrError::field(format!(
            "{format}: `{key}` must be a non-empty array"
        ))),
    }
}

fn object_field(doc: &Value, format: &str, key: &str) -> BdrResult<()> {
    match doc.get(key) {
        Some(v) if v.is_object() => Ok(()),
        _ => Err(BdrError::field(format!(
            "{format}: `{key}` must be an object"
        ))),
    }
}

/// Validate a clothing-build document under its format's
/// law; returns the document's identity.
pub fn validate(document: &Value) -> BdrResult<String> {
    let format = document
        .get("format")
        .and_then(Value::as_str)
        .ok_or_else(|| {
            BdrError::field("document: `format` must be a string".to_string())
        })?
        .to_string();
    match format.as_str() {
        "garment-draft/1" => {
            strict_fields(
                document,
                &format,
                &[
                    "adjacencies",
                    "format",
                    "id",
                    "inputs",
                    "panels",
                    "sewing",
                    "station_checks",
                    "version",
                ],
            )?;
            version_1(document, &format)?;
            object_field(document, &format, "inputs")?;
            non_empty_array(document, &format, "panels")?;
            let id = id_field(document, &format)?;
            // The crate's own draft reader must accept the
            // document: panels, rings, sewing, adjacencies,
            // and station checks re-derived under builder law.
            garment_build::draft::Draft::from_doc(document).map_err(|e| {
                BdrError::field(format!("{format}: crate draft reader refused: {e}"))
            })?;
            Ok(id)
        }
        "garment-anchors/1" => {
            strict_fields(
                document,
                &format,
                &["format", "id", "panels", "provenance", "version"],
            )?;
            version_1(document, &format)?;
            // The anchors array may be empty in principle (a
            // tranche with no overrides), but an enrolled
            // exemplar carries at least one panel entry.
            non_empty_array(document, &format, "panels")?;
            object_field(document, &format, "provenance")?;
            let id = id_field(document, &format)?;
            // The crate's own anchors reader must accept
            // the document (panel station overrides under
            // builder law).
            let text = crate::canonical::to_canonical_json(document);
            let loaded = garment_build::inputs::load_unpinned(&text).map_err(|e| {
                BdrError::field(format!("{format}: crate load refused: {e}"))
            })?;
            garment_build::inputs::AnchorsDoc::parse(loaded).map_err(|e| {
                BdrError::field(format!("{format}: crate anchors reader refused: {e}"))
            })?;
            Ok(id)
        }
        "garment-fit-report/1" => {
            // Named exception (see module header): no crate
            // reader exists for this format; the registry
            // law in this arm is its executing law.
            strict_fields(
                document,
                &format,
                &[
                    "adjacencies",
                    "builder",
                    "census",
                    "format",
                    "inputs",
                    "panels",
                    "sewing",
                    "skeleton",
                    "station_checks",
                    "thresholds",
                    "transfer",
                    "version",
                ],
            )?;
            version_1(document, &format)?;
            object_field(document, &format, "inputs")?;
            object_field(document, &format, "census")?;
            non_empty_array(document, &format, "panels")?;
            let resolved_id = document
                .get("inputs")
                .and_then(|i| i.get("resolved"))
                .and_then(|r| r.get("id"))
                .and_then(Value::as_str)
                .filter(|s| !s.is_empty())
                .ok_or_else(|| {
                    BdrError::field(
                        "garment-fit-report/1: `inputs.resolved.id` must be a \
                         non-empty string (a fit report is identified by the \
                         resolved document it reports on)"
                            .to_string(),
                    )
                })?;
            Ok(format!("{resolved_id}-fit-report"))
        }
        "draft-constants/1" => {
            strict_fields(
                document,
                &format,
                &[
                    "aspect_keywords",
                    "clearance_m",
                    "format",
                    "glb_weld_grid_m",
                    "ring_budgets",
                    "ring_spacing_max_m",
                    "ring_vertices",
                    "scale_bisection",
                    "seam_gap_bar_m",
                    "version",
                    "weld_tolerance_m",
                    "wrap_ratio_min",
                ],
            )?;
            version_1(document, &format)?;
            non_empty_array(document, &format, "aspect_keywords")?;
            object_field(document, &format, "scale_bisection")?;
            // The enrolled constants must be the constants
            // the crate itself carries embedded — the same
            // document, under the builder's own freeze.
            let embedded = garment_build::inputs::load_constants().map_err(|e| {
                BdrError::field(format!("{format}: crate constants unreadable: {e}"))
            })?;
            let doc_freeze = garment_build::canonical::freeze_a(document);
            if doc_freeze != embedded.freeze {
                return Err(BdrError::field(format!(
                    "{format}: document freeze {doc_freeze} disagrees with the                      garment-build crate's embedded constants ({})",
                    embedded.freeze
                )));
            }
            Ok("draft-constants".to_string())
        }
        other => Err(BdrError::format(format!(
            "`{other}` is not a clothing-build format"
        ))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn constants_singleton_identity() {
        // Since the garment-build crate's boudoir landing
        // (2026-12-02), the singleton's document IS the
        // crate's embedded constants: the fixture is the
        // artefact itself, not a synthetic stand-in.
        let doc = garment_build::inputs::load_constants().unwrap().doc;
        assert_eq!(validate(&doc).unwrap(), "draft-constants");
        // A constants document that disagrees with the
        // crate's embedded constants refuses.
        let mut drifted = doc.clone();
        drifted["clearance_m"] = json!(0.123);
        assert!(validate(&drifted).is_err());
    }

    #[test]
    fn unknown_field_refuses() {
        let doc = json!({
            "format": "garment-anchors/1",
            "version": 1,
            "id": "x-anchors",
            "panels": [{"panel": "bodice", "top_z_m": 1.36}],
            "provenance": {"class": "derived-from-canon"},
            "surprise": true
        });
        let err = validate(&doc).unwrap_err();
        assert!(err.message.contains("unknown field `surprise`"), "{}", err.message);
    }

    #[test]
    fn fit_report_identity_comes_from_resolved() {
        let doc = json!({
            "format": "garment-fit-report/1",
            "version": 1,
            "adjacencies": [],
            "builder": "torogao-garment-build 0.1.0",
            "census": {},
            "inputs": {"resolved": {"id": "bikini-brief"}},
            "panels": [{"name": "waistband"}],
            "sewing": [],
            "skeleton": {},
            "station_checks": [],
            "thresholds": {},
            "transfer": {}
        });
        assert_eq!(validate(&doc).unwrap(), "bikini-brief-fit-report");
    }
}
