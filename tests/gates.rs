//! Boudoir's gate battery: the shipped catalogue's
//! conformance, the harvest's ground-truth freeze pins,
//! and the planted controls the verifier clause requires —
//! an unprovenanced enrolment refused by name, a tampered
//! freeze refused by name, twin-run byte-identical output,
//! and a hand-computed resolve checked against the
//! binding's arithmetic (not against another run of the
//! same code).
//!
//! V2 adds the instance-kind controls: an instance
//! against a nonexistent base refuses by name, an
//! instance carrying a field its structure does not
//! admit refuses by name, a tampered source-freeze
//! refuses, a delta key outside the base algebra refuses
//! by name, and instance enrolment is twin-run
//! deterministic.
//!
//! The drama family (0.3.0) adds its controls: the
//! shipped template's freeze pinned to the T4 freeze
//! of record, a drama template against no enrolled
//! structure refuses by name, a tampered embedded
//! schema refuses (BDR-FREEZE), a command carrying
//! the retired id 100 refuses by name, the b3 slot
//! is carried and a b4 slot refuses, and a structure
//! carrying id 100 refuses by name.
//!
//! The cookbook fold (0.4.0) adds its controls: a
//! cookbook against an unenrolled structure refuses by
//! name, a dangling link refuses by name, a drifted
//! link freeze refuses, a step targeting an undeclared
//! link refuses, a step claiming to arm ache refuses
//! by name (BDR-ACHE), an ache step without its
//! ache_request block refuses, there is no run path,
//! and cookbook enrolment is twin-run deterministic.

use std::fs;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use boudoir::canonical::to_canonical_json;
use boudoir::catalogue::Store;
use boudoir::tools::dispatch;

fn shipped() -> Store {
    Store::open(Path::new("catalogue")).expect("shipped catalogue opens")
}

fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("boudoir-gates-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("temp dir");
    dir
}

fn copy_tree(from: &Path, to: &Path) {
    fs::create_dir_all(to).expect("copy dir");
    for entry in fs::read_dir(from).expect("read dir") {
        let entry = entry.expect("dir entry");
        let src = entry.path();
        let dst = to.join(entry.file_name());
        if src.is_dir() {
            copy_tree(&src, &dst);
        } else {
            fs::copy(&src, &dst).expect("copy file");
        }
    }
}

fn plant_pending(dir: &Path, id: &str) {
    // Plant a pending slot in a scratch copy of the shipped
    // catalogue. Since the 2026-12-01 fulfilment landed, the
    // shipped catalogue carries no pending entries of its
    // own, so the pending-refusal and pending-fulfilment
    // controls plant their subject rather than depending on
    // an unfulfilled slot still existing.
    let manifest_path = dir.join("catalogue.json");
    let mut manifest: Value =
        serde_json::from_str(&fs::read_to_string(&manifest_path).expect("read manifest"))
            .expect("manifest parses");
    manifest["entries"]
        .as_array_mut()
        .expect("entries array")
        .push(json!({
            "id": id,
            "family": "interaction",
            "format": "interaction-template/1",
            "path": null,
            "sha256": null,
            "content_label": "nsfw-pure",
            "status": "pending",
            "provenance": good_provenance(),
            "pending_source": "gate battery — planted pending slot"
        }));
    fs::write(
        &manifest_path,
        serde_json::to_string(&manifest).expect("serialize manifest"),
    )
    .expect("write manifest");
}

fn good_provenance() -> Value {
    json!({
        "source_workflow": "gate battery",
        "record": "~/workspace/boudoir-build-20261201/RECORD.md",
        "date": "2026-12-01"
    })
}

fn call(store: &mut Store, tool: &str, args: Value) -> Result<Value, boudoir::tools::Failure> {
    dispatch(store, tool, &args)
}

#[test]
fn shipped_catalogue_conforms() {
    let store = shipped();
    let census = store.validate_all();
    assert_eq!(census["ok"], json!(true), "census: {census}");
    assert_eq!(census["checked"], json!(321)); // 321 total: 316 + 5 character-construction (reconciliation landing, 2026-12-24)
    assert_eq!(census["pending"], json!(0));
}

#[test]
fn unknown_family_refused_by_name() {
    // The family vocabulary is closed: a manifest entry
    // whose family the binary does not know refuses the
    // whole open, naming the family. This is the refusal
    // the character-construction drift was caught by
    // (reconciliation landing, 2026-12-24); it stays — a
    // genuinely unknown family must keep refusing.
    let dir = temp_dir("unknown-family");
    copy_tree(Path::new("catalogue"), &dir);
    let manifest_path = dir.join("catalogue.json");
    let mut manifest: Value =
        serde_json::from_str(&fs::read_to_string(&manifest_path).expect("read manifest"))
            .expect("manifest parses");
    manifest["entries"][0]["family"] = json!("bogus-family");
    fs::write(
        &manifest_path,
        serde_json::to_string(&manifest).expect("serialize manifest"),
    )
    .expect("write manifest");
    match Store::open(&dir) {
        Ok(_) => panic!("unknown family must refuse the open"),
        Err(err) => {
            let msg = format!("{err}");
            assert!(
                msg.contains("unknown family `bogus-family`"),
                "refusal names the family: {msg}"
            );
        }
    }
}

fn harness_eval_suite_document() -> Value {
    json!({
        "format": "nsfw-eval-suite/1",
        "id": "gate-harness-suite",
        "version": 1,
        "provenance": good_provenance(),
        "template_id": "T-LE-3",
        "bloch_label": "nsfw",
        "suite": {
            "id": "gate-suite",
            "config": "gate config",
            "split": "validation+adversarial",
            "revision": "gate",
            "licence": "estate-authored",
            "refusal_policy": "Gate policy text."
        },
        "cases": [
            {"case_id": "c1", "split": "validation", "kind": "control", "input": "in", "target": "out"},
            {"case_id": "c2", "split": "adversarial", "kind": "control", "input": "in", "target": "out"},
            {"case_id": "c3", "split": "adversarial", "kind": "refusal-boundary", "input": "in", "target": "refuse"}
        ],
        "scorer_notes": "Gate scorer notes.",
        "judge_enabled": false
    })
}

#[test]
fn harness_pack_validates_under_family_law() {
    let (id, format, family) =
        boudoir::catalogue::validate_family_document(&harness_eval_suite_document())
            .expect("harness pack validates");
    assert_eq!(id, "gate-harness-suite");
    assert_eq!(format, "nsfw-eval-suite/1");
    assert_eq!(family, "harness");
}

#[test]
fn harness_pack_without_bloch_label_refused() {
    // CONTROL (verifier clause): the same pack with its
    // Bloch label removed must be refused by name — the
    // label is mandatory in the document body, not
    // inferred from the home.
    let mut document = harness_eval_suite_document();
    document
        .as_object_mut()
        .expect("object")
        .remove("bloch_label");
    let err = boudoir::catalogue::validate_family_document(&document)
        .expect_err("unlabelled harness pack must refuse");
    assert_eq!(err.code, "BDR-FIELD", "refusal: {err}");
    assert!(
        err.message.contains("bloch_label"),
        "refusal names the missing label: {err}"
    );
}

#[test]
fn harness_pack_with_foreign_label_refused() {
    // CONTROL: a label outside boudoir's closed set
    // refuses BDR-LABEL under the family's own law.
    let mut document = harness_eval_suite_document();
    document["bloch_label"] = json!("sfw");
    let err = boudoir::catalogue::validate_family_document(&document)
        .expect_err("foreign-labelled harness pack must refuse");
    assert_eq!(err.code, "BDR-LABEL", "refusal: {err}");
}

fn game_pattern_document() -> Value {
    json!({
        "format": "game-pattern-template/1",
        "id": "gate-game-pattern",
        "version": 1,
        "provenance": good_provenance(),
        "pattern_kind": "gate-fixture",
        "mechanism": "A fixture mechanism for the gate battery.",
        "inputs": ["fixture input"],
        "state": ["fixture state"],
        "rules": ["fixture rule"],
        "gates": ["fixture gate"],
        "source_game": "Gate Fixture",
        "origin_lane": "agw-review-20261201",
        "adoption": "candidate"
    })
}

#[test]
fn game_pattern_enrols_and_reads_back() {
    let dir = temp_dir("gamepattern");
    let mut store = Store::open(&dir).expect("fresh store");
    let out = call(
        &mut store,
        "template_enrol",
        json!({
            "document": game_pattern_document(),
            "content_label": "nsfw",
            "provenance": good_provenance()
        }),
    )
    .expect("game-pattern enrolment must succeed");
    assert_eq!(out["family"], json!("game-pattern"));
    let (_, doc) = store.get_document("gate-game-pattern").expect("read back");
    assert_eq!(doc["origin_lane"], json!("agw-review-20261201"));
}

#[test]
fn game_pattern_sfw_label_enrols() {
    // The Bloch label set gained `sfw` by Owner ruling
    // (2026-12-02); a game-pattern enrolment under `sfw`
    // succeeds, and the entry carries the `sfw` label.
    let dir = temp_dir("gamepattern-sfw");
    let mut store = Store::open(&dir).expect("fresh store");
    let out = call(
        &mut store,
        "template_enrol",
        json!({
            "document": game_pattern_document(),
            "content_label": "sfw",
            "provenance": good_provenance()
        }),
    )
    .expect("sfw enrolment must succeed");
    assert_eq!(out["family"], json!("game-pattern"));
    let list = call(&mut store, "catalogue_list", json!({})).expect("list");
    let entry = list["entries"]
        .as_array()
        .expect("entries array")
        .iter()
        .find(|e| e["id"] == json!("gate-game-pattern"))
        .expect("enrolled entry listed");
    assert_eq!(entry["content_label"], json!("sfw"));
}

#[test]
fn planted_game_pattern_bogus_label_refused() {
    // CONTROL: the Bloch label set stays closed (`nsfw` |
    // `nsfw-pure` | `sfw`); a label outside the set on a
    // game-pattern enrolment refuses by name (BDR-LABEL).
    let dir = temp_dir("gamepattern-bogus");
    let mut store = Store::open(&dir).expect("fresh store");
    let err = call(
        &mut store,
        "template_enrol",
        json!({
            "document": game_pattern_document(),
            "content_label": "bogus",
            "provenance": good_provenance()
        }),
    )
    .expect_err("bogus label must be refused");
    assert_eq!(err.code, "BDR-LABEL", "got: {}", err.message);
}

#[test]
fn planted_game_pattern_wrong_origin_lane_refused() {
    // CONTROL: a game-pattern document whose origin_lane
    // is not the harvesting lane refuses by name
    // (BDR-FIELD).
    let dir = temp_dir("gamepattern-origin");
    let mut store = Store::open(&dir).expect("fresh store");
    let mut document = game_pattern_document();
    document
        .as_object_mut()
        .expect("object")
        .insert("origin_lane".to_string(), json!("some-other-lane"));
    let err = call(
        &mut store,
        "template_enrol",
        json!({
            "document": document,
            "content_label": "nsfw",
            "provenance": good_provenance()
        }),
    )
    .expect_err("wrong origin_lane must be refused");
    assert_eq!(err.code, "BDR-FIELD", "got: {}", err.message);
}

#[test]
fn planted_game_pattern_unknown_field_refused() {
    // CONTROL: the game-pattern kind is field-strict; an
    // unadmitted field refuses by name (BDR-FIELD).
    let dir = temp_dir("gamepattern-field");
    let mut store = Store::open(&dir).expect("fresh store");
    let mut document = game_pattern_document();
    document
        .as_object_mut()
        .expect("object")
        .insert("bogus_field".to_string(), json!("x"));
    let err = call(
        &mut store,
        "template_enrol",
        json!({
            "document": document,
            "content_label": "nsfw",
            "provenance": good_provenance()
        }),
    )
    .expect_err("unknown field must be refused");
    assert_eq!(err.code, "BDR-FIELD", "got: {}", err.message);
}

#[test]
fn source_manifest_freeze_pins() {
    // Ground truth from the source catalogues' own
    // manifests (garment-templates programme), extracted
    // at harvest: boudoir's freeze identity must equal
    // the identity the artefacts already carry.
    let store = shipped();
    let (entry, _) = store.get_document("bikini-brief").expect("bikini-brief");
    assert_eq!(
        entry.sha256.as_deref(),
        Some("cb4e5d77edebb2cf458e43eaaa2d1501439b58af838d325777b5a8369986e77b")
    );
    let (entry, _) = store
        .get_document("lux-hair-bob-messy")
        .expect("lux-hair-bob-messy");
    assert_eq!(
        entry.sha256.as_deref(),
        Some("faedcce4b5a9c014accceb09472b81e85429a17efd2f144bcfbccef889ed8b0c")
    );
}

#[test]
fn twin_run_list_byte_identical() {
    let mut store = shipped();
    let a = call(&mut store, "catalogue_list", json!({})).expect("list a");
    let b = call(&mut store, "catalogue_list", json!({})).expect("list b");
    assert_eq!(to_canonical_json(&a), to_canonical_json(&b));
    assert_eq!(a["count"], json!(321)); // 321 total: 316 + 5 character-construction (reconciliation landing, 2026-12-24)
}

