//! The CLI face's gate battery: `boudoir-enrol` driven
//! as a subprocess against scratch copies of the shipped
//! catalogue. The controls mirror the MCP face's planted
//! refusals — the same enrolment law must refuse by the
//! same names through the CLI — plus the face's own
//! contract: no catalogue argument, no enrolment, and
//! never a default target.
//!
//! Every run here enrols into a scratch copy only; the
//! shipped catalogue is read, never written.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use serde_json::{Value, json};

use boudoir::catalogue::Store;

const BIN: &str = env!("CARGO_BIN_EXE_boudoir-enrol");

fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("boudoir-enrol-cli-{}-{name}", std::process::id()));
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

fn good_provenance() -> Value {
    json!({
        "source_workflow": "enrol CLI gate battery",
        "record": "~/workspace/skill-card-audit-20261201/buildout/F21.md",
        "date": "2026-12-01"
    })
}

fn fixture_document() -> Value {
    json!({
        "format": "expression-template/1",
        "id": "cli-gate-expression",
        "version": 1,
        "provenance": good_provenance(),
        "panel": "Fac_",
        "relations": [{
            "key": "Fac_X", "kind": "linear",
            "terms": [{"key": "Aa", "coefficient": 0.5}],
            "detail": "d", "evidence": "e", "flags": []
        }]
    })
}

/// A scratch seat: a copy of the shipped catalogue plus
/// the document and provenance files the CLI reads.
struct Seat {
    dir: PathBuf,
    catalogue: PathBuf,
    document: PathBuf,
    provenance: PathBuf,
}

fn seat(name: &str) -> Seat {
    let dir = temp_dir(name);
    let catalogue = dir.join("catalogue");
    copy_tree(Path::new("catalogue"), &catalogue);
    let document = dir.join("document.json");
    fs::write(
        &document,
        serde_json::to_string(&fixture_document()).expect("serialize document"),
    )
    .expect("write document");
    let provenance = dir.join("provenance.json");
    fs::write(
        &provenance,
        serde_json::to_string(&good_provenance()).expect("serialize provenance"),
    )
    .expect("write provenance");
    Seat {
        dir,
        catalogue,
        document,
        provenance,
    }
}

fn run_enrol(seat: &Seat, label: &str) -> Output {
    Command::new(BIN)
        .arg("--catalogue")
        .arg(&seat.catalogue)
        .arg("--document")
        .arg(&seat.document)
        .arg("--content-label")
        .arg(label)
        .arg("--provenance")
        .arg(&seat.provenance)
        .output()
        .expect("run boudoir-enrol")
}

