//! State-effects S1 gates (2026-12-03): `garment-template/2`
//! state anatomy, `garment-instance/1` instance law, the
//! stateless law over `/1`, the planted refusal battery,
//! the enrolled-catalogue regression control, and the
//! CLI/library twin-freeze.
//!
//! Verifier clause: every gate here ships its positive
//! control — each planted malformed document must refuse
//! by its named code, and the regression control counts
//! the enrolled catalogue mechanically (96 enrolled
//! template documents re-read, zero verdict changes).

use std::path::PathBuf;
use std::process::Command;

use garment_build::error::GwbError;
use garment_build::inputs::{load_unpinned, verify_freeze};
use garment_build::instance::{BaseResolution, InstanceDoc};
use garment_build::template::{GarmentError, Template};
use serde_json::Value;

const FIX: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/fixtures");
const CAT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../catalogue");

fn read(path: &str) -> String {
    std::fs::read_to_string(path).unwrap_or_else(|e| panic!("read {path}: {e}"))
}

fn fixture(name: &str) -> String {
    read(&format!("{FIX}/{name}"))
}

fn enrolled(name: &str) -> String {
    read(&format!("{CAT}/templates/{name}"))
}

fn expect_gtm(text: &str, code: &str) -> GarmentError {
    match Template::parse(text) {
        Ok(_) => panic!("expected refusal {code}, document parsed"),
        Err(e) => {
            assert_eq!(e.code, code, "wrong refusal: {}", e.message);
            e
        }
    }
}

fn parse_instance(text: &str) -> InstanceDoc {
    let loaded = load_unpinned(text).expect("instance loads unpinned");
    InstanceDoc::parse(loaded).expect("instance parses")
}

fn expect_instance_refusal(doc: &InstanceDoc, base: &BaseResolution<'_>, code: &str) -> GwbError {
    match doc.verify_base(base) {
        Ok(()) => panic!("expected refusal {code}, base law passed"),
        Err(e) => {
            assert_eq!(e.code, code, "wrong refusal: {}", e.detail);
            e
        }
    }
}

fn garment(text: &str) -> garment_build::template::GarmentTemplate {
    match Template::parse(text).expect("template parses") {
        Template::Garment(g) => g,
        other => panic!("expected a garment template, got {}", other.id()),
    }
}

// ---------------------------------------------------------------------
// The /2 fixtures parse, and their anatomy is what the
// fixture documents declare.

#[test]
fn bikini_brief_2_declares_the_pulled_aside_channel() {
    let g = garment(&fixture("bikini-brief-2.json"));
    assert_eq!(g.token, "garment-template/2");
    let anatomy = g.state_anatomy.as_ref().expect("anatomy present");
    assert_eq!(anatomy.tears.len(), 0);
    assert_eq!(anatomy.fasteners.len(), 0);
    assert!(anatomy.wet.is_none());
    assert_eq!(anatomy.displacements.len(), 1);
    let d = &anatomy.displacements[0];
    assert_eq!(d.channel, "Grm_FrontPanel_AsideR");
    assert_eq!(d.panel, "front_panel");
    assert_eq!(d.region_u, [0.55, 1.0]);
    assert_eq!(d.region_v, [0.0, 0.65]);
    assert_eq!(d.field_kind, "surface_slide");
    assert_eq!(d.dir_uv, [1.0, 0.15]);
    assert!((d.max_slide_m - 0.055).abs() < 1e-12);
    assert_eq!(d.falloff, "smooth");
    assert!(g.declares_channel("Grm_FrontPanel_AsideR"));
    assert!(!g.declares_channel("Grm_FrontPanel_AsideL"));
    let resolved = g
        .displacement_channel("Grm_FrontPanel_AsideR")
        .expect("declared channel resolves");
    assert_eq!(resolved.panel, "front_panel");
}

#[test]
fn prima_blouse_2_declares_strap_slip_and_fasteners() {
    let g = garment(&fixture("prima-blouse-2.json"));
    assert_eq!(g.id, "prima-outfit-ivory-blouse");
    let anatomy = g.state_anatomy.as_ref().expect("anatomy present");
    assert_eq!(anatomy.displacements.len(), 1);
    assert_eq!(anatomy.displacements[0].channel, "Grm_Blouse_StrapSlipR");
    assert_eq!(anatomy.fasteners.len(), 2);
    assert_eq!(anatomy.fasteners[0].id, "waistband");
    assert_eq!(anatomy.fasteners[0].kind, "continuous");
    assert_eq!(
        anatomy.fasteners[0].panels,
        vec!["blouse", "waist_trim", "skirt"]
    );
    assert_eq!(anatomy.fasteners[1].id, "neck_closure");
    assert_eq!(anatomy.fasteners[1].kind, "clasp");
}