#[test]
fn planted_unprovenanced_enrol_refused() {
    // CONTROL: an enrolment whose provenance argument is
    // empty must be refused by name (BDR-PROVENANCE).
    let dir = temp_dir("unprovenanced");
    let mut store = Store::open(&dir).expect("fresh store");
    let document = json!({
        "format": "expression-template/1",
        "id": "gate-expression",
        "version": 1,
        "provenance": good_provenance(),
        "panel": "Fac_",
        "relations": [{
            "key": "Fac_X", "kind": "linear",
            "terms": [{"key": "Aa", "coefficient": 0.5}],
            "detail": "d", "evidence": "e", "flags": []
        }]
    });
    let err = call(
        &mut store,
        "template_enrol",
        json!({"document": document, "content_label": "nsfw", "provenance": {}}),
    )
    .expect_err("unprovenanced enrolment must be refused");
    assert_eq!(err.code, "BDR-PROVENANCE", "got: {}", err.message);

    // And the document-level half of the law: a document
    // carrying no provenance of its own is refused too,
    // even with a good enrolment argument.
    let mut document = document;
    document
        .as_object_mut()
        .expect("object")
        .remove("provenance");
    let err = call(
        &mut store,
        "template_enrol",
        json!({
            "document": document,
            "content_label": "nsfw",
            "provenance": good_provenance()
        }),
    )
    .expect_err("document without provenance must be refused");
    assert_eq!(err.code, "BDR-PROVENANCE", "got: {}", err.message);
}

#[test]
fn planted_bad_freeze_refused() {
    // CONTROL: tamper one enrolled document on disk; the
    // read must refuse by name (BDR-FREEZE), never serve
    // the tampered bytes.
    let dir = temp_dir("badfreeze");
    copy_tree(Path::new("catalogue"), &dir);
    let target = dir.join("templates/bikini-brief.json");
    let text = fs::read_to_string(&target).expect("read template");
    let tampered = text.replacen("\"hip\":0.5", "\"hip\":0.6", 1);
    assert_ne!(text, tampered, "the tamper must actually change the file");
    fs::write(&target, tampered).expect("write tampered");
    let store = Store::open(&dir).expect("store opens");
    let err = store
        .get_document("bikini-brief")
        .expect_err("tampered freeze must be refused");
    assert_eq!(err.code, "BDR-FREEZE", "got: {}", err.message);
}

#[test]
fn pending_entry_refused_by_name() {
    // CONTROL: a pending entry refuses by name on read
    // (BDR-PENDING), never serving a document it does not
    // hold. Planted subject: see plant_pending.
    let dir = temp_dir("pending");
    copy_tree(Path::new("catalogue"), &dir);
    plant_pending(&dir, "gate-pending-standard");
    let store = Store::open(&dir).expect("store opens");
    let err = store
        .get_document("gate-pending-standard")
        .expect_err("pending entry must refuse");
    assert_eq!(err.code, "BDR-PENDING", "got: {}", err.message);
}

#[test]
fn resolve_hand_computed_and_twin_run() {
    // Hand-computed from the template's own bindings:
    // waistband circumference = hip x 1.0 - 0.015
    //   = 0.90 - 0.015 = 0.885
    // front_panel height = torso x rise(default 0.42)
    //   = 0.60 x 0.42 = 0.252
    let mut store = shipped();
    let args = json!({
        "id": "bikini-brief",
        "body": {
            "format": "body-parameters/1",
            "id": "gate-body",
            "quantities": {
                "height": 1.65,
                "circumference:bust": 0.88,
                "circumference:underbust": 0.72,
                "circumference:waist": 0.70,
                "circumference:hip": 0.90,
                "circumference:thigh": 0.55,
                "circumference:calf": 0.36,
                "length:torso": 0.60
            }
        }
    });
    let a = call(&mut store, "template_resolve", args.clone()).expect("resolve a");
    let b = call(&mut store, "template_resolve", args).expect("resolve b");
    assert_eq!(
        to_canonical_json(&a),
        to_canonical_json(&b),
        "twin-run resolve"
    );
    assert_eq!(a["format"], json!("resolved-garment/1"));
    let panels = a["panels"].as_array().expect("panels");
    let waistband = panels
        .iter()
        .find(|p| p["name"] == json!("waistband"))
        .expect("waistband panel");
    let circ = waistband["circumference_m"]
        .as_f64()
        .expect("circumference_m");
    assert!(
        (circ - 0.885).abs() < 1e-12,
        "waistband circumference {circ} != 0.885"
    );
    let front = panels
        .iter()
        .find(|p| p["name"] == json!("front_panel"))
        .expect("front panel");
    let height = front["height_m"].as_f64().expect("height_m");
    assert!(
        (height - 0.252).abs() < 1e-12,
        "front height {height} != 0.252"
    );
}

#[test]
fn planted_hip_bound_skirt_refused_station_bind() {
    // E2E-4 control (2026-12-01): the Prima F3 defect —
    // a skirt anchored at the waist whose circumference
    // binds the hip quantity — planted into the shipped
    // prima-outfit-ivory-blouse template must refuse at
    // parse with GTM-STATION-BIND, and the shipped
    // (cured, waist-bound) template must parse clean.
    let text = fs::read_to_string("catalogue/templates/prima-outfit-ivory-blouse.json")
        .expect("prima template readable");
    boudoir::garment::Template::parse(&text).expect("cured prima template parses");
    let mut value: Value = serde_json::from_str(&text).unwrap();
    let skirt = value["panels"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|p| p["name"] == json!("skirt"))
        .expect("skirt panel");
    skirt["circumference"] = json!({ "body": "circumference:hip", "scale": 1.02 });
    let err = boudoir::garment::Template::from_value(&value).unwrap_err();
    assert_eq!(err.code, "GTM-STATION-BIND", "{err}");
}

#[test]
fn resolve_other_family_refused() {
    let mut store = shipped();
    let err = call(
        &mut store,
        "template_resolve",
        json!({
            "id": "fac-panel-algebra",
            "body": {"format": "body-parameters/1", "id": "b", "quantities": {"height": 1.65}}
        }),
    )
    .expect_err("non-clothing resolve must refuse");
    assert_eq!(err.code, "BDR-RESOLVE-UNSUPPORTED", "got: {}", err.message);
}

#[test]
fn enrol_happy_path_duplicate_and_pending_fulfilment() {
    let dir = temp_dir("enrol");
    copy_tree(Path::new("catalogue"), &dir);
    plant_pending(&dir, "gate-pending-standard");
    let mut store = Store::open(&dir).expect("store opens");

    let document = json!({
        "format": "expression-template/1",
        "id": "gate-expression",
        "version": 1,
        "provenance": good_provenance(),
        "panel": "Fac_",
        "relations": [{
            "key": "Fac_X", "kind": "linear",
            "terms": [{"key": "Aa", "coefficient": 0.5}],
            "detail": "d", "evidence": "e", "flags": []
        }]
    });
    let out = call(
        &mut store,
        "template_enrol",
        json!({
            "document": document.clone(),
            "content_label": "nsfw",
            "provenance": good_provenance()
        }),
    )
    .expect("enrol succeeds");
    assert_eq!(out["status"], json!("enrolled"));
    assert_eq!(out["fulfilled_pending"], json!(false));

    let err = call(
        &mut store,
        "template_enrol",
        json!({
            "document": document,
            "content_label": "nsfw",
            "provenance": good_provenance()
        }),
    )
    .expect_err("duplicate enrolment must be refused");
    assert_eq!(err.code, "BDR-DUPLICATE", "got: {}", err.message);

    // A pending interaction slot is fulfilled by an
    // enrolment of the same id and family.
    let interaction = json!({
        "format": "interaction-template/1",
        "id": "gate-pending-standard",
        "version": 1,
        "provenance": good_provenance(),
        "entry_schema": {
            "entry_fields": ["id"],
            "template_block": ["geometry"],
            "rating_fields": ["difficulty"]
        },
        "naming_ruling": "gate",
        "source_law": "gate"
    });
    let out = call(
        &mut store,
        "template_enrol",
        json!({
            "document": interaction,
            "content_label": "nsfw-pure",
            "provenance": good_provenance()
        }),
    )
    .expect("pending fulfilment succeeds");
    assert_eq!(out["fulfilled_pending"], json!(true));
    let (_, doc) = store
        .get_document("gate-pending-standard")
        .expect("fulfilled entry reads");
    assert_eq!(doc["id"], json!("gate-pending-standard"));
}

fn shipped_doc(id: &str) -> Value {
    shipped().get_document(id).expect("shipped document").1
}

fn enrol_into_scratch(
    name: &str,
    document: Value,
    label: &str,
) -> (PathBuf, Result<Value, boudoir::tools::Failure>) {
    let dir = temp_dir(name);
    copy_tree(Path::new("catalogue"), &dir);
    let mut store = Store::open(&dir).expect("store opens");
    let out = call(
        &mut store,
        "template_enrol",
        json!({
            "document": document,
            "content_label": label,
            "provenance": good_provenance()
        }),
    );
    (dir, out)
}

#[test]
fn instance_enrolments_present_and_valid() {
    // One enrolled instance of each V2 kind validates
    // against its base through the tool surface.
    let mut store = shipped();
    for id in ["fac-panel-subset-solenne", "III", "INT-III"] {
        let out = call(&mut store, "template_validate", json!({"id": id}))
            .unwrap_or_else(|e| panic!("{id} validates: {}", e.message));
        assert_eq!(out["valid"], json!(true), "{id}");
    }
    // The scene kind's structural invariant: the freeze
    // the manifest records is the document's own
    // `freeze_hash` field (the omit-law identity).
    let (entry, doc) = store.get_document("INT-III").expect("INT-III reads");
    assert_eq!(
        entry.sha256.as_deref(),
        doc["freeze_hash"].as_str(),
        "scene freeze is its freeze_hash field"
    );
}

#[test]
fn instance_base_absent_refused() {
    // CONTROL: an instance naming a base that is not
    // enrolled refuses by name (BDR-NOTFOUND) — the
    // founding rule: instances enrol only against an
    // already-enrolled structure.
    let mut document = shipped_doc("fac-panel-subset-sable");
    let obj = document.as_object_mut().expect("object");
    obj.insert("id".into(), json!("gate-subset-absent"));
    obj["base_template"]["id"] = json!("no-such-base");
    let (_dir, out) = enrol_into_scratch("absent-base", document, "nsfw");
    let err = out.expect_err("absent base must be refused");
    assert_eq!(err.code, "BDR-NOTFOUND", "got: {}", err.message);
    assert!(
        err.message.contains("no-such-base"),
        "refusal names the base: {}",
        err.message
    );
}

#[test]
fn instance_tampered_base_freeze_refused() {
    // CONTROL: an instance naming the right base at the
    // wrong freeze refuses (BDR-FREEZE), naming both
    // hashes.
    let mut document = shipped_doc("fac-panel-subset-sable");
    let obj = document.as_object_mut().expect("object");
    obj.insert("id".into(), json!("gate-subset-tampered"));
    let named = obj["base_template"]["sha256"]
        .as_str()
        .expect("base freeze")
        .to_string();
    let flipped = format!(
        "{}{}",
        if named.starts_with('0') { "1" } else { "0" },
        &named[1..]
    );
    obj["base_template"]["sha256"] = json!(flipped);
    let (_dir, out) = enrol_into_scratch("tampered-base", document, "nsfw");
    let err = out.expect_err("tampered source freeze must be refused");
    assert_eq!(err.code, "BDR-FREEZE", "got: {}", err.message);
    assert!(
        err.message.contains("fac-panel-algebra"),
        "refusal names the base: {}",
        err.message
    );
}

#[test]
fn instance_unadmitted_field_refused() {
    // CONTROL: an entry carrying a field its structure
    // does not admit refuses by name (BDR-FIELD). The
    // relational pass runs before the duplicate check,
    // so the shipped entry's own id is no shield.
    let mut document = shipped_doc("III");
    document
        .as_object_mut()
        .expect("object")
        .insert("gate_bogus_field".into(), json!(true));
    let (_dir, out) = enrol_into_scratch("unadmitted-field", document, "nsfw-pure");
    let err = out.expect_err("unadmitted field must be refused");
    assert_eq!(err.code, "BDR-FIELD", "got: {}", err.message);
    assert!(
        err.message.contains("gate_bogus_field"),
        "refusal names the field: {}",
        err.message
    );
}

#[test]
fn instance_removed_key_not_in_base_refused() {
    // CONTROL: a delta removing a key the base algebra
    // does not carry refuses by name (BDR-FIELD). The
    // counts are kept arithmetically consistent so the
    // relational law is the one that fires.
    let mut document = shipped_doc("fac-panel-subset-sable");
    let obj = document.as_object_mut().expect("object");
    obj.insert("id".into(), json!("gate-subset-badkey"));
    obj["delta"]["removed_keys"] = json!(["Fac_Not_A_Key"]);
    let recorded = obj["delta"]["panel_key_count"].as_i64().expect("count");
    obj["delta"]["panel_key_count"] = json!(recorded - 1);
    let (_dir, out) = enrol_into_scratch("bad-removed-key", document, "nsfw");
    let err = out.expect_err("unknown removed key must be refused");
    assert_eq!(err.code, "BDR-FIELD", "got: {}", err.message);
    assert!(
        err.message.contains("Fac_Not_A_Key"),
        "refusal names the key: {}",
        err.message
    );
}