fn stderr_of(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

#[test]
fn cli_enrols_into_scratch_catalogue_with_freeze_verified_readback() {
    let seat = seat("happy");
    let before = Store::open(&seat.catalogue).expect("scratch opens");
    let count_before = before.entries().len();
    drop(before);

    let output = run_enrol(&seat, "nsfw");
    assert!(
        output.status.success(),
        "enrol failed: {}",
        stderr_of(&output)
    );
    let outcome: Value =
        serde_json::from_slice(&output.stdout).expect("stdout is the verb's result object");
    assert_eq!(outcome["id"], json!("cli-gate-expression"));
    assert_eq!(outcome["status"], json!("enrolled"));
    assert_eq!(outcome["fulfilled_pending"], json!(false));
    let freeze = outcome["freeze_sha256"].as_str().expect("freeze named");

    // Census +1, and the entry reads back freeze-verified
    // through the store (a tampered or mis-frozen write
    // would refuse BDR-FREEZE here).
    let store = Store::open(&seat.catalogue).expect("scratch reopens");
    assert_eq!(store.entries().len(), count_before + 1);
    let (entry, document) = store
        .get_document("cli-gate-expression")
        .expect("freeze-verified read-back");
    assert_eq!(entry.sha256.as_deref(), Some(freeze));
    assert_eq!(document["id"], json!("cli-gate-expression"));
    let census = store.validate_all();
    assert_eq!(census["checked"], json!(count_before + 1));
    assert_eq!(census["failures"], json!([]));

    let _ = fs::remove_dir_all(&seat.dir);
}

#[test]
fn cli_duplicate_enrolment_refused_bdr_duplicate() {
    let seat = seat("duplicate");
    let first = run_enrol(&seat, "nsfw");
    assert!(first.status.success(), "first enrol: {}", stderr_of(&first));
    let second = run_enrol(&seat, "nsfw");
    assert!(!second.status.success(), "duplicate enrolment must fail");
    assert!(
        stderr_of(&second).contains("BDR-DUPLICATE"),
        "refusal names BDR-DUPLICATE, got: {}",
        stderr_of(&second)
    );
    let _ = fs::remove_dir_all(&seat.dir);
}

#[test]
fn cli_missing_catalogue_argument_refused_by_name() {
    // No --catalogue: the face refuses by name and never
    // falls back to a resolved or live catalogue.
    let output = Command::new(BIN)
        .arg("--document")
        .arg("/tmp/never-read.json")
        .arg("--content-label")
        .arg("nsfw")
        .arg("--provenance")
        .arg("/tmp/never-read.json")
        .output()
        .expect("run boudoir-enrol");
    assert_eq!(output.status.code(), Some(2));
    let stderr = stderr_of(&output);
    assert!(
        stderr.contains("--catalogue") && stderr.contains("required"),
        "refusal names the missing argument, got: {stderr}"
    );
}

#[test]
fn cli_wrong_label_refused_bdr_label() {
    // The BDR-LABEL posture the MCP face enforces (V3's
    // planted control) holds identically through the CLI:
    // a label outside boudoir's closed set (`nsfw` |
    // `nsfw-pure` | `sfw`) refuses.
    let seat = seat("label");
    let output = run_enrol(&seat, "bogus");
    assert!(!output.status.success(), "wrong-label enrolment must fail");
    assert!(
        stderr_of(&output).contains("BDR-LABEL"),
        "refusal names BDR-LABEL, got: {}",
        stderr_of(&output)
    );
    let _ = fs::remove_dir_all(&seat.dir);
}

#[test]
fn cli_sfw_label_enrols() {
    // The label set gained `sfw` by Owner ruling
    // (2026-12-02); the CLI face enrols under it and the
    // entry carries the `sfw` label.
    let seat = seat("sfw");
    let output = run_enrol(&seat, "sfw");
    assert!(
        output.status.success(),
        "sfw enrolment must succeed: {}",
        stderr_of(&output)
    );
    let outcome: Value =
        serde_json::from_slice(&output.stdout).expect("stdout is the verb's result object");
    assert_eq!(outcome["id"], json!("cli-gate-expression"));
    let store = Store::open(&seat.catalogue).expect("scratch reopens");
    let entry = store
        .entries()
        .iter()
        .find(|e| e.id == "cli-gate-expression")
        .expect("entry recorded");
    assert_eq!(entry.content_label, "sfw");
    let _ = fs::remove_dir_all(&seat.dir);
}

#[test]
fn cli_parses_the_document_exactly_ulp_control() {
    // Planted control (verifier clause): the token
    // `0.36800000000000005` is the case canonical.rs
    // measured serde_json's float parser landing one ulp
    // off. A CLI that read the document through serde_json
    // would enrol it under the wrong freeze; this face
    // reads through canonical::parse_exact, so the freeze
    // must be the exact-parse freeze.
    //
    // Re-pointed 2026-12-02 (garment-build crate landing):
    // the control originally proved the hazard live in this
    // build by asserting the two freezes DIFFER. The homed
    // garment-build crate requires serde_json's
    // float_roundtrip feature (its dialect-B verification
    // re-parses through serde_json, and the garment corpus
    // carries this very token), and cargo unifies that
    // feature across this build graph — so serde_json's
    // parser is now correctly rounded here too, the two
    // freezes agree, and the hazard premise is void BY THE
    // GRAPH, not by the face moving. The assertion below
    // now pins that graph fact (a future feature change
    // trips it loudly in either direction), and the
    // control's teeth are unchanged: the enrolment
    // read-back at the end of this test must carry the
    // exact-parse freeze.
    let document_text = r#"{
        "format": "expression-template/1",
        "id": "cli-gate-ulp",
        "version": 1,
        "provenance": {
            "source_workflow": "enrol CLI gate battery",
            "record": "~/workspace/skill-card-audit-20261201/buildout/F21.md",
            "date": "2026-12-01"
        },
        "panel": "Fac_",
        "relations": [{
            "key": "Fac_X", "kind": "linear",
            "terms": [{"key": "Aa", "coefficient": 0.36800000000000005}],
            "detail": "d", "evidence": "e", "flags": []
        }]
    }"#;
    let exact = boudoir::canonical::parse_exact(document_text).expect("exact parse");
    let exact_freeze = boudoir::canonical::freeze_hex(&exact);
    let serde_value: Value = serde_json::from_str(document_text).expect("serde parse");
    let serde_freeze = boudoir::canonical::freeze_hex(&serde_value);
    assert_eq!(
        exact_freeze, serde_freeze,
        "graph fact changed: serde_json no longer parses the ulp token \
         exactly in this build (float_roundtrip left the graph?) — the \
         control's premise needs re-derivation, see the note above"
    );

    let dir = temp_dir("ulp");
    let catalogue = dir.join("catalogue");
    copy_tree(Path::new("catalogue"), &catalogue);
    let document = dir.join("document.json");
    fs::write(&document, document_text).expect("write document");
    let provenance = dir.join("provenance.json");
    fs::write(
        &provenance,
        serde_json::to_string(&good_provenance()).expect("serialize provenance"),
    )
    .expect("write provenance");
    let output = Command::new(BIN)
        .arg("--catalogue")
        .arg(&catalogue)
        .arg("--document")
        .arg(&document)
        .arg("--content-label")
        .arg("nsfw")
        .arg("--provenance")
        .arg(&provenance)
        .output()
        .expect("run boudoir-enrol");
    assert!(
        output.status.success(),
        "enrol failed: {}",
        stderr_of(&output)
    );
    let outcome: Value = serde_json::from_slice(&output.stdout).expect("result object");
    assert_eq!(
        outcome["freeze_sha256"],
        json!(exact_freeze),
        "CLI freeze must be the exact-parse freeze"
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn cli_help_names_the_surface() {
    let output = Command::new(BIN)
        .arg("--help")
        .output()
        .expect("run boudoir-enrol --help");
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
    for named in [
        "--catalogue",
        "--document",
        "--content-label",
        "--provenance",
    ] {
        assert!(stdout.contains(named), "help names {named}");
    }
    assert!(
        stdout.contains("no default"),
        "help states the no-default-catalogue posture"
    );
}