// ---------------------------------------------------------------------
// The instance fixtures parse and bind to their enrolled
// bases.

#[test]
fn instance_fixtures_bind_to_their_bases() {
    for (instance, base) in [
        ("bikini-brief-instance.json", "bikini-brief-2.json"),
        ("prima-blouse-instance.json", "prima-blouse-2.json"),
    ] {
        let doc = parse_instance(&fixture(instance));
        let base_template = Template::parse(&fixture(base)).expect("base parses");
        doc.verify_base(&BaseResolution::Enrolled(&base_template))
            .unwrap_or_else(|e| panic!("{instance} base law: {} {}", e.code, e.detail));
        assert_eq!(doc.rest_state.state, "worn");
        let (tables, rows) = doc.summary_counts();
        assert_eq!((tables, rows), (1, 1));
        let table = doc.table_for("worn").expect("worn table present");
        match &table.entries[0].expect {
            garment_build::instance::Expect::Contact { depth_m, negatives } => {
                assert!(depth_m[0] <= depth_m[1] && depth_m[1] <= 0.0);
                assert_eq!(*negatives, garment_build::instance::Negatives::Nonzero);
            }
            other => panic!("fixture row must be contact, got {other:?}"),
        }
    }
}

// ---------------------------------------------------------------------
// Planted refusals — template side. Each control must
// refuse by its named code.

#[test]
fn control_unknown_anatomy_field_refuses() {
    let mut v: Value = serde_json::from_str(&fixture("bikini-brief-2.json")).unwrap();
    v["state_anatomy"]["straps"] = serde_json::json!([]);
    expect_gtm(&v.to_string(), "GTM-FIELD");
}

#[test]
fn control_displacement_on_undeclared_panel_refuses() {
    let mut v: Value = serde_json::from_str(&fixture("bikini-brief-2.json")).unwrap();
    v["state_anatomy"]["displacements"][0]["panel"] = serde_json::json!("hood");
    let e = expect_gtm(&v.to_string(), "GTM-STATE-PANEL");
    assert!(e.message.contains("hood"), "names the panel: {}", e.message);
}

#[test]
fn control_tear_line_outside_panel_bounds_refuses() {
    let mut v: Value = serde_json::from_str(&fixture("bikini-brief-2.json")).unwrap();
    v["state_anatomy"]["tears"] = serde_json::json!([{
        "id": "centre_split",
        "panel": "front_panel",
        "line": [[0.5, 0.2], [0.5, 1.4]],
        "lip_lift_m": 0.004,
        "fray_m": 0.0015,
    }]);
    let e = expect_gtm(&v.to_string(), "GTM-BOUND");
    assert!(
        e.message.contains("state_anatomy.tears[0].line[1]"),
        "names the point: {}",
        e.message
    );
}

#[test]
fn control_wet_scalar_out_of_range_refuses() {
    let mut v: Value = serde_json::from_str(&fixture("bikini-brief-2.json")).unwrap();
    v["state_anatomy"]["wet"] = serde_json::json!({
        "darken": 1.4,
        "roughness_hi": 0.85,
        "roughness_lo": 0.25,
        "cling_max": 0.6,
        "translucency": 0.0,
    });
    let e = expect_gtm(&v.to_string(), "GTM-BOUND");
    assert!(
        e.message.contains("darken"),
        "names the field: {}",
        e.message
    );
}

#[test]
fn control_duplicate_channel_name_refuses() {
    let mut v: Value = serde_json::from_str(&fixture("bikini-brief-2.json")).unwrap();
    let dup = v["state_anatomy"]["displacements"][0].clone();
    v["state_anatomy"]["displacements"] =
        serde_json::json!([v["state_anatomy"]["displacements"][0].clone(), dup]);
    let e = expect_gtm(&v.to_string(), "GTM-STATE-CHANNEL");
    assert!(
        e.message.contains("Grm_FrontPanel_AsideR"),
        "names the channel: {}",
        e.message
    );
}