#[test]
fn scene_template_tamper_refused() {
    // CONTROL: the scene kind's omit-law freeze is a
    // real freeze — tamper a value in the stored scene
    // document and the read refuses (BDR-FREEZE).
    let dir = temp_dir("scene-tamper");
    copy_tree(Path::new("catalogue"), &dir);
    let target = dir.join("templates/INT-III.json");
    let mut doc: Value =
        serde_json::from_str(&fs::read_to_string(&target).expect("read scene")).expect("parses");
    doc["loop"]["frames"] = json!(73);
    fs::write(&target, serde_json::to_string(&doc).expect("serialize")).expect("write tampered");
    let store = Store::open(&dir).expect("store opens");
    let err = store
        .get_document("INT-III")
        .expect_err("tampered scene freeze must be refused");
    assert_eq!(err.code, "BDR-FREEZE", "got: {}", err.message);
}

#[test]
fn cookbook_surface_present_and_valid() {
    // The folded surface, end to end through the tools:
    // both cookbooks validate against their structure
    // and links; the lists, gets, and link map serve.
    let mut store = shipped();
    for id in [
        "episode-voice-pass",
        "ache-scene-request",
        "hypnosis-corruption-sidescroller-pipeline",
    ] {
        let out = call(&mut store, "template_validate", json!({"id": id}))
            .unwrap_or_else(|e| panic!("{id} validates: {}", e.message));
        assert_eq!(out["valid"], json!(true), "{id}");
        assert_eq!(out["format"], json!("cookbook/1"), "{id}");
    }
    let list = call(&mut store, "cookbook_list", json!({})).expect("cookbook list");
    assert_eq!(list["count"], json!(3));
    let got = call(
        &mut store,
        "cookbook_get",
        json!({"id": "ache-scene-request"}),
    )
    .expect("cookbook get");
    assert_eq!(got["document"]["format"], json!("cookbook/1"));
    assert_eq!(got["document"]["steps"].as_array().expect("steps").len(), 3);
    // The reconciliation landing (0.17.1) ports the
    // pipeline-validation cookbook from the retired
    // 217 lineage: 24 steps in its struck form (the
    // toroei leg removed by Owner ruling 2026-12-07;
    // no step id names it) and its links[] pins the
    // Mind Fall ardor scaffold (G6).
    let got = call(
        &mut store,
        "cookbook_get",
        json!({"id": "hypnosis-corruption-sidescroller-pipeline"}),
    )
    .expect("cookbook get");
    assert_eq!(got["document"]["format"], json!("cookbook/1"));
    let steps = got["document"]["steps"].as_array().expect("steps");
    assert_eq!(steps.len(), 24);
    assert!(
        steps
            .iter()
            .all(|s| !s["step_id"].as_str().expect("step id").contains("toroei")),
        "struck leg must not reappear"
    );
    let links = call(&mut store, "link_catalog", json!({})).expect("link catalog");
    assert_eq!(links["count"], json!(49)); // 49: 39 + 10 fw link records (JS frameworks tranche 1, 2026-12-16)
    let servers =
        call(&mut store, "link_catalog", json!({"kind": "mcp-server"})).expect("link kind filter");
    assert_eq!(servers["count"], json!(7));
    // The harness landing (0.15.0) adds four
    // downstream-reference link records for the
    // ardor-placed scaffolds (T-GAME-1/2, T-MQ-1/2);
    // the reconciliation landing (0.17.1) adds a
    // fifth: the Mind Fall ardor scaffold, plus the
    // boudoir and mesmer mcp-server link records.
    // The Mobbin section-tour landing adds a sixth:
    // the ranch-section-tour template link record.
    // The Salvo template enrolment (2026-12-12)
    // adds a seventh: the wannier-mcp-salvo-server
    // template link record.
    // The fw-leptos enrolment (W2 Leptos lane,
    // 2026-12-12) adds a sixteenth
    // downstream-reference: the Leptos web-app
    // template link record.
    let scaffolds = call(
        &mut store,
        "link_catalog",
        json!({"kind": "downstream-reference"}),
    )
    .expect("link kind filter");
    assert_eq!(scaffolds["count"], json!(42)); // 42: 32 + 10 fw downstream-reference records (JS frameworks tranche 1, 2026-12-16)
    let skills = call(&mut store, "skill_list", json!({})).expect("skill list");
    assert_eq!(skills["count"], json!(3));
    let skill = call(&mut store, "skill_get", json!({"id": "hypno-technique"})).expect("skill get");
    assert!(
        skill["document"]["body"]
            .as_str()
            .expect("skill body")
            .contains("SSB-AM"),
        "the enrolled body is the skill document itself"
    );
}

#[test]
fn cookbook_get_wrong_kind_refused() {
    // A skill id is not a cookbook and a cookbook id is
    // not a skill; each get refuses the other by name.
    let mut store = shipped();
    let err = call(&mut store, "cookbook_get", json!({"id": "hypno-technique"}))
        .expect_err("a skill id is not a cookbook");
    assert_eq!(err.code, "BDR-FORMAT", "got: {}", err.message);
    let err = call(&mut store, "skill_get", json!({"id": "ache-scene-request"}))
        .expect_err("a cookbook id is not a skill");
    assert_eq!(err.code, "BDR-FORMAT", "got: {}", err.message);
}

#[test]
fn cookbook_never_executes() {
    // CONTROL: there is no run path. The execution law
    // is structural — the dispatch table refuses the
    // name outright, for any id.
    let mut store = shipped();
    let err = call(
        &mut store,
        "cookbook_run",
        json!({"id": "ache-scene-request"}),
    )
    .expect_err("cookbook_run must not exist");
    assert!(err.message.contains("unknown tool"), "got: {}", err.message);
}

#[test]
fn cookbook_unenrolled_structure_refused() {
    // CONTROL: a cookbook enrols only against an
    // already-enrolled structure. Into a fresh, empty
    // catalogue the base is absent and refuses by name.
    let dir = temp_dir("cookbook-no-structure");
    let mut store = Store::open(&dir).expect("fresh store");
    let document = shipped_doc("episode-voice-pass");
    let err = call(
        &mut store,
        "template_enrol",
        json!({
            "document": document,
            "content_label": "nsfw",
            "provenance": good_provenance()
        }),
    )
    .expect_err("unenrolled structure must refuse");
    assert_eq!(err.code, "BDR-NOTFOUND", "got: {}", err.message);
    assert!(
        err.message.contains("cookbook-structure"),
        "refusal names the structure: {}",
        err.message
    );
}

#[test]
fn cookbook_dangling_link_refused() {
    // CONTROL: a cookbook pinning a link that is not
    // enrolled refuses by name (BDR-NOTFOUND) — links
    // resolve like bases do.
    let mut document = shipped_doc("episode-voice-pass");
    let obj = document.as_object_mut().expect("object");
    obj.insert("id".into(), json!("gate-cookbook-dangling"));
    obj["links"] = json!([{"id": "no-such-link", "sha256": "0".repeat(64)}]);
    let (_dir, out) = enrol_into_scratch("cookbook-dangling", document, "nsfw");
    let err = out.expect_err("dangling link must be refused");
    assert_eq!(err.code, "BDR-NOTFOUND", "got: {}", err.message);
    assert!(
        err.message.contains("no-such-link"),
        "refusal names the link: {}",
        err.message
    );
}

#[test]
fn cookbook_link_freeze_mismatch_refused() {
    // CONTROL: a cookbook pinning an enrolled link at
    // the wrong freeze refuses (BDR-FREEZE), naming the
    // link and both hashes.
    let mut document = shipped_doc("episode-voice-pass");
    let obj = document.as_object_mut().expect("object");
    obj.insert("id".into(), json!("gate-cookbook-drift"));
    let named = obj["links"][0]["sha256"]
        .as_str()
        .expect("link freeze")
        .to_string();
    let flipped = format!(
        "{}{}",
        if named.starts_with('0') { "1" } else { "0" },
        &named[1..]
    );
    obj["links"][0]["sha256"] = json!(flipped);
    let (_dir, out) = enrol_into_scratch("cookbook-drift", document, "nsfw");
    let err = out.expect_err("drifted link freeze must be refused");
    assert_eq!(err.code, "BDR-FREEZE", "got: {}", err.message);
    assert!(
        err.message.contains("torori"),
        "refusal names the link: {}",
        err.message
    );
}

#[test]
fn cookbook_step_undeclared_link_refused() {
    // CONTROL: a step may target only a link the
    // cookbook itself declares and pins. `ardor` is an
    // enrolled link record, but this cookbook does not
    // declare it — the step refuses by name.
    let mut document = shipped_doc("episode-voice-pass");
    let obj = document.as_object_mut().expect("object");
    obj.insert("id".into(), json!("gate-cookbook-undeclared"));
    obj["steps"][0]["link"] = json!("ardor");
    let (_dir, out) = enrol_into_scratch("cookbook-undeclared", document, "nsfw");
    let err = out.expect_err("undeclared step link must be refused");
    assert_eq!(err.code, "BDR-FIELD", "got: {}", err.message);
    assert!(
        err.message.contains("ardor"),
        "refusal names the link: {}",
        err.message
    );
}

#[test]
fn cookbook_ache_override_claim_refused() {
    // CONTROL: a step claiming to arm ache refuses by
    // name (BDR-ACHE), naming the claim — the claim scan
    // fires before field law, so the refusal is the ache
    // law's, not a generic unknown-field refusal.
    let mut document = shipped_doc("ache-scene-request");
    let obj = document.as_object_mut().expect("object");
    obj.insert("id".into(), json!("gate-cookbook-override"));
    obj["steps"][0]
        .as_object_mut()
        .expect("step object")
        .insert("arm".into(), json!(true));
    let (_dir, out) = enrol_into_scratch("cookbook-override", document, "nsfw");
    let err = out.expect_err("an arming claim must be refused");
    assert_eq!(err.code, "BDR-ACHE", "got: {}", err.message);
    assert!(
        err.message.contains("`arm`"),
        "refusal names the claim: {}",
        err.message
    );
}

#[test]
fn cookbook_ache_step_without_request_block_refused() {
    // CONTROL: an ache step without its ache_request
    // block (stop path + failure path) refuses by name
    // (BDR-ACHE) — the paths are part of the step, not
    // a courtesy.
    let mut document = shipped_doc("ache-scene-request");
    let obj = document.as_object_mut().expect("object");
    obj.insert("id".into(), json!("gate-cookbook-no-request"));
    obj["steps"][0]
        .as_object_mut()
        .expect("step object")
        .remove("ache_request");
    let (_dir, out) = enrol_into_scratch("cookbook-no-request", document, "nsfw");
    let err = out.expect_err("ache step without ache_request must be refused");
    assert_eq!(err.code, "BDR-ACHE", "got: {}", err.message);
    assert!(
        err.message.contains("ache_request"),
        "refusal names the missing block: {}",
        err.message
    );
}

#[test]
fn cookbook_enrol_twin_run_deterministic() {
    // CONTROL: the same cookbook enrolment into two
    // scratch copies of the shipped catalogue produces
    // the same outcome freeze and byte-identical store
    // state.
    let mut document = shipped_doc("episode-voice-pass");
    document
        .as_object_mut()
        .expect("object")
        .insert("id".into(), json!("gate-cookbook-twin"));
    let (dir_a, out_a) = enrol_into_scratch("cookbook-twin-a", document.clone(), "nsfw");
    let (dir_b, out_b) = enrol_into_scratch("cookbook-twin-b", document, "nsfw");
    let a = out_a.expect("twin a enrols");
    let b = out_b.expect("twin b enrols");
    assert_eq!(a["freeze_sha256"], b["freeze_sha256"]);
    for rel in ["catalogue.json", "templates/gate-cookbook-twin.json"] {
        assert_eq!(
            fs::read(dir_a.join(rel)).expect("read a"),
            fs::read(dir_b.join(rel)).expect("read b"),
            "twin-run bytes differ for {rel}"
        );
    }
}

#[test]
fn instance_enrol_twin_run_deterministic() {
    // CONTROL: the same instance enrolment into two
    // scratch copies of the shipped catalogue produces
    // the same outcome freeze and byte-identical store
    // state.
    let mut document = shipped_doc("fac-panel-subset-sable");
    document
        .as_object_mut()
        .expect("object")
        .insert("id".into(), json!("gate-subset-twin"));
    let (dir_a, out_a) = enrol_into_scratch("twin-a", document.clone(), "nsfw");
    let (dir_b, out_b) = enrol_into_scratch("twin-b", document, "nsfw");
    let a = out_a.expect("twin a enrols");
    let b = out_b.expect("twin b enrols");
    assert_eq!(a["freeze_sha256"], b["freeze_sha256"]);
    for rel in ["catalogue.json", "templates/gate-subset-twin.json"] {
        assert_eq!(
            fs::read(dir_a.join(rel)).expect("read a"),
            fs::read(dir_b.join(rel)).expect("read b"),
            "twin-run bytes differ for {rel}"
        );
    }
}

