//! The CLI face's gate battery: `boudoir-replace` driven
//! as a subprocess against scratch copies of the shipped
//! catalogue. The controls mirror the store's governance
//! law through the CLI face: replacement governs an
//! enrolled cell only, keeps the cell's identity, lands
//! the whole named set or none of it, and leaves a backup
//! a rollback can be proven against.
//!
//! Every run here replaces into a scratch copy only; the
//! shipped catalogue is read, never written.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use serde_json::{Value, json};

use boudoir::catalogue::Store;
use boudoir::native::freeze_of;

const BIN: &str = env!("CARGO_BIN_EXE_boudoir-replace");

fn temp_dir(name: &str) -> PathBuf {
    let dir =
        std::env::temp_dir().join(format!("boudoir-replace-cli-{}-{name}", std::process::id()));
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
        "source_workflow": "replace CLI gate battery (setup enrolment)",
        "record": "tests/replace_cli.rs",
        "date": "2026-12-30"
    })
}

fn replace_provenance() -> Value {
    json!({
        "source_workflow": "replace CLI gate battery",
        "record": "tests/replace_cli.rs",
        "date": "2026-12-30"
    })
}

fn fixture_v1() -> Value {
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

fn fixture_v2() -> Value {
    let mut doc = fixture_v1();
    doc["relations"][0]["detail"] = json!("revised");
    doc
}

/// A valid `link-record/1` document naming the fixture's
/// id: same id, wrong family — the identity-drift control.
fn link_record_with_fixture_id() -> Value {
    json!({
        "format": "link-record/1",
        "id": "cli-gate-expression",
        "version": 1,
        "provenance": good_provenance(),
        "title": "drift fixture",
        "kind": "downstream-reference",
        "namespace": null,
        "repository": null,
        "role": "drift fixture role",
        "tool_groups": ["wannier cell", "scaffold tree"],
        "directions": ["referenced by catalogue"],
        "bloch_note": "drift fixture note",
        "version_source": "drift fixture"
    })
}

/// A scratch seat: a copy of the shipped catalogue with
/// the fixture document enrolled through the store, plus
/// the replacement provenance file and the backup path
/// the CLI will be told to use.
struct Seat {
    dir: PathBuf,
    catalogue: PathBuf,
    provenance: PathBuf,
    backup: PathBuf,
}

fn seat(name: &str) -> Seat {
    let dir = temp_dir(name);
    let catalogue = dir.join("catalogue");
    copy_tree(Path::new("catalogue"), &catalogue);
    let mut store = Store::open(&catalogue).expect("scratch opens");
    store
        .enrol(&fixture_v1(), "sfw", &good_provenance())
        .expect("fixture enrols");
    drop(store);
    let provenance = dir.join("replace-provenance.json");
    fs::write(
        &provenance,
        serde_json::to_string(&replace_provenance()).expect("serialize provenance"),
    )
    .expect("write provenance");
    let backup = dir.join("backup");
    Seat {
        dir,
        catalogue,
        provenance,
        backup,
    }
}

fn write_doc(seat: &Seat, name: &str, doc: &Value) -> PathBuf {
    let path = seat.dir.join(name);
    fs::write(
        &path,
        serde_json::to_string(doc).expect("serialize document"),
    )
    .expect("write document");
    path
}

fn run_replace(seat: &Seat, docs: &[&PathBuf]) -> Output {
    let mut cmd = Command::new(BIN);
    cmd.arg("--catalogue")
        .arg(&seat.catalogue)
        .arg("--backup-dir")
        .arg(&seat.backup)
        .arg("--provenance")
        .arg(&seat.provenance);
    for doc in docs {
        cmd.arg("--document").arg(doc);
    }
    cmd.output().expect("run boudoir-replace")
}

fn stderr_of(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

fn stdout_of(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

fn manifest_bytes(seat: &Seat) -> Vec<u8> {
    fs::read(seat.catalogue.join("catalogue.json")).expect("read manifest")
}

#[test]
fn cli_replaces_enrolled_document_and_verifies_readback() {
    let seat = seat("happy");
    let v2 = fixture_v2();
    let doc_path = write_doc(&seat, "v2.json", &v2);
    let template_path = seat.catalogue.join("templates/cli-gate-expression.json");
    let file_before = fs::read(&template_path).expect("standing file");
    let entries_before = Store::open(&seat.catalogue)
        .expect("open before")
        .entries()
        .len();

    let output = run_replace(&seat, &[&doc_path]);
    assert!(
        output.status.success(),
        "replace failed: {}",
        stderr_of(&output)
    );
    let stdout = stdout_of(&output);
    assert!(
        stdout.contains(&format!(
            "\"previous_freeze\":\"{}\"",
            freeze_of(&fixture_v1())
        )),
        "stdout names the previous freeze: {stdout}"
    );
    assert!(
        stdout.contains(&format!("\"freeze\":\"{}\"", freeze_of(&v2))),
        "stdout names the new freeze: {stdout}"
    );

    // The backup holds the pre-run manifest and the
    // standing document, byte for byte.
    assert_eq!(
        fs::read(seat.backup.join("cli-gate-expression.json")).expect("backup document"),
        file_before
    );
    assert!(seat.backup.join("catalogue.json").exists());

    // Readback through the store: the new document, its
    // freeze recorded, the replacement act's provenance
    // on the entry, and the cell's identity unmoved.
    let store = Store::open(&seat.catalogue).expect("open after");
    assert_eq!(store.entries().len(), entries_before);
    let (entry, document) = store
        .get_document("cli-gate-expression")
        .expect("freeze-verified readback");
    assert_eq!(document, v2);
    assert_eq!(entry.sha256.as_deref(), Some(freeze_of(&v2).as_str()));
    assert_eq!(entry.provenance, replace_provenance());
    assert_eq!(entry.family, "expression");
    assert_eq!(entry.format, "expression-template/1");
    assert_eq!(entry.content_label, "sfw");
    assert_eq!(
        entry.path.as_deref(),
        Some("templates/cli-gate-expression.json")
    );
    assert_eq!(store.validate_all()["ok"], json!(true));
}

#[test]
fn cli_replace_missing_id_refuses_before_any_write() {
    let seat = seat("missing");
    let mut absent = fixture_v2();
    absent["id"] = json!("cli-gate-absent");
    let doc_path = write_doc(&seat, "absent.json", &absent);
    let manifest_before = manifest_bytes(&seat);

    let output = run_replace(&seat, &[&doc_path]);
    assert_eq!(output.status.code(), Some(1));
    assert!(
        stderr_of(&output).contains("BDR-NOTFOUND"),
        "refusal names BDR-NOTFOUND: {}",
        stderr_of(&output)
    );
    assert_eq!(manifest_bytes(&seat), manifest_before);
    assert!(
        !seat.backup.exists(),
        "a preflight refusal precedes the backup"
    );
}

#[test]
fn cli_replace_identical_document_is_a_no_op() {
    let seat = seat("noop");
    let doc_path = write_doc(&seat, "v1.json", &fixture_v1());
    let manifest_before = manifest_bytes(&seat);

    let output = run_replace(&seat, &[&doc_path]);
    assert!(
        output.status.success(),
        "no-op replace failed: {}",
        stderr_of(&output)
    );
    assert!(
        stdout_of(&output).contains("\"no_op\":true"),
        "stdout reports the no-op: {}",
        stdout_of(&output)
    );
    assert_eq!(manifest_bytes(&seat), manifest_before);
}

#[test]
fn cli_replace_family_drift_refuses() {
    let seat = seat("drift");
    let doc_path = write_doc(&seat, "drift.json", &link_record_with_fixture_id());
    let manifest_before = manifest_bytes(&seat);

    let output = run_replace(&seat, &[&doc_path]);
    assert_eq!(output.status.code(), Some(1));
    assert!(
        stderr_of(&output).contains("may not change a cell's identity"),
        "refusal names the identity law: {}",
        stderr_of(&output)
    );
    assert_eq!(manifest_bytes(&seat), manifest_before);
}

#[test]
fn cli_replace_without_catalogue_refuses() {
    let output = Command::new(BIN)
        .arg("--backup-dir")
        .arg("/tmp/boudoir-replace-cli-unused-backup")
        .arg("--provenance")
        .arg("/tmp/boudoir-replace-cli-unused-prov.json")
        .arg("--document")
        .arg("/tmp/boudoir-replace-cli-unused-doc.json")
        .output()
        .expect("run boudoir-replace");
    assert_eq!(output.status.code(), Some(2));
    assert!(
        stderr_of(&output).contains("--catalogue"),
        "refusal names the missing argument: {}",
        stderr_of(&output)
    );
}

#[test]
fn tampered_replaced_document_refuses_reads() {
    let seat = seat("tamper");
    let doc_path = write_doc(&seat, "v2.json", &fixture_v2());
    let output = run_replace(&seat, &[&doc_path]);
    assert!(
        output.status.success(),
        "replace failed: {}",
        stderr_of(&output)
    );

    // One appended byte corrupts the document; the
    // store's freeze-verified read refuses by name.
    let template_path = seat.catalogue.join("templates/cli-gate-expression.json");
    let mut bytes = fs::read(&template_path).expect("replaced file");
    bytes.push(b'x');
    fs::write(&template_path, bytes).expect("tamper");

    let store = Store::open(&seat.catalogue).expect("open after tamper");
    let err = store
        .get_document("cli-gate-expression")
        .expect_err("tampered document refuses");
    assert_eq!(err.code, "BDR-FREEZE");
}