#[test]
fn control_tampered_frozen_fixture_refuses() {
    let text = fixture("bikini-brief-2.json");
    let freeze = Template::parse(&text).unwrap().freeze_sha256();
    let tampered = text.replacen("0.055", "0.056", 1);
    assert_ne!(tampered, text, "the tamper must change the document");
    let err = match verify_freeze(&tampered, &freeze, "tamper control") {
        Ok(_) => panic!("a one-token tamper must refuse the freeze"),
        Err(e) => e,
    };
    assert_eq!(err.code, "GWB-FREEZE");
}

// ---------------------------------------------------------------------
// Planted refusals — instance side.

#[test]
fn control_instance_against_pending_base_refuses() {
    let doc = parse_instance(&fixture("bikini-brief-instance.json"));
    expect_instance_refusal(&doc, &BaseResolution::Pending, "BDR-PENDING");
}

#[test]
fn control_instance_against_missing_base_refuses() {
    let doc = parse_instance(&fixture("bikini-brief-instance.json"));
    expect_instance_refusal(&doc, &BaseResolution::NotFound, "BDR-NOTFOUND");
}

#[test]
fn control_instance_freeze_mismatch_refuses() {
    let mut v: Value = serde_json::from_str(&fixture("bikini-brief-instance.json")).unwrap();
    v["base_template"]["sha256"] =
        serde_json::json!("0000000000000000000000000000000000000000000000000000000000000000");
    let doc = parse_instance(&v.to_string());
    let base = Template::parse(&fixture("bikini-brief-2.json")).unwrap();
    let e = expect_instance_refusal(&doc, &BaseResolution::Enrolled(&base), "BDR-FREEZE");
    assert!(
        e.detail.contains("4eaea8f7"),
        "names the enrolled freeze: {}",
        e.detail
    );
}

#[test]
fn control_instance_undeclared_channel_refuses() {
    let mut v: Value = serde_json::from_str(&fixture("bikini-brief-instance.json")).unwrap();
    v["rest_state"]["channels"] = serde_json::json!({"Grm_FrontPanel_AsideL": 0.5});
    let doc = parse_instance(&v.to_string());
    let base = Template::parse(&fixture("bikini-brief-2.json")).unwrap();
    let e = expect_instance_refusal(&doc, &BaseResolution::Enrolled(&base), "GWB-INSTANCE");
    assert!(
        e.detail.contains("Grm_FrontPanel_AsideL"),
        "names the channel: {}",
        e.detail
    );
}

#[test]
fn control_instance_table_on_undeclared_panel_refuses() {
    let mut v: Value = serde_json::from_str(&fixture("bikini-brief-instance.json")).unwrap();
    v["states"][0]["table"][0]["panel"] = serde_json::json!("hood");
    let doc = parse_instance(&v.to_string());
    let base = Template::parse(&fixture("bikini-brief-2.json")).unwrap();
    expect_instance_refusal(&doc, &BaseResolution::Enrolled(&base), "GWB-INSTANCE");
}

#[test]
fn control_instance_contact_with_positive_depth_refuses() {
    let mut v: Value = serde_json::from_str(&fixture("bikini-brief-instance.json")).unwrap();
    v["states"][0]["table"][0]["depth_m"] = serde_json::json!([-0.006, 0.002]);
    let loaded = load_unpinned(&v.to_string()).unwrap();
    let err = match InstanceDoc::parse(loaded) {
        Ok(_) => panic!("a positive depth max must refuse"),
        Err(e) => e,
    };
    assert_eq!(err.code, "GWB-INSTANCE");
}

#[test]
fn control_instance_state_outside_don_set_refuses() {
    let mut v: Value = serde_json::from_str(&fixture("bikini-brief-instance.json")).unwrap();
    v["rest_state"]["state"] = serde_json::json!("half_off");
    let loaded = load_unpinned(&v.to_string()).unwrap();
    let err = match InstanceDoc::parse(loaded) {
        Ok(_) => panic!("an unlisted don state must refuse"),
        Err(e) => e,
    };
    assert_eq!(err.code, "GWB-INSTANCE");
}

// ---------------------------------------------------------------------
// Stateless law: /1 refuses state operations by name.

#[test]
fn stateless_v1_document_carrying_anatomy_refuses_as_unknown_field() {
    let mut v: Value = serde_json::from_str(&enrolled("bikini-brief.json")).unwrap();
    v["state_anatomy"] = serde_json::json!({"displacements": []});
    expect_gtm(&v.to_string(), "GTM-FIELD");
}