#[test]
fn drama_enrolments_present_and_valid() {
    // The drama family (Owner ruling 2026-12-01): the
    // format-definition structure and the frozen
    // DramaForge template enrol, and the template's
    // freeze is the T4 freeze of record (FREEZE-T4.md)
    // — ground truth from the hypnosis2 programme, not
    // from this code.
    let mut store = shipped();
    for id in [
        "hypnosis2-drama-structure",
        "hypnosis2-drama-episode-template",
    ] {
        let out = call(&mut store, "template_validate", json!({"id": id}))
            .unwrap_or_else(|e| panic!("{id} validates: {}", e.message));
        assert_eq!(out["valid"], json!(true), "{id}");
        assert_eq!(out["family"], json!("drama"), "{id}");
    }
    let (entry, _) = store
        .get_document("hypnosis2-drama-episode-template")
        .expect("drama template reads");
    assert_eq!(
        entry.sha256.as_deref(),
        Some("b82cbc6f4b8781bcbb09e24f43c944f95d224e0343745cf6f21c5714a5548428")
    );
}

#[test]
fn drama_template_without_structure_refused() {
    // CONTROL: a drama template enrols only against an
    // already-enrolled structure — against an empty
    // catalogue it refuses by name (BDR-NOTFOUND).
    let dir = temp_dir("drama-no-structure");
    let mut store = Store::open(&dir).expect("fresh store");
    let document = shipped_doc("hypnosis2-drama-episode-template");
    let err = call(
        &mut store,
        "template_enrol",
        json!({
            "document": document,
            "content_label": "nsfw",
            "provenance": good_provenance()
        }),
    )
    .expect_err("drama template without a structure must be refused");
    assert_eq!(err.code, "BDR-NOTFOUND", "got: {}", err.message);
    assert!(
        err.message.contains("hypnosis2-drama-format/1"),
        "refusal names the format: {}",
        err.message
    );
}

#[test]
fn drama_template_schema_tamper_refused() {
    // CONTROL: the template names its base by content —
    // tamper one law string inside the embedded schema
    // and enrolment refuses (BDR-FREEZE), naming the
    // enrolled structure and both schema hashes.
    let mut document = shipped_doc("hypnosis2-drama-episode-template");
    let obj = document.as_object_mut().expect("object");
    obj.insert("id".into(), json!("gate-drama-schema-tamper"));
    obj["schema"]["commandSet"][0]["law"] = json!("tampered law text");
    let (_dir, out) = enrol_into_scratch("drama-schema-tamper", document, "nsfw");
    let err = out.expect_err("tampered schema must be refused");
    assert_eq!(err.code, "BDR-FREEZE", "got: {}", err.message);
    assert!(
        err.message.contains("hypnosis2-drama-structure"),
        "refusal names the structure: {}",
        err.message
    );
}

#[test]
fn drama_retired_command_100_refused() {
    // CONTROL: the retired pre-T4 shape — commandId
    // 100 where the estate WAIT used to sit — refuses
    // by name. In the original, 100 is the text-segment
    // player; the estate set does not reuse it.
    let mut document = shipped_doc("hypnosis2-drama-episode-template");
    let obj = document.as_object_mut().expect("object");
    obj.insert("id".into(), json!("gate-drama-retired-100"));
    obj["episode"]["template_episode.json"]["commands"][1]["commandId"] = json!(100);
    let (_dir, out) = enrol_into_scratch("drama-retired-100", document, "nsfw");
    let err = out.expect_err("retired commandId 100 must be refused");
    assert_eq!(err.code, "BDR-FIELD", "got: {}", err.message);
    assert!(
        err.message.contains("100"),
        "refusal names the id: {}",
        err.message
    );
}

#[test]
fn drama_b3_slot_carried_and_b4_refused() {
    // CONTROL (the T4 shape): a command carrying the
    // restored fourth bool slot `b3` validates and
    // enrols; a command carrying `b4` — a slot the
    // record does not have — refuses by name.
    let mut document = shipped_doc("hypnosis2-drama-episode-template");
    document
        .as_object_mut()
        .expect("object")
        .insert("id".into(), json!("gate-drama-b3"));
    document["episode"]["template_episode.json"]["commands"][1]["b3"] = json!(true);
    let (_dir, out) = enrol_into_scratch("drama-b3", document, "nsfw");
    let enrolled = out.expect("b3-carrying template enrols");
    assert_eq!(enrolled["status"], json!("enrolled"));

    let mut document = shipped_doc("hypnosis2-drama-episode-template");
    document
        .as_object_mut()
        .expect("object")
        .insert("id".into(), json!("gate-drama-b4"));
    document["episode"]["template_episode.json"]["commands"][1]["b4"] = json!(true);
    let (_dir, out) = enrol_into_scratch("drama-b4", document, "nsfw");
    let err = out.expect_err("b4 must be refused");
    assert_eq!(err.code, "BDR-FIELD", "got: {}", err.message);
    assert!(
        err.message.contains("b4"),
        "refusal names the field: {}",
        err.message
    );
}

#[test]
fn drama_structure_with_retired_id_refused() {
    // CONTROL: the non-reuse law binds the structure
    // itself — a drama structure whose command set
    // carries id 100 refuses intrinsically, by name.
    let mut document = shipped_doc("hypnosis2-drama-structure");
    let obj = document.as_object_mut().expect("object");
    obj.insert("id".into(), json!("gate-drama-structure-100"));
    obj["schema"]["commandSet"]
        .as_array_mut()
        .expect("commandSet array")
        .push(json!({"id": 100, "name": "WAIT", "law": "the retired pre-T4 shape"}));
    let (_dir, out) = enrol_into_scratch("drama-structure-100", document, "nsfw");
    let err = out.expect_err("structure carrying id 100 must be refused");
    assert_eq!(err.code, "BDR-FIELD", "got: {}", err.message);
    assert!(
        err.message.contains("100"),
        "refusal names the id: {}",
        err.message
    );
}

#[test]
fn manga_page_spec_enrols_against_structure() {
    // A page spec enrols as an instance against the
    // enrolled manga page-spec structure: every field
    // it uses is admitted by the structure's vocabulary.
    let mut document = shipped_doc("pilot-page-spec");
    document
        .as_object_mut()
        .expect("object")
        .insert("id".into(), json!("gate-manga-spec"));
    let (_dir, out) = enrol_into_scratch("manga-spec-ok", document, "nsfw");
    let enrolled = out.expect("page spec enrols against its structure");
    assert_eq!(enrolled["status"], json!("enrolled"));
}

#[test]
fn manga_unenrolled_structure_refused() {
    // CONTROL: a page spec enrols only against an
    // already-enrolled structure. Into a fresh, empty
    // catalogue the base is absent and refuses by name.
    let dir = temp_dir("manga-no-structure");
    let mut store = Store::open(&dir).expect("fresh store");
    let document = shipped_doc("pilot-page-spec");
    let err = call(
        &mut store,
        "template_enrol",
        json!({
            "document": document,
            "content_label": "nsfw",
            "provenance": good_provenance()
        }),
    )
    .expect_err("unenrolled structure must refuse");
    assert_eq!(err.code, "BDR-NOTFOUND", "got: {}", err.message);
    assert!(
        err.message.contains("manga-page-structure"),
        "refusal names the structure: {}",
        err.message
    );
}

#[test]
fn manga_unadmitted_field_refused() {
    // CONTROL: a page spec carrying a field the
    // structure does not admit refuses by name
    // (BDR-FIELD) in the relational pass.
    let mut document = shipped_doc("pilot-page-spec");
    let obj = document.as_object_mut().expect("object");
    obj.insert("id".into(), json!("gate-manga-bogus"));
    obj["spec"]
        .as_object_mut()
        .expect("spec object")
        .insert("bogus_field".into(), json!(1));
    let (_dir, out) = enrol_into_scratch("manga-bogus-field", document, "nsfw");
    let err = out.expect_err("unadmitted field must be refused");
    assert_eq!(err.code, "BDR-FIELD", "got: {}", err.message);
    assert!(
        err.message.contains("bogus_field"),
        "refusal names the field: {}",
        err.message
    );
}

#[test]
fn balloon_tail_default_must_be_admitted() {
    // CONTROL: a balloon type whose default tail is
    // not one of the admitted tail styles refuses by
    // name (BDR-FIELD) in the intrinsic pass.
    let mut document = shipped_doc("manga-balloon-lettering");
    let obj = document.as_object_mut().expect("object");
    obj.insert("id".into(), json!("gate-balloon-bad-tail"));
    obj["types"][0]
        .as_object_mut()
        .expect("type object")
        .insert("tail_default".into(), json!("spiral"));
    let (_dir, out) = enrol_into_scratch("balloon-bad-tail", document, "nsfw");
    let err = out.expect_err("unadmitted tail default must be refused");
    assert_eq!(err.code, "BDR-FIELD", "got: {}", err.message);
    assert!(
        err.message.contains("spiral"),
        "refusal names the style: {}",
        err.message
    );
}

#[test]
fn freeze_repair_noop_on_shipped_catalogue() {
    // A conforming catalogue needs no repair: the repair
    // pass reports zero repairs and does not rewrite the
    // manifest.
    let mut store = shipped();
    let manifest_before = fs::read_to_string("catalogue/catalogue.json").expect("read manifest");
    let repairs = store.repair_freezes().expect("repair runs");
    assert!(repairs.is_empty(), "no repairs expected: {repairs:?}");
    let manifest_after = fs::read_to_string("catalogue/catalogue.json").expect("read manifest");
    assert_eq!(manifest_before, manifest_after, "manifest untouched");
}

#[test]
fn freeze_repair_fixes_planted_manifest_drift() {
    // CONTROL: plant a drifted freeze in a scratch copy
    // of the shipped catalogue (one entry's recorded
    // freeze replaced by a foreign hash). The census
    // refuses it by name (BDR-FREEZE); the governed
    // repair re-records exactly that one freeze — the
    // document's own computed freeze, which is the
    // shipped catalogue's recorded value — and the
    // census goes green.
    let dir = temp_dir("freeze-repair");
    copy_tree(Path::new("catalogue"), &dir);
    let target = "cordelia-outfit-scale-dress";
    let original = shipped()
        .get_entry(target)
        .expect("entry exists")
        .sha256
        .clone()
        .expect("enrolled freeze");
    let manifest_path = dir.join("catalogue.json");
    let mut manifest: Value =
        serde_json::from_str(&fs::read_to_string(&manifest_path).expect("read manifest"))
            .expect("manifest parses");
    for entry in manifest["entries"].as_array_mut().expect("entries array") {
        if entry["id"] == target {
            entry["sha256"] =
                json!("0000000000000000000000000000000000000000000000000000000000000000");
        }
    }
    fs::write(
        &manifest_path,
        serde_json::to_string(&manifest).expect("serialize manifest"),
    )
    .expect("write manifest");

    let mut store = Store::open(&dir).expect("store opens");
    let census = store.validate_all();
    assert_eq!(census["ok"], json!(false), "planted drift trips the census");
    assert!(
        census["failures"]
            .as_array()
            .expect("failures")
            .iter()
            .any(|f| f["id"] == target && f["code"] == "BDR-FREEZE"),
        "the planted entry refuses BDR-FREEZE: {census}"
    );

    let repairs = store.repair_freezes().expect("repair runs");
    assert_eq!(repairs.len(), 1, "exactly one repair: {repairs:?}");
    assert_eq!(repairs[0].id, target);
    assert_eq!(
        repairs[0].recorded,
        "0000000000000000000000000000000000000000000000000000000000000000"
    );
    assert_eq!(
        repairs[0].computed, original,
        "repair restores the true freeze"
    );
    let census = store.validate_all();
    assert_eq!(
        census["ok"],
        json!(true),
        "census green after repair: {census}"
    );
    store.get_document(target).expect("repaired entry reads");
}

#[test]
fn kotama_templates_enrolled_and_valid() {
    // Both kotama-style structures are enrolled in the
    // shipped catalogue under the `nsfw` label and
    // validate through the tool surface.
    let mut store = shipped();
    for id in ["kotama-style-spec-template", "kotama-job-template"] {
        let out = call(&mut store, "template_validate", json!({"id": id}))
            .unwrap_or_else(|e| panic!("{id} validates: {}", e.message));
        assert_eq!(out["valid"], json!(true), "{id}");
        assert_eq!(out["family"], json!("kotama-style"), "{id}");
    }
    let (_, spec) = store
        .get_document("kotama-style-spec-template")
        .expect("style-spec template reads");
    assert_eq!(spec["format"], json!("kotama-style-spec/1"));
    let (_, job) = store
        .get_document("kotama-job-template")
        .expect("job template reads");
    assert_eq!(job["format"], json!("kotama-job/1"));
}

