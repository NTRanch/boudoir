//! The garment-build crate's support of the catalogue,
//! gated (2026-12-02 landing): every enrolled clothing
//! template parses under the crate's template law and
//! reproduces its manifest freeze through the crate; the
//! clothing-build exemplars pass the crate's own readers
//! (the fit report is the named exception — registry law);
//! tampered documents are refused or caught by name.

use std::path::PathBuf;

use serde_json::Value;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn catalogue_entries() -> Vec<Value> {
    let text = std::fs::read_to_string(root().join("catalogue/catalogue.json")).unwrap();
    let manifest = boudoir::canonical::parse_exact(&text).unwrap();
    manifest["entries"].as_array().unwrap().clone()
}

fn entry_document(entry: &Value) -> Value {
    let path = entry["path"].as_str().unwrap();
    let text = std::fs::read_to_string(root().join("catalogue").join(path)).unwrap();
    boudoir::canonical::parse_exact(&text).unwrap()
}

fn entry_by_id(entries: &[Value], id: &str) -> Value {
    entries
        .iter()
        .find(|e| e["id"].as_str() == Some(id))
        .unwrap_or_else(|| panic!("catalogue entry {id} missing"))
        .clone()
}

#[test]
fn clothing_templates_parse_under_the_crate_and_reproduce_their_freezes() {
    let entries = catalogue_entries();
    let mut checked = 0usize;
    for entry in &entries {
        if entry["family"].as_str() != Some("clothing") {
            continue;
        }
        let doc = entry_document(entry);
        let template = garment_build::template::Template::from_value(&doc)
            .unwrap_or_else(|e| panic!("{} refused by the crate: {e}", entry["id"]));
        assert_eq!(
            template.freeze_sha256(),
            entry["sha256"].as_str().unwrap(),
            "{}: crate freeze disagrees with the manifest",
            entry["id"]
        );
        checked += 1;
    }
    assert_eq!(checked, 96, "the clothing family census moved");
}

#[test]
fn clothing_build_exemplars_pass_the_crates_readers() {
    let entries = catalogue_entries();

    // garment-draft/1 through the crate's draft reader.
    let draft_entry = entry_by_id(&entries, "bikini-brief-draft");
    let draft_doc = entry_document(&draft_entry);
    garment_build::draft::Draft::from_doc(&draft_doc).expect("crate draft reader accepts");

    // garment-anchors/1 through the crate's anchors reader.
    let anchors_entry = entry_by_id(&entries, "lux-anchors");
    let anchors_doc = entry_document(&anchors_entry);
    let text = boudoir::canonical::to_canonical_json(&anchors_doc);
    let loaded = garment_build::inputs::load_unpinned(&text).expect("crate load accepts");
    garment_build::inputs::AnchorsDoc::parse(loaded).expect("crate anchors reader accepts");

    // draft-constants/1 agrees with the crate's embedded constants.
    let constants_entry = entry_by_id(&entries, "draft-constants");
    let constants_doc = entry_document(&constants_entry);
    let embedded = garment_build::inputs::load_constants().expect("crate constants load");
    assert_eq!(
        garment_build::canonical::freeze_a(&constants_doc),
        embedded.freeze,
        "enrolled constants disagree with the crate's embedded constants"
    );
    assert_eq!(constants_entry["sha256"].as_str().unwrap(), embedded.freeze);

    // garment-fit-report/1: the named exception. The crate
    // carries no report reader; the registry law identifies
    // it, and that is asserted here so the exception stays
    // explicit rather than silent.
    let report_entry = entry_by_id(&entries, "bikini-brief-fit-report");
    let report_doc = entry_document(&report_entry);
    let id = boudoir::buildfmt::validate(&report_doc).expect("registry law accepts the report");
    assert_eq!(id, "bikini-brief-fit-report");
}

#[test]
fn tampered_template_is_refused_or_caught() {
    let entries = catalogue_entries();
    let entry = entry_by_id(&entries, "bikini-brief");
    let doc = entry_document(&entry);
    let recorded = entry["sha256"].as_str().unwrap().to_string();

    // Structural tamper: an unknown field refuses by name
    // under the crate's field-strict reader.
    let mut structural = doc.clone();
    structural
        .as_object_mut()
        .unwrap()
        .insert("surprise".to_string(), Value::Bool(true));
    let err = garment_build::template::Template::from_value(&structural)
        .expect_err("unknown field must refuse");
    assert!(
        err.code.starts_with("GTM"),
        "refusal must name its GTM code, got {}",
        err.code
    );

    // Value tamper: the document still parses, but its
    // crate freeze no longer equals the manifest freeze —
    // the tamper is caught by the freeze, by name.
    let mut valued = doc;
    let circumference = valued["panels"][0]["circumference"]
        .as_object_mut()
        .expect("bikini-brief's waistband carries a circumference binding");
    let v = circumference["offset_m"].as_f64().unwrap();
    circumference["offset_m"] = serde_json::json!(v + 0.05);
    let template = garment_build::template::Template::from_value(&valued)
        .expect("a value tamper still parses; the freeze is the catch");
    assert_ne!(template.freeze_sha256(), recorded);
}