#[test]
fn stateless_v1_channel_lookup_refuses_by_name() {
    let g = garment(&enrolled("bikini-brief.json"));
    assert_eq!(g.token, "garment-template/1");
    assert!(g.state_anatomy.is_none());
    let err = g
        .displacement_channel("Grm_FrontPanel_AsideR")
        .expect_err("a stateless template refuses channel lookups");
    assert_eq!(err.code, "GTM-STATELESS");
}

#[test]
fn stateless_v2_without_anatomy_behaves_as_v1() {
    let mut v: Value = serde_json::from_str(&fixture("bikini-brief-2.json")).unwrap();
    v.as_object_mut().unwrap().remove("state_anatomy");
    let g = garment(&v.to_string());
    assert_eq!(g.token, "garment-template/2");
    assert!(g.state_anatomy.is_none());
    let err = g
        .displacement_channel("Grm_FrontPanel_AsideR")
        .expect_err("an anatomy-less /2 is stateless");
    assert_eq!(err.code, "GTM-STATELESS");
}

#[test]
fn stateless_instance_channel_against_v1_base_refuses() {
    // The /2 instance names the /2 base by format + freeze;
    // re-point it at the enrolled /1 bikini-brief (same id)
    // and the base law refuses the format first — then, with
    // the /1 freeze named correctly, the channel itself
    // refuses as a state operation on a stateless base.
    let v1 = Template::parse(&enrolled("bikini-brief.json")).unwrap();
    let mut v: Value = serde_json::from_str(&fixture("bikini-brief-instance.json")).unwrap();
    v["base_template"]["format"] = serde_json::json!("garment-template/1");
    v["base_template"]["sha256"] = serde_json::json!(v1.freeze_sha256());
    let doc = parse_instance(&v.to_string());
    let e = expect_instance_refusal(&doc, &BaseResolution::Enrolled(&v1), "GWB-INSTANCE");
    assert!(
        e.detail.contains("stateless"),
        "refuses as stateless: {}",
        e.detail
    );
}

// ---------------------------------------------------------------------
// Regression control: the full enrolled catalogue re-reads
// under the new reader with zero verdict changes, counted
// mechanically — every enrolled template document parses
// and its freeze still equals the catalogue's recorded
// sha256.

#[test]
fn regression_enrolled_catalogue_rereads_identically() {
    let catalogue: Value = serde_json::from_str(&read(&format!("{CAT}/catalogue.json"))).unwrap();
    let entries = catalogue["entries"].as_array().expect("entries array");
    let mut counted = 0usize;
    let mut mismatches: Vec<String> = Vec::new();
    for entry in entries {
        let format = entry["format"].as_str().unwrap_or("");
        if format != "garment-template/1" && format != "hair-template/1" {
            continue;
        }
        counted += 1;
        let path = format!("{CAT}/{}", entry["path"].as_str().unwrap());
        let text = read(&path);
        match Template::parse(&text) {
            Ok(t) => {
                if t.freeze_sha256() != entry["sha256"].as_str().unwrap() {
                    mismatches.push(format!("{}: freeze changed", entry["id"]));
                }
            }
            Err(e) => mismatches.push(format!("{}: {} {}", entry["id"], e.code, e.message)),
        }
    }
    assert_eq!(counted, 96, "the enrolled template population of record");
    assert!(
        mismatches.is_empty(),
        "catalogue verdicts changed:\n{}",
        mismatches.join("\n")
    );
}

// ---------------------------------------------------------------------
// Twin-freeze: the CLI's template2 surface, the typed
// reader, and the hash subcommand all freeze a fixture
// identically.

#[test]
fn twin_freeze_cli_reader_and_hash_agree() {
    let bin = env!("CARGO_BIN_EXE_garment-build");
    let doc = PathBuf::from(format!("{FIX}/bikini-brief-2.json"));
    let reader_freeze = Template::parse(&read(doc.to_str().unwrap()))
        .unwrap()
        .freeze_sha256();

    let out = Command::new(bin)
        .args(["template2", "--doc", doc.to_str().unwrap()])
        .output()
        .expect("template2 runs");
    assert!(
        out.status.success(),
        "template2: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        stdout.contains(&format!("reader freeze {reader_freeze}")),
        "CLI reader freeze agrees: {stdout}"
    );

    let out = Command::new(bin)
        .args(["hash", "--file", doc.to_str().unwrap()])
        .output()
        .expect("hash runs");
    assert!(out.status.success());
    let hash = String::from_utf8_lossy(&out.stdout).trim().to_string();
    assert_eq!(hash, reader_freeze, "hash subcommand freezes identically");
}