#[test]
fn kotama_duplicate_refused() {
    // CONTROL: re-enrolling an already-enrolled kotama
    // document refuses by name (BDR-DUPLICATE).
    let document = shipped_doc("kotama-style-spec-template");
    let (_dir, out) = enrol_into_scratch("kotama-duplicate", document, "nsfw");
    let err = out.expect_err("duplicate enrolment must be refused");
    assert_eq!(err.code, "BDR-DUPLICATE", "got: {}", err.message);
}

#[test]
fn kotama_unadmitted_field_refused() {
    // CONTROL: a kotama job document carrying a field
    // outside its admitted vocabulary refuses by name
    // (BDR-FIELD) in the intrinsic pass.
    let mut document = shipped_doc("kotama-job-template");
    let obj = document.as_object_mut().expect("object");
    obj.insert("id".into(), json!("gate-kotama-bogus"));
    obj.insert("bogus_field".into(), json!(1));
    let (_dir, out) = enrol_into_scratch("kotama-bogus-field", document, "nsfw");
    let err = out.expect_err("unadmitted field must be refused");
    assert_eq!(err.code, "BDR-FIELD", "got: {}", err.message);
    assert!(
        err.message.contains("bogus_field"),
        "refusal names the field: {}",
        err.message
    );
}

#[test]
fn kotama_axis_entry_field_refused() {
    // CONTROL: a style-spec axis entry carrying an
    // unadmitted field refuses by name (BDR-FIELD).
    let mut document = shipped_doc("kotama-style-spec-template");
    let obj = document.as_object_mut().expect("object");
    obj.insert("id".into(), json!("gate-kotama-axis-bogus"));
    obj["axes"][0]
        .as_object_mut()
        .expect("axis object")
        .insert("bogus_axis_field".into(), json!(1));
    let (_dir, out) = enrol_into_scratch("kotama-axis-bogus", document, "nsfw");
    let err = out.expect_err("unadmitted axis field must be refused");
    assert_eq!(err.code, "BDR-FIELD", "got: {}", err.message);
    assert!(
        err.message.contains("bogus_axis_field"),
        "refusal names the field: {}",
        err.message
    );
}

// ─── Style-template family (2026-12-04) ─────────────

#[test]
fn style_templates_enrolled_and_valid() {
    // The style-template structure and the MoonDeep
    // and Strobe instances are enrolled in the shipped catalogue
    // under the `nsfw` label and validate through the
    // tool surface.
    let mut store = shipped();
    for (id, format) in [
        ("style-template", "style-template/1"),
        ("moondeep-style", "moondeep-style/1"),
        ("strobe-style", "strobe-style/1"),
    ] {
        let out = call(&mut store, "template_validate", json!({"id": id}))
            .unwrap_or_else(|e| panic!("{id} validates: {}", e.message));
        assert_eq!(out["valid"], json!(true), "{id}");
        assert_eq!(out["family"], json!("style-template"), "{id}");
        let (_, document) = store.get_document(id).expect("document reads");
        assert_eq!(document["format"], json!(format), "{id}");
    }
}

#[test]
fn style_template_duplicate_refused() {
    // CONTROL: re-enrolling the enrolled structure
    // refuses by name (BDR-DUPLICATE).
    let document = shipped_doc("style-template");
    let (_dir, out) = enrol_into_scratch("style-template-duplicate", document, "nsfw");
    let err = out.expect_err("duplicate enrolment must be refused");
    assert_eq!(err.code, "BDR-DUPLICATE", "got: {}", err.message);
}

#[test]
fn style_instance_unadmitted_term_refused() {
    // CONTROL: an instance naming an envelope term the
    // structure does not admit refuses by name
    // (BDR-FIELD) in the relational pass.
    let mut document = shipped_doc("moondeep-style");
    let obj = document.as_object_mut().expect("object");
    obj.insert("id".into(), json!("gate-moondeep-bogus-term"));
    obj["acceptance_envelope"]["terms"][0]
        .as_object_mut()
        .expect("term object")
        .insert("term".into(), json!("tone.bogus_share"));
    let (_dir, out) = enrol_into_scratch("moondeep-bogus-term", document, "nsfw");
    let err = out.expect_err("unadmitted envelope term must be refused");
    assert_eq!(err.code, "BDR-FIELD", "got: {}", err.message);
    assert!(
        err.message.contains("tone.bogus_share"),
        "refusal names the term: {}",
        err.message
    );
}

#[test]
fn style_instance_unadmitted_spec_field_refused() {
    // CONTROL: an instance carrying a census_spec field
    // outside the family's seven spec sections refuses
    // by name (BDR-FIELD).
    let mut document = shipped_doc("moondeep-style");
    let obj = document.as_object_mut().expect("object");
    obj.insert("id".into(), json!("gate-moondeep-bogus-spec"));
    obj["census_spec"]
        .as_object_mut()
        .expect("spec object")
        .insert("bogus_section".into(), json!({}));
    let (_dir, out) = enrol_into_scratch("moondeep-bogus-spec", document, "nsfw");
    let err = out.expect_err("unadmitted spec field must be refused");
    assert_eq!(err.code, "BDR-FIELD", "got: {}", err.message);
    assert!(
        err.message.contains("bogus_section"),
        "refusal names the field: {}",
        err.message
    );
}

// ─── Scene-template family (harvest landings, 2026-12-05) ──

#[test]
fn scene_templates_enrolled_and_valid() {
    // The scene-template structure and the Aura2 and
    // BDSM Oasis harvest instances are enrolled in the
    // shipped catalogue under the `nsfw` label and
    // validate through the tool surface.
    let mut store = shipped();
    for (id, format) in [
        ("scene-template", "scene-template/1"),
        ("act-scene", "act-scene/1"),
        ("threshold-loop-scene", "threshold-loop-scene/1"),
    ] {
        let out = call(&mut store, "template_validate", json!({"id": id}))
            .unwrap_or_else(|e| panic!("{id} validates: {}", e.message));
        assert_eq!(out["valid"], json!(true), "{id}");
        assert_eq!(out["family"], json!("scene-template"), "{id}");
        let (_, document) = store.get_document(id).expect("document reads");
        assert_eq!(document["format"], json!(format), "{id}");
    }
}

#[test]
fn scene_template_duplicate_refused() {
    // CONTROL: re-enrolling the enrolled structure
    // refuses by name (BDR-DUPLICATE).
    let document = shipped_doc("scene-template");
    let (_dir, out) = enrol_into_scratch("scene-template-duplicate", document, "nsfw");
    let err = out.expect_err("duplicate enrolment must be refused");
    assert_eq!(err.code, "BDR-DUPLICATE", "got: {}", err.message);
}

#[test]
fn scene_instance_unadmitted_parameter_refused() {
    // CONTROL: an instance naming a parameter the
    // structure does not admit refuses by name
    // (BDR-FIELD) in the relational pass.
    let mut document = shipped_doc("act-scene");
    let obj = document.as_object_mut().expect("object");
    obj.insert("id".into(), json!("gate-act-scene-bogus-parameter"));
    obj["parameters"][0]
        .as_object_mut()
        .expect("parameter object")
        .insert("name".into(), json!("bogus_parameter"));
    let (_dir, out) = enrol_into_scratch("act-scene-bogus-parameter", document, "nsfw");
    let err = out.expect_err("unadmitted parameter must be refused");
    assert_eq!(err.code, "BDR-FIELD", "got: {}", err.message);
    assert!(
        err.message.contains("bogus_parameter"),
        "refusal names the parameter: {}",
        err.message
    );
}

#[test]
fn scene_instance_unadmitted_spec_field_refused() {
    // CONTROL: an instance carrying a grammar_spec field
    // outside the family's admitted dimensions refuses
    // by name (BDR-FIELD).
    let mut document = shipped_doc("threshold-loop-scene");
    let obj = document.as_object_mut().expect("object");
    obj.insert("id".into(), json!("gate-threshold-bogus-spec"));
    obj["grammar_spec"]
        .as_object_mut()
        .expect("spec object")
        .insert("bogus_dimension".into(), json!("planted"));
    let (_dir, out) = enrol_into_scratch("threshold-bogus-spec", document, "nsfw");
    let err = out.expect_err("unadmitted spec field must be refused");
    assert_eq!(err.code, "BDR-FIELD", "got: {}", err.message);
    assert!(
        err.message.contains("bogus_dimension"),
        "refusal names the field: {}",
        err.message
    );
}

// ─── Haptics family (G2, 2026-12-03) ──────────────────

const HAPTIC_PROFILE_IDS: [&str; 18] = [
    "alma-haptic-profile",
    "cordelia-haptic-profile",
    "kaisa-haptic-profile",
    "katya-haptic-profile",
    "lana-haptic-profile",
    "lux-haptic-profile",
    "manon-haptic-profile",
    "maren-haptic-profile",
    "piper-haptic-profile",
    "prima-haptic-profile",
    "sadie-haptic-profile",
    "sloane-haptic-profile",
    "solenne-haptic-profile",
    "umbra-haptic-profile",
    "valentina-haptic-profile",
    "vivienne-haptic-profile",
    "yuna-haptic-profile",
    "zuzana-haptic-profile",
];

#[test]
fn charcon_templates_enrolled_and_valid() {
    // The character-construction structure and all four
    // mechanism templates are enrolled in the shipped
    // catalogue under the `nsfw` label and validate
    // through the tool surface.
    let mut store = shipped();
    for (id, format) in [
        ("character-construction", "character-construction/1"),
        ("corrective-layer-template", "corrective-layer-template/1"),
        ("part-kit-template", "part-kit-template/1"),
        (
            "panel-organisation-template",
            "panel-organisation-template/1",
        ),
        ("rig2d-carrier-template", "rig2d-carrier-template/1"),
    ] {
        let out = call(&mut store, "template_validate", json!({"id": id}))
            .unwrap_or_else(|e| panic!("{id} validates: {}", e.message));
        assert_eq!(out["valid"], json!(true), "{id}");
        assert_eq!(out["family"], json!("character-construction"), "{id}");
        let (_, document) = store.get_document(id).expect("document reads");
        assert_eq!(document["format"], json!(format), "{id}");
    }
}

#[test]
fn charcon_template_duplicate_refused() {
    // CONTROL: re-enrolling the enrolled structure
    // refuses by name (BDR-DUPLICATE).
    let document = shipped_doc("character-construction");
    let (_dir, out) = enrol_into_scratch("charcon-duplicate", document, "nsfw");
    let err = out.expect_err("duplicate enrolment must be refused");
    assert_eq!(err.code, "BDR-DUPLICATE", "got: {}", err.message);
}

#[test]
fn charcon_instance_unadmitted_term_refused() {
    // CONTROL: an instance naming a gate term the
    // structure does not admit refuses by name
    // (BDR-FIELD) in the relational pass.
    let mut document = shipped_doc("corrective-layer-template");
    let obj = document.as_object_mut().expect("object");
    obj.insert("id".into(), json!("gate-charcon-bogus-term"));
    obj["gate"]["terms"][0]
        .as_object_mut()
        .expect("term object")
        .insert("term".into(), json!("bend_battery.bogus"));
    let (_dir, out) = enrol_into_scratch("charcon-bogus-term", document, "nsfw");
    let err = out.expect_err("unadmitted gate term must be refused");
    assert_eq!(err.code, "BDR-FIELD", "got: {}", err.message);
    assert!(
        err.message.contains("bend_battery.bogus"),
        "refusal names the term: {}",
        err.message
    );
}

#[test]
fn charcon_instance_unadmitted_spec_field_refused() {
    // CONTROL: an instance carrying a spec field outside
    // the structure's admitted vocabulary refuses by
    // name (BDR-FIELD).
    let mut document = shipped_doc("corrective-layer-template");
    let obj = document.as_object_mut().expect("object");
    obj.insert("id".into(), json!("gate-charcon-bogus-spec"));
    obj["spec"]
        .as_object_mut()
        .expect("spec object")
        .insert("bogus_section".into(), json!("x"));
    let (_dir, out) = enrol_into_scratch("charcon-bogus-spec", document, "nsfw");
    let err = out.expect_err("unadmitted spec field must be refused");
    assert_eq!(err.code, "BDR-FIELD", "got: {}", err.message);
    assert!(
        err.message.contains("bogus_section"),
        "refusal names the field: {}",
        err.message
    );
}

#[test]
fn charcon_instance_unadmitted_kind_refused() {
    // CONTROL: an instance naming a template kind the
    // structure does not admit refuses by name
    // (BDR-FIELD) in the relational pass.
    let mut document = shipped_doc("corrective-layer-template");
    let obj = document.as_object_mut().expect("object");
    obj.insert("id".into(), json!("gate-charcon-bogus-kind"));
    obj.insert("template_kind".into(), json!("bogus-kind"));
    let (_dir, out) = enrol_into_scratch("charcon-bogus-kind", document, "nsfw");
    let err = out.expect_err("unadmitted template kind must be refused");
    assert_eq!(err.code, "BDR-FIELD", "got: {}", err.message);
    assert!(
        err.message.contains("bogus-kind"),
        "refusal names the kind: {}",
        err.message
    );
}

#[test]
fn haptics_enrolments_present_and_valid() {
    // The structure and all 18 character profiles are
    // enrolled; each profile validates against the
    // structure through the tool surface. The per-profile
    // freeze table of record is G2-RECORD.md.
    let mut store = shipped();
    let (entry, _doc) = store
        .get_document("haptic-structure")
        .expect("haptic structure reads");
    assert_eq!(entry.family, "haptics");
    for id in HAPTIC_PROFILE_IDS {
        let out = call(&mut store, "template_validate", json!({"id": id}))
            .unwrap_or_else(|e| panic!("{id} validates: {}", e.message));
        assert_eq!(out["valid"], json!(true), "{id}");
    }
}

#[test]
fn haptic_profile_without_canon_source_refused() {
    // CONTROL: a character profile carrying no
    // canon_source refuses by name (BDR-PROVENANCE) —
    // canon or nothing.
    let mut document = shipped_doc("prima-haptic-profile");
    let obj = document.as_object_mut().expect("object");
    obj.insert("id".into(), json!("gate-haptic-nocanon"));
    obj.remove("canon_source");
    let (_dir, out) = enrol_into_scratch("haptic-nocanon", document, "nsfw-pure");
    let err = out.expect_err("canon-less profile must be refused");
    assert_eq!(err.code, "BDR-PROVENANCE", "got: {}", err.message);
}

#[test]
fn haptic_profile_override_claim_refused() {
    // CONTROL: an ache override claim nested inside a
    // pattern block refuses by name (BDR-ACHE) — a haptic
    // template is data under ache's gate and cannot carry
    // an arming, a ceiling, or a refusal conversion.
    let mut document = shipped_doc("prima-haptic-profile");
    let obj = document.as_object_mut().expect("object");
    obj.insert("id".into(), json!("gate-haptic-override"));
    obj["patterns"][0]["sections"][0]["blocks"][0]["clamp_on_refusal"] = json!(true);
    let (_dir, out) = enrol_into_scratch("haptic-override", document, "nsfw-pure");
    let err = out.expect_err("override claim must be refused");
    assert_eq!(err.code, "BDR-ACHE", "got: {}", err.message);
    assert!(
        err.message.contains("clamp_on_refusal"),
        "refusal names the key: {}",
        err.message
    );
}

#[test]
fn haptic_profile_malformed_pattern_refused() {
    // CONTROL: a pattern block outside ache's own load
    // law (top 101, past the percent scale) refuses by
    // name (BDR-FIELD).
    let mut document = shipped_doc("prima-haptic-profile");
    let obj = document.as_object_mut().expect("object");
    obj.insert("id".into(), json!("gate-haptic-malformed"));
    obj["patterns"][0]["sections"][0]["blocks"][0]["top"] = json!(101);
    let (_dir, out) = enrol_into_scratch("haptic-malformed", document, "nsfw-pure");
    let err = out.expect_err("malformed pattern must be refused");
    assert_eq!(err.code, "BDR-FIELD", "got: {}", err.message);
}

#[test]
fn haptic_profile_tampered_read_refused() {
    // CONTROL: tamper one enrolled profile on disk; the
    // read refuses by name (BDR-FREEZE), never serving
    // the tampered bytes.
    let dir = temp_dir("haptic-badfreeze");
    copy_tree(Path::new("catalogue"), &dir);
    let target = dir.join("templates/prima-haptic-profile.json");
    let text = fs::read_to_string(&target).expect("read profile");
    let tampered = text.replacen("\"Prima\"", "\"Prina\"", 1);
    assert_ne!(text, tampered, "the tamper must change the file");
    fs::write(&target, tampered).expect("write tampered");
    let store = Store::open(&dir).expect("store opens");
    let err = store
        .get_document("prima-haptic-profile")
        .expect_err("tampered freeze must be refused");
    assert_eq!(err.code, "BDR-FREEZE", "got: {}", err.message);
}

#[test]
fn haptic_unlanded_kind_refused() {
    // CONTROL: a scene-composition instance refuses by
    // name until its instance law lands — the structure
    // declares the kind; declaration is not admission.
    // (Until tranche G3 this gate named game-profile;
    // G3 landed that kind's law, and the gate now guards
    // the one kind still unlanded.)
    let document = json!({
        "format": "haptic-template/1",
        "id": "gate-haptic-scene",
        "version": 1,
        "provenance": good_provenance(),
        "base_template": shipped_doc("prima-haptic-profile")["base_template"].clone(),
        "kind": "scene-composition",
        "lanes": []
    });
    let (_dir, out) = enrol_into_scratch("haptic-scene-kind", document, "nsfw");
    let err = out.expect_err("unlanded kind must be refused");
    assert_eq!(err.code, "BDR-FIELD", "got: {}", err.message);
    assert!(
        err.message.contains("scene-composition"),
        "refusal names the kind: {}",
        err.message
    );
}

// ─── Haptics family, game profiles (G3, 2026-12-03) ────

const HAPTIC_GAME_PROFILE_IDS: [&str; 5] = [
    "assigned-binding-game-profile",
    "damage-pulse-game-profile",
    "position-sync-game-profile",
    "rhythm-game-profile",
    "scene-sync-game-profile",
];

#[test]
fn haptic_game_profiles_present_and_valid() {
    // The five ache.game/v1 adapter profiles are
    // enrolled as game-profile instances; each validates
    // against the structure through the tool surface.
    // The per-profile freeze table of record is
    // G3-RECORD.md.
    let mut store = shipped();
    for id in HAPTIC_GAME_PROFILE_IDS {
        let out = call(&mut store, "template_validate", json!({"id": id}))
            .unwrap_or_else(|e| panic!("{id} validates: {}", e.message));
        assert_eq!(out["valid"], json!(true), "{id}");
    }
}

#[test]
fn haptic_game_profile_malformed_refused() {
    // CONTROL: a mapping cap outside ache's own config
    // law (max_strength 21, past the unified 0..=20)
    // refuses by name (BDR-FIELD).
    let mut document = shipped_doc("rhythm-game-profile");
    let obj = document.as_object_mut().expect("object");
    obj.insert("id".into(), json!("gate-haptic-game-malformed"));
    obj["profile"]["mappings"][0]["max_strength"] = json!(21);
    let (_dir, out) = enrol_into_scratch("haptic-game-malformed", document, "nsfw");
    let err = out.expect_err("malformed game profile must be refused");
    assert_eq!(err.code, "BDR-FIELD", "got: {}", err.message);
    assert!(
        err.message.contains("max_strength"),
        "refusal names the field: {}",
        err.message
    );
}

#[test]
fn haptic_game_profile_override_claim_refused() {
    // CONTROL: an ache override claim nested inside a
    // mapping refuses by name (BDR-ACHE) — the game
    // profile is data under ache's gate, exactly as the
    // character profile is.
    let mut document = shipped_doc("rhythm-game-profile");
    let obj = document.as_object_mut().expect("object");
    obj.insert("id".into(), json!("gate-haptic-game-override"));
    obj["profile"]["mappings"][0]["clamp_on_refusal"] = json!(true);
    let (_dir, out) = enrol_into_scratch("haptic-game-override", document, "nsfw");
    let err = out.expect_err("override claim must be refused");
    assert_eq!(err.code, "BDR-ACHE", "got: {}", err.message);
    assert!(
        err.message.contains("clamp_on_refusal"),
        "refusal names the key: {}",
        err.message
    );
}

#[test]
fn haptic_game_profile_undeclared_param_refused() {
    // CONTROL: a slot naming a parameter the profile
    // never declared refuses by name (BDR-FIELD).
    let mut document = shipped_doc("rhythm-game-profile");
    let obj = document.as_object_mut().expect("object");
    obj.insert("id".into(), json!("gate-haptic-game-undeclared"));
    obj["profile"]["mappings"][0]["device"] = json!("$param.device_9");
    let (_dir, out) = enrol_into_scratch("haptic-game-undeclared", document, "nsfw");
    let err = out.expect_err("undeclared parameter slot must be refused");
    assert_eq!(err.code, "BDR-FIELD", "got: {}", err.message);
    assert!(
        err.message.contains("device_9"),
        "refusal names the parameter: {}",
        err.message
    );
}

#[test]
fn haptic_game_profile_tampered_read_refused() {
    // CONTROL: tamper one enrolled game profile on
    // disk; the read refuses by name (BDR-FREEZE), never
    // serving the tampered bytes.
    let dir = temp_dir("haptic-game-badfreeze");
    copy_tree(Path::new("catalogue"), &dir);
    let target = dir.join("templates/rhythm-game-profile.json");
    let text = fs::read_to_string(&target).expect("read profile");
    let tampered = text.replacen("note.hit", "note.hiu", 1);
    assert_ne!(text, tampered, "the tamper must change the file");
    fs::write(&target, tampered).expect("write tampered");
    let store = Store::open(&dir).expect("store opens");
    let err = store
        .get_document("rhythm-game-profile")
        .expect_err("tampered freeze must be refused");
    assert_eq!(err.code, "BDR-FREEZE", "got: {}", err.message);
}

// ----------------------------------------------------------------
// The game-declaration format (alignment tranche G4)
// ----------------------------------------------------------------

#[test]
fn game_declaration_present_and_valid() {
    // The declaration structure and Strobe's
    // declaration are enrolled; each validates through
    // the tool surface. The freeze table of record is
    // G4-RECORD.md.
    let mut store = shipped();
    for id in ["game-declaration-structure", "strobe-game-declaration"] {
        let out = call(&mut store, "template_validate", json!({"id": id}))
            .unwrap_or_else(|e| panic!("{id} validates: {}", e.message));
        assert_eq!(out["valid"], json!(true), "{id}");
    }
}

#[test]
fn game_declaration_malformed_refused() {
    // CONTROL: an event kind outside the game surface's
    // vocabulary refuses by name (BDR-FIELD).
    let mut document = shipped_doc("strobe-game-declaration");
    let obj = document.as_object_mut().expect("object");
    obj.insert("id".into(), json!("gate-declaration-malformed"));
    obj["events"][0]["kind"] = json!("blink");
    let (_dir, out) = enrol_into_scratch("declaration-malformed", document, "nsfw");
    let err = out.expect_err("malformed declaration must be refused");
    assert_eq!(err.code, "BDR-FIELD", "got: {}", err.message);
    assert!(
        err.message.contains("blink"),
        "refusal names the kind: {}",
        err.message
    );
}

#[test]
fn game_declaration_override_claim_refused() {
    // CONTROL: an ache override claim nested inside the
    // source binding refuses by name (BDR-ACHE) — the
    // declaration is data under ache's gate.
    let mut document = shipped_doc("strobe-game-declaration");
    let obj = document.as_object_mut().expect("object");
    obj.insert("id".into(), json!("gate-declaration-override"));
    obj["source"]["set_ceiling"] = json!(5);
    let (_dir, out) = enrol_into_scratch("declaration-override", document, "nsfw");
    let err = out.expect_err("override claim must be refused");
    assert_eq!(err.code, "BDR-ACHE", "got: {}", err.message);
    assert!(
        err.message.contains("set_ceiling"),
        "refusal names the key: {}",
        err.message
    );
}

#[test]
fn game_declaration_uncovered_event_refused() {
    // CONTROL: an event the bound profile does not map
    // refuses by name (BDR-FIELD) — the relational pass
    // checks the declaration against the profile, never
    // trusts it.
    let mut document = shipped_doc("strobe-game-declaration");
    let obj = document.as_object_mut().expect("object");
    obj.insert("id".into(), json!("gate-declaration-uncovered"));
    obj["events"].as_array_mut().expect("events").push(json!({
        "name": "scene.glow",
        "kind": "set",
        "semantics": "A glow level the bound profile never maps."
    }));
    let (_dir, out) = enrol_into_scratch("declaration-uncovered", document, "nsfw");
    let err = out.expect_err("uncovered event must be refused");
    assert_eq!(err.code, "BDR-FIELD", "got: {}", err.message);
    assert!(
        err.message.contains("scene.glow"),
        "refusal names the event: {}",
        err.message
    );
}

#[test]
fn game_declaration_citation_drift_refused() {
    // CONTROL: a game_profile citation whose freeze has
    // drifted from the enrolled profile refuses by name
    // (BDR-FREEZE).
    let mut document = shipped_doc("strobe-game-declaration");
    let obj = document.as_object_mut().expect("object");
    obj.insert("id".into(), json!("gate-declaration-drift"));
    obj["game_profile"]["sha256"] = json!("0".repeat(64));
    let (_dir, out) = enrol_into_scratch("declaration-drift", document, "nsfw");
    let err = out.expect_err("drifted citation must be refused");
    assert_eq!(err.code, "BDR-FREEZE", "got: {}", err.message);
}

#[test]
fn game_declaration_tampered_read_refused() {
    // CONTROL: tamper the enrolled declaration on disk;
    // the read refuses by name (BDR-FREEZE), never
    // serving the tampered bytes.
    let dir = temp_dir("declaration-badfreeze");
    copy_tree(Path::new("catalogue"), &dir);
    let target = dir.join("templates/strobe-game-declaration.json");
    let text = fs::read_to_string(&target).expect("read declaration");
    let tampered = text.replacen("scene.intensity", "scene.intensitx", 1);
    assert_ne!(text, tampered, "the tamper must change the file");
    fs::write(&target, tampered).expect("write tampered");
    let store = Store::open(&dir).expect("store opens");
    let err = store
        .get_document("strobe-game-declaration")
        .expect_err("tampered freeze must be refused");
    assert_eq!(err.code, "BDR-FREEZE", "got: {}", err.message);
}

// ----------------------------------------------------------------
// The device-profile format (generic-BLE tranche T5)
// ----------------------------------------------------------------

const DEVICE_PROFILE_IDS: [&str; 14] = [
    "achesimalert-8f00c4f9",
    "achesimdrop-67606e2a",
    "achesimdropdur-eced48fe",
    "achesimmulti-87853284",
    "achesimmulti-f31b1c1f",
    "achesimstopdrop-673e8556",
    "achesimsw-33fefe3a",
    "achesimsw-87a840de",
    "achesimtwin-3612ff62",
    "achesimtwin-3f6b91e6",
    "achesimuart-5a47c423",
    "achesimuart-7296d094",
    "achesimuart-f9569c2c",
    "achesimwriteonly-a59cae29",
];

#[test]
fn device_profiles_present_and_valid() {
    // The structure and all fourteen wizard-frozen
    // profiles are enrolled; each validates against the
    // structure through the tool surface. The
    // per-profile freeze table of record is
    // T5-RECORD.md. The catalogue carries exactly the
    // structure plus the fourteen instances of this
    // format.
    let mut store = shipped();
    let (entry, _doc) = store
        .get_document("device-profile-structure")
        .expect("device-profile structure reads");
    assert_eq!(entry.family, "haptics");
    let count = store
        .entries()
        .iter()
        .filter(|e| e.format == "ble-device-profile/1")
        .count();
    assert_eq!(count, 15, "structure plus fourteen instances");
    for id in DEVICE_PROFILE_IDS {
        let out = call(&mut store, "template_validate", json!({"id": id}))
            .unwrap_or_else(|e| panic!("{id} validates: {}", e.message));
        assert_eq!(out["valid"], json!(true), "{id}");
    }
}

#[test]
fn device_profile_unverified_channel_carried() {
    // The multi-channel profile whose rotate stop was
    // never verified enrols with that channel carried,
    // named, and unverified — not dropped, not offered
    // up as verified. (Whether it may bind is ache's
    // loader law, exercised on the ache side.)
    let (_entry, document) = shipped()
        .get_document("achesimmulti-87853284")
        .expect("multi profile reads");
    let channels = document["profile"]["channels"]
        .as_array()
        .expect("channels");
    assert_eq!(channels.len(), 2);
    let rotate = channels
        .iter()
        .find(|c| c["name"] == json!("rotate"))
        .expect("rotate channel carried");
    assert_eq!(rotate["stop"]["verified"], json!(false));
    let vibrate = channels
        .iter()
        .find(|c| c["name"] == json!("vibrate"))
        .expect("vibrate channel carried");
    assert_eq!(vibrate["stop"]["verified"], json!(true));
}

#[test]
fn device_profile_anchor_smuggled_refused() {
    // CONTROL (the anchor split): a concrete anchor
    // smuggled into the enrolled document — here inside
    // the profile's identity, the position the wizard
    // document carries it — refuses by name
    // (BDR-FIELD): the concrete anchor lives in ache's
    // binding, never in boudoir.
    let mut document = shipped_doc("achesimuart-5a47c423");
    let obj = document.as_object_mut().expect("object");
    obj.insert("id".into(), json!("gate-device-anchor"));
    obj["profile"]["identity"]["anchor"] = json!("C0:00:00:00:00:11");
    let (_dir, out) = enrol_into_scratch("device-anchor", document, "nsfw");
    let err = out.expect_err("smuggled anchor must be refused");
    assert_eq!(err.code, "BDR-FIELD", "got: {}", err.message);
    assert!(
        err.message.contains("`anchor`"),
        "refusal names the anchor: {}",
        err.message
    );
}

#[test]
fn device_profile_channel_law_refused() {
    // CONTROL: a channel range outside the loader's law
    // (unified_max 21, past the gate's Vibrate maximum
    // of 20) refuses by name (BDR-FIELD).
    let mut document = shipped_doc("achesimuart-5a47c423");
    let obj = document.as_object_mut().expect("object");
    obj.insert("id".into(), json!("gate-device-malformed"));
    obj["profile"]["profile_id"] = json!("gate-device-malformed");
    obj["profile"]["channels"][0]["unified_max"] = json!(21);
    let (_dir, out) = enrol_into_scratch("device-malformed", document, "nsfw");
    let err = out.expect_err("out-of-law channel must be refused");
    assert_eq!(err.code, "BDR-FIELD", "got: {}", err.message);
    assert!(
        err.message.contains("unified_max"),
        "refusal names the field: {}",
        err.message
    );
}

#[test]
fn device_profile_override_claim_refused() {
    // CONTROL: an ache override claim nested inside a
    // channel refuses by name (BDR-ACHE) — a device
    // profile states what a device does, never what
    // ache should allow.
    let mut document = shipped_doc("achesimuart-5a47c423");
    let obj = document.as_object_mut().expect("object");
    obj.insert("id".into(), json!("gate-device-override"));
    obj["profile"]["profile_id"] = json!("gate-device-override");
    obj["profile"]["channels"][0]["clamp_on_refusal"] = json!(true);
    let (_dir, out) = enrol_into_scratch("device-override", document, "nsfw");
    let err = out.expect_err("override claim must be refused");
    assert_eq!(err.code, "BDR-ACHE", "got: {}", err.message);
    assert!(
        err.message.contains("clamp_on_refusal"),
        "refusal names the key: {}",
        err.message
    );
}

#[test]
fn device_profile_tampered_read_refused() {
    // CONTROL: tamper one enrolled profile on disk; the
    // read refuses by name (BDR-FREEZE), never serving
    // the tampered bytes.
    let dir = temp_dir("device-badfreeze");
    copy_tree(Path::new("catalogue"), &dir);
    let target = dir.join("templates/achesimuart-5a47c423.json");
    let text = fs::read_to_string(&target).expect("read profile");
    let tampered = text.replacen("AcheSimUART", "AcheSimUARU", 1);
    assert_ne!(text, tampered, "the tamper must change the file");
    fs::write(&target, tampered).expect("write tampered");
    let store = Store::open(&dir).expect("store opens");
    let err = store
        .get_document("achesimuart-5a47c423")
        .expect_err("tampered freeze must be refused");
    assert_eq!(err.code, "BDR-FREEZE", "got: {}", err.message);
}

// ----------------------------------------------------------------
// The device-profile revision (generic-BLE tranche T6)
// ----------------------------------------------------------------

const DEVICE_PROFILE_V2_IDS: [&str; 6] = [
    "achesimcombinedstop-59640403",
    "achesimcombinedstop-67606e2a",
    "achesimmulti-1403e296",
    "achesimmulti-673e8556",
    "achesimmulti-aaf78f23",
    "achesimmulti-eced48fe",
];

#[test]
fn device_profiles_v2_present_and_valid() {
    // The revision's structure and all six A1
    // wizard-frozen profiles are enrolled under
    // `ble-device-profile/2`; each validates against
    // the revision's structure through the tool
    // surface. The first revision's fifteen
    // enrolments stand untouched (the T5 gate above
    // still counts them). The per-profile freeze
    // table of record is T6-RECORD.md.
    let mut store = shipped();
    let (entry, _doc) = store
        .get_document("device-profile-structure-2")
        .expect("device-profile structure-2 reads");
    assert_eq!(entry.family, "haptics");
    let count = store
        .entries()
        .iter()
        .filter(|e| e.format == "ble-device-profile/2")
        .count();
    assert_eq!(count, 7, "structure-2 plus six instances");
    for id in DEVICE_PROFILE_V2_IDS {
        let out = call(&mut store, "template_validate", json!({"id": id}))
            .unwrap_or_else(|e| panic!("{id} validates: {}", e.message));
        assert_eq!(out["valid"], json!(true), "{id}");
    }
}

#[test]
fn device_profile_v2_combined_stop_carried() {
    // The combined-stop profiles enrol with their
    // stop `via` blocks verbatim: the documented
    // combined stop (kind `combined`, the stop
    // characteristic, the stop bytes) recorded on
    // each channel the wizard verified through it.
    let (_entry, document) = shipped()
        .get_document("achesimcombinedstop-59640403")
        .expect("combined-stop profile reads");
    let channels = document["profile"]["channels"]
        .as_array()
        .expect("channels");
    assert_eq!(channels.len(), 2);
    for channel in channels {
        let via = &channel["stop"]["via"];
        assert_eq!(via["kind"], json!("combined"), "{}", channel["name"]);
        assert_eq!(
            via["char_uuid"],
            json!("0000a042-0000-1000-8000-00805f9b34fb"),
            "{}",
            channel["name"]
        );
        assert_eq!(via["bytes_hex"], json!("00"), "{}", channel["name"]);
        assert_eq!(channel["stop"]["verified"], json!(true));
    }
    // The sibling profile: vibrate verified through
    // the combined stop, rotate never verified by
    // any route — carried unverified and carrying no
    // `via` (a `via` rides only on a verified stop).
    let (_entry, document) = shipped()
        .get_document("achesimcombinedstop-67606e2a")
        .expect("combined-stop sibling reads");
    let channels = document["profile"]["channels"]
        .as_array()
        .expect("channels");
    let rotate = channels
        .iter()
        .find(|c| c["name"] == json!("rotate"))
        .expect("rotate channel carried");
    assert_eq!(rotate["stop"]["verified"], json!(false));
    assert!(
        rotate["stop"].get("via").is_none(),
        "an unverified stop carries no via"
    );
    let vibrate = channels
        .iter()
        .find(|c| c["name"] == json!("vibrate"))
        .expect("vibrate channel carried");
    assert_eq!(vibrate["stop"]["via"]["kind"], json!("combined"));
}

#[test]
fn device_profile_v2_derived_channel_carried() {
    // The derived-channel profile enrols with the
    // derivation visible in the frozen bytes: the
    // oscillate channel's `derived` block names its
    // base, centre, span and rate bounds verbatim,
    // and its stop is the base's verified stop. It
    // enrols as a derived channel — carried, never
    // laundered into a plain channel (ache's runtime
    // refuses it at execution by name; that gate
    // lives on the ache side).
    let (_entry, document) = shipped()
        .get_document("achesimmulti-eced48fe")
        .expect("derived-channel profile reads");
    let channels = document["profile"]["channels"]
        .as_array()
        .expect("channels");
    assert_eq!(channels.len(), 3);
    let oscillate = channels
        .iter()
        .find(|c| c["name"] == json!("oscillate"))
        .expect("oscillate channel carried");
    let derived = &oscillate["derived"];
    assert_eq!(derived["from_channel"], json!("vibrate"));
    assert_eq!(derived["centre"], json!(10));
    assert_eq!(derived["span"], json!(5));
    assert_eq!(derived["rate_bounds_ms"], json!([200, 1000]));
    assert_eq!(oscillate["stop"]["verified"], json!(true));
    let vibrate = channels
        .iter()
        .find(|c| c["name"] == json!("vibrate"))
        .expect("base channel carried");
    assert_eq!(vibrate["stop"]["verified"], json!(true));
    assert_eq!(oscillate["char_uuid"], vibrate["char_uuid"]);
}

#[test]
fn device_profile_v2_additive_over_v1() {
    // The revision is additive: a document the first
    // revision admitted enrols under the revision
    // whole — here the shipped UART profile,
    // re-pointed at the revision's envelope and
    // structure, enrols into a scratch catalogue.
    let mut document = shipped_doc("achesimuart-5a47c423");
    let obj = document.as_object_mut().expect("object");
    obj.insert("id".into(), json!("gate-device-v2-additive"));
    obj.insert("format".into(), json!("ble-device-profile/2"));
    obj.insert(
        "base_template".into(),
        json!({
            "format": "ble-device-profile/2",
            "id": "device-profile-structure-2",
            "sha256": "bb7f4f87503dfc52e66cf68922a8f7745c7569af685496dcd7d7648a84b0502e"
        }),
    );
    obj["profile"]["profile_id"] = json!("gate-device-v2-additive");
    let (_dir, out) = enrol_into_scratch("device-v2-additive", document, "nsfw");
    out.expect("a v1-admitted document enrols under the revision");
}

#[test]
fn device_profile_v2_anchor_smuggled_refused() {
    // CONTROL (the anchor split, under the revision):
    // a concrete anchor smuggled into a revision
    // profile refuses by name (BDR-FIELD), exactly as
    // under the first revision.
    let mut document = shipped_doc("achesimcombinedstop-59640403");
    let obj = document.as_object_mut().expect("object");
    obj.insert("id".into(), json!("gate-device-v2-anchor"));
    obj["profile"]["profile_id"] = json!("gate-device-v2-anchor");
    obj["profile"]["identity"]["anchor"] = json!("C0:00:00:00:00:43");
    let (_dir, out) = enrol_into_scratch("device-v2-anchor", document, "nsfw");
    let err = out.expect_err("smuggled anchor must be refused");
    assert_eq!(err.code, "BDR-FIELD", "got: {}", err.message);
    assert!(
        err.message.contains("`anchor`"),
        "refusal names the anchor: {}",
        err.message
    );
}

#[test]
fn device_profile_v2_via_law_refused() {
    // CONTROL: a `via` on an unverified stop refuses
    // by name (BDR-FIELD) — the wizard records a
    // combined stop only where it exercised and
    // verified the halt. The sibling profile's
    // rotate channel is the unverified carrier.
    let mut document = shipped_doc("achesimcombinedstop-67606e2a");
    let obj = document.as_object_mut().expect("object");
    obj.insert("id".into(), json!("gate-device-v2-via-unverified"));
    obj["profile"]["profile_id"] = json!("gate-device-v2-via-unverified");
    let channels = obj["profile"]["channels"]
        .as_array_mut()
        .expect("channels");
    let rotate = channels
        .iter_mut()
        .find(|c| c["name"] == json!("rotate"))
        .expect("rotate channel");
    rotate["stop"]["via"] = json!({
        "bytes_hex": "00",
        "char_uuid": "0000a042-0000-1000-8000-00805f9b34fb",
        "kind": "combined"
    });
    let (_dir, out) = enrol_into_scratch("device-v2-via-unverified", document, "nsfw");
    let err = out.expect_err("via on an unverified stop must be refused");
    assert_eq!(err.code, "BDR-FIELD", "got: {}", err.message);
    assert!(
        err.message.contains("via"),
        "refusal names the via: {}",
        err.message
    );

    // CONTROL: a `via` kind the wizard never produces
    // refuses by name (BDR-FIELD).
    let mut document = shipped_doc("achesimcombinedstop-59640403");
    let obj = document.as_object_mut().expect("object");
    obj.insert("id".into(), json!("gate-device-v2-via-kind"));
    obj["profile"]["profile_id"] = json!("gate-device-v2-via-kind");
    obj["profile"]["channels"][0]["stop"]["via"]["kind"] = json!("dedicated");
    let (_dir, out) = enrol_into_scratch("device-v2-via-kind", document, "nsfw");
    let err = out.expect_err("unknown via kind must be refused");
    assert_eq!(err.code, "BDR-FIELD", "got: {}", err.message);
    assert!(
        err.message.contains("via kind"),
        "refusal names the kind: {}",
        err.message
    );

    // CONTROL: a `via` naming the channel's own
    // characteristic refuses by name (BDR-FIELD) — a
    // combined stop is exercised on another
    // characteristic.
    let mut document = shipped_doc("achesimcombinedstop-59640403");
    let obj = document.as_object_mut().expect("object");
    obj.insert("id".into(), json!("gate-device-v2-via-own"));
    obj["profile"]["profile_id"] = json!("gate-device-v2-via-own");
    obj["profile"]["channels"][0]["stop"]["via"]["char_uuid"] =
        json!("0000a024-0000-1000-8000-00805f9b34fb");
    let (_dir, out) = enrol_into_scratch("device-v2-via-own", document, "nsfw");
    let err = out.expect_err("via naming the own characteristic must be refused");
    assert_eq!(err.code, "BDR-FIELD", "got: {}", err.message);
    assert!(
        err.message.contains("own characteristic"),
        "refusal names the fault: {}",
        err.message
    );
}

#[test]
fn device_profile_v2_step_law_refused() {
    // CONTROL: a combined-stop step whose recorded
    // stop characteristic disagrees with the channel's
    // recorded combined stop refuses by name
    // (BDR-FIELD) — the step is the evidence the
    // `via` rests on, and the two may not disagree.
    let mut document = shipped_doc("achesimcombinedstop-59640403");
    let obj = document.as_object_mut().expect("object");
    obj.insert("id".into(), json!("gate-device-v2-step-stop-char"));
    obj["profile"]["profile_id"] = json!("gate-device-v2-step-stop-char");
    let steps = obj["profile"]["enrolment"]["steps"]
        .as_array_mut()
        .expect("steps");
    let step = steps
        .iter_mut()
        .find(|s| {
            s["phase"] == json!("combined_stop") && s["channel"] == json!("vibrate")
        })
        .expect("vibrate combined-stop step");
    step["stop_char_uuid"] = json!("0000a024-0000-1000-8000-00805f9b34fb");
    let (_dir, out) = enrol_into_scratch("device-v2-step-stop-char", document, "nsfw");
    let err = out.expect_err("disagreeing step evidence must be refused");
    assert_eq!(err.code, "BDR-FIELD", "got: {}", err.message);
    assert!(
        err.message.contains("stop_char_uuid"),
        "refusal names the field: {}",
        err.message
    );

    // CONTROL: a combined-stop step naming a channel
    // the profile does not carry refuses by name
    // (BDR-FIELD).
    let mut document = shipped_doc("achesimcombinedstop-59640403");
    let obj = document.as_object_mut().expect("object");
    obj.insert("id".into(), json!("gate-device-v2-step-channel"));
    obj["profile"]["profile_id"] = json!("gate-device-v2-step-channel");
    let steps = obj["profile"]["enrolment"]["steps"]
        .as_array_mut()
        .expect("steps");
    let step = steps
        .iter_mut()
        .find(|s| s["phase"] == json!("combined_stop"))
        .expect("a combined-stop step");
    step["channel"] = json!("nope");
    let (_dir, out) = enrol_into_scratch("device-v2-step-channel", document, "nsfw");
    let err = out.expect_err("step naming an unknown channel must be refused");
    assert_eq!(err.code, "BDR-FIELD", "got: {}", err.message);
    assert!(
        err.message.contains("not a channel of this profile"),
        "refusal names the fault: {}",
        err.message
    );
}

#[test]
fn device_profile_v2_derived_law_refused() {
    // CONTROL: a derivation over a base whose stop is
    // not verified refuses by name (BDR-FIELD) — the
    // wizard's derived_channel_refused_stop_unverified
    // restated. Flipping the base's verified flag is
    // the whole tamper; the base alone would enrol
    // carried-unverified, the derivation may not.
    let mut document = shipped_doc("achesimmulti-eced48fe");
    let obj = document.as_object_mut().expect("object");
    obj.insert("id".into(), json!("gate-device-v2-derived-base"));
    obj["profile"]["profile_id"] = json!("gate-device-v2-derived-base");
    let channels = obj["profile"]["channels"]
        .as_array_mut()
        .expect("channels");
    let vibrate = channels
        .iter_mut()
        .find(|c| c["name"] == json!("vibrate"))
        .expect("base channel");
    vibrate["stop"]["verified"] = json!(false);
    let (_dir, out) = enrol_into_scratch("device-v2-derived-base", document, "nsfw");
    let err = out.expect_err("derivation over an unverified base must be refused");
    assert_eq!(err.code, "BDR-FIELD", "got: {}", err.message);
    assert!(
        err.message.contains("derived_channel_refused_stop_unverified"),
        "refusal names the wizard's refusal: {}",
        err.message
    );

    // CONTROL: derivation parameters leaving the
    // base's unified range refuse by name (BDR-FIELD)
    // — centre 18 ± span 5 leaves 0..=20.
    let mut document = shipped_doc("achesimmulti-eced48fe");
    let obj = document.as_object_mut().expect("object");
    obj.insert("id".into(), json!("gate-device-v2-derived-range"));
    obj["profile"]["profile_id"] = json!("gate-device-v2-derived-range");
    obj["profile"]["channels"][2]["derived"]["centre"] = json!(18);
    let (_dir, out) = enrol_into_scratch("device-v2-derived-range", document, "nsfw");
    let err = out.expect_err("out-of-range derivation must be refused");
    assert_eq!(err.code, "BDR-FIELD", "got: {}", err.message);
    assert!(
        err.message.contains("derived_channel_refused_parameters_out_of_range"),
        "refusal names the wizard's refusal: {}",
        err.message
    );

    // CONTROL: a derivation naming a base the profile
    // does not carry refuses by name (BDR-FIELD).
    let mut document = shipped_doc("achesimmulti-eced48fe");
    let obj = document.as_object_mut().expect("object");
    obj.insert("id".into(), json!("gate-device-v2-derived-missing"));
    obj["profile"]["profile_id"] = json!("gate-device-v2-derived-missing");
    obj["profile"]["channels"][2]["derived"]["from_channel"] = json!("nope");
    let (_dir, out) = enrol_into_scratch("device-v2-derived-missing", document, "nsfw");
    let err = out.expect_err("derivation over a missing base must be refused");
    assert_eq!(err.code, "BDR-FIELD", "got: {}", err.message);
    assert!(
        err.message.contains("not a channel of this profile"),
        "refusal names the fault: {}",
        err.message
    );

    // CONTROL: a derived channel pointing at a
    // different characteristic than its base's
    // refuses by name (BDR-FIELD) — the derivation
    // drives the base's own characteristic.
    let mut document = shipped_doc("achesimmulti-eced48fe");
    let obj = document.as_object_mut().expect("object");
    obj.insert("id".into(), json!("gate-device-v2-derived-char"));
    obj["profile"]["profile_id"] = json!("gate-device-v2-derived-char");
    obj["profile"]["channels"][2]["char_uuid"] =
        json!("0000a024-0000-1000-8000-00805f9b34fb");
    let (_dir, out) = enrol_into_scratch("device-v2-derived-char", document, "nsfw");
    let err = out.expect_err("derived channel off the base characteristic must be refused");
    assert_eq!(err.code, "BDR-FIELD", "got: {}", err.message);
    assert!(
        err.message.contains("char_uuid"),
        "refusal names the field: {}",
        err.message
    );
}

#[test]
fn device_profile_v2_tampered_read_refused() {
    // CONTROL: tamper one enrolled revision profile
    // on disk; the read refuses by name (BDR-FREEZE),
    // never serving the tampered bytes.
    let dir = temp_dir("device-v2-badfreeze");
    copy_tree(Path::new("catalogue"), &dir);
    let target = dir.join("templates/achesimcombinedstop-59640403.json");
    let text = fs::read_to_string(&target).expect("read profile");
    let tampered = text.replacen("AcheSim", "AcheSin", 1);
    assert_ne!(text, tampered, "the tamper must change the file");
    fs::write(&target, tampered).expect("write tampered");
    let store = Store::open(&dir).expect("store opens");
    let err = store
        .get_document("achesimcombinedstop-59640403")
        .expect_err("tampered freeze must be refused");
    assert_eq!(err.code, "BDR-FREEZE", "got: {}", err.message);
}

#[test]
fn catalogue_list_index_default_and_full_mode() {
    // S2 (CCR study, 2026-12-08): the default view is the
    // compact index; `mode: "full"` is the historical
    // summary listing; an index id resolves through
    // catalogue_get with matching identity (negative
    // control); an unknown mode is a params refusal.
    let mut store = shipped();
    let index = call(&mut store, "catalogue_list", json!({})).expect("index list");
    assert_eq!(index["mode"], json!("index"));
    assert_eq!(index["count"], json!(321)); // 321 total: 316 + 5 character-construction (reconciliation landing, 2026-12-24)
    let entries = index["entries"].as_array().expect("index entries");
    assert_eq!(entries.len(), 321); // 321 total: 316 + 5 character-construction (reconciliation landing, 2026-12-24)
    for e in entries {
        for key in ["id", "family", "format", "content_label", "status"] {
            assert!(e.get(key).is_some(), "index entry missing {key}: {e}");
        }
        for key in ["sha256", "provenance", "pending_source"] {
            assert!(e.get(key).is_none(), "index entry carries {key}: {e}");
        }
    }
    let full = call(&mut store, "catalogue_list", json!({"mode": "full"})).expect("full list");
    assert!(full.get("mode").is_none(), "full view carries no mode key");
    assert_eq!(full["count"], json!(321)); // 321 total: 316 + 5 character-construction (reconciliation landing, 2026-12-24)
    let full_entries = full["entries"].as_array().expect("full entries");
    for e in full_entries {
        assert!(e.get("sha256").is_some(), "full entry missing sha256: {e}");
        assert!(
            e.get("provenance").is_some(),
            "full entry missing provenance: {e}"
        );
    }
    // Negative control: an id taken from the index resolves
    // via catalogue_get with the same identity.
    let probe_id = entries[0]["id"].as_str().expect("index id").to_string();
    let probe_family = entries[0]["family"].clone();
    let got = call(&mut store, "catalogue_get", json!({"id": probe_id})).expect("get");
    assert_eq!(got["id"], json!(probe_id));
    assert_eq!(got["family"], probe_family);
    // Unknown mode refuses as a params failure.
    let err = call(&mut store, "catalogue_list", json!({"mode": "everything"}))
        .expect_err("unknown mode must be refused");
    assert_eq!(err.code, "BDR-PARAMS", "got: {}", err.message);
}
