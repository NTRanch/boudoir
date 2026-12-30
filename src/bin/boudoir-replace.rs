//! boudoir-replace — the CLI face for governed
//! replacement of enrolled template documents
//! (`Store::replace`).
//!
//! Enrolment is additive only by design: an enrolled id
//! refuses re-enrolment as a duplicate (`BDR-DUPLICATE`),
//! never an overwrite. Where an enrolled cell's content
//! must move — a regenerated template whose spec changed
//! upstream — the move is this face's governed act, held
//! to the same safety shape as the store's own
//! transactions:
//!
//! - R1: the catalogue is named by argument; there is
//!   no default target, so this face can never write to
//!   the live catalogue by accident.
//! - R2: preflight — the whole-catalogue census must
//!   pass untouched, and every named document must
//!   validate, name an enrolled entry, and keep that
//!   entry's family and format. Any refusal happens
//!   before any write.
//! - R3: backup — before the first write, a full
//!   regular copy of the manifest and every named
//!   cell's standing document is written to
//!   `--backup-dir` (an existing non-empty backup
//!   directory refuses; a backup is written once, never
//!   merged).
//! - R4: replace — each document goes through
//!   `Store::replace`, the store's own transaction
//!   (snapshot, canonical write, manifest rewrite,
//!   whole-catalogue census, rollback on failure). A
//!   document already freezing to its recorded freeze
//!   is a no-op.
//! - R5: set rollback — a failure partway through the
//!   set restores the manifest and every named document
//!   from the backup, so the run lands the whole named
//!   set or none of it; the restored catalogue is
//!   re-opened and its census reported before this
//!   face exits.
//!
//! Documents are parsed with
//! `boudoir::canonical::parse_exact` — the store's own
//! document parser — for the reason `boudoir-enrol`
//! states: freeze identity is only meaningful over
//! correctly-rounded values.
//!
//! Usage: `boudoir-replace --catalogue <dir>
//! --backup-dir <dir> --provenance <file.json>
//! --document <file.json> [--document <file.json> ...]`.
//!
//! Exit codes: 0 replaced (or no-op) and verified; 1 a
//! domain refusal (`BDR-*`, before any write); 2 a
//! usage, read, or catalogue-open failure; 4 a failure
//! after the first write — the set was rolled back from
//! the backup.

#![forbid(unsafe_code)]

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use serde_json::{Value, json};

use boudoir::catalogue::{Store, validate_family_document};
use boudoir::native::freeze_of;

const USAGE: &str = "\
boudoir-replace — replace enrolled template documents in a boudoir catalogue

USAGE:
    boudoir-replace --catalogue <dir> --backup-dir <dir> \\
        --provenance <file.json> --document <file.json> \\
        [--document <file.json> ...]

ARGUMENTS:
    --catalogue <dir>        Catalogue directory to replace in.
                             REQUIRED — this face has no default
                             catalogue target and never writes to
                             the live catalogue implicitly.
    --backup-dir <dir>       Directory the pre-replacement backup
                             is written to (the manifest plus each
                             named cell's standing document, as
                             regular copies). REQUIRED; an existing
                             non-empty directory refuses.
    --provenance <file.json> Manifest-grade provenance object for
                             the replacement act (source_workflow,
                             record, date); recorded on each
                             replaced entry.
    --document <file.json>   A replacement template document.
                             Repeatable; every document names one
                             enrolled cell, and the run lands the
                             whole named set or none of it.

The replacement itself is the store's own: each document is
validated under its family's law, must name an enrolled entry
whose family and format it keeps, and is written through the
store's snapshot / census / rollback transaction. This face
preflights the whole set (census clean, every cell named and
eligible, backup written) before the first write, and restores
from the backup if anything fails partway. On success one JSON
line per document is printed, then a summary line.

Exit codes: 0 replaced (or no-op) and verified; 1 a domain
refusal (BDR-*), before any write; 2 a usage, read, or
catalogue-open failure; 4 a failure after the first write —
the set was rolled back from the backup.
";

#[derive(Default)]
struct Args {
    catalogue: Option<String>,
    backup_dir: Option<String>,
    provenance: Option<String>,
    documents: Vec<String>,
}

fn parse_args(args: &[String]) -> Option<Args> {
    let mut parsed = Args::default();
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--document" => {
                i += 1;
                parsed.documents.push(args.get(i)?.clone());
            }
            "--catalogue" | "--backup-dir" | "--provenance" => {
                let flag = args[i].as_str();
                i += 1;
                let value = args.get(i)?.clone();
                match flag {
                    "--catalogue" => parsed.catalogue = Some(value),
                    "--backup-dir" => parsed.backup_dir = Some(value),
                    _ => parsed.provenance = Some(value),
                }
            }
            other => {
                eprintln!("boudoir-replace: unknown argument: {other}");
                return None;
            }
        }
        i += 1;
    }
    Some(parsed)
}

/// A required argument, refused by name when absent. No
/// argument of this face has a default: each one names a
/// part of the replacement the caller must state outright.
fn required<'a>(value: &'a Option<String>, flag: &str) -> Result<&'a str, ExitCode> {
    value.as_deref().ok_or_else(|| {
        eprintln!(
            "boudoir-replace: BDR-PARAMS: argument `{flag}` is required \
             (this face has no default for it; name it explicitly)"
        );
        ExitCode::from(2)
    })
}

fn read_json(path: &str, what: &str) -> Result<Value, ExitCode> {
    let text = std::fs::read_to_string(path).map_err(|e| {
        eprintln!("boudoir-replace: cannot read {what} at {path}: {e}");
        ExitCode::from(2)
    })?;
    // parse_exact, not serde_json::from_str: see the
    // module docs — freeze identity is only meaningful
    // over correctly-rounded values.
    boudoir::canonical::parse_exact(&text).map_err(|e| {
        eprintln!("boudoir-replace: {what} at {path} is not valid JSON: {e}");
        ExitCode::from(2)
    })
}

/// One named cell of the run's set, as preflight found
/// it: where its document stands, the freeze recorded
/// for it, the freeze its replacement computes, and
/// whether the two already agree.
struct PlanItem {
    id: String,
    path: String,
    previous_freeze: String,
    freeze: String,
    no_op: bool,
}

fn write_backup(root: &Path, backup: &Path, plan: &[PlanItem]) -> std::io::Result<()> {
    std::fs::create_dir_all(backup)?;
    std::fs::copy(root.join("catalogue.json"), backup.join("catalogue.json"))?;
    for item in plan {
        std::fs::copy(
            root.join(&item.path),
            backup.join(format!("{}.json", item.id)),
        )?;
    }
    Ok(())
}

fn restore(root: &Path, backup: &Path, plan: &[PlanItem]) -> std::io::Result<()> {
    std::fs::copy(backup.join("catalogue.json"), root.join("catalogue.json"))?;
    for item in plan {
        std::fs::copy(
            backup.join(format!("{}.json", item.id)),
            root.join(&item.path),
        )?;
    }
    Ok(())
}

/// R5: restore the whole set from the backup and prove
/// the restored catalogue censuses clean before exiting.
fn rollback(root: &Path, backup: &Path, plan: &[PlanItem]) -> ExitCode {
    let restored = restore(root, backup, plan).is_ok();
    let census_ok = restored
        && Store::open(root)
            .map(|store| store.validate_all()["ok"] == Value::Bool(true))
            .unwrap_or(false);
    if census_ok {
        eprintln!(
            "boudoir-replace: set rolled back from the backup at {}; the restored census passes",
            backup.display()
        );
    } else {
        eprintln!(
            "boudoir-replace: ROLLBACK INCOMPLETE — restoring from the backup at {} did not verify; \
             the backup holds the pre-run manifest and documents",
            backup.display()
        );
    }
    ExitCode::from(4)
}

fn run(argv: &[String]) -> ExitCode {
    if argv.iter().any(|a| a == "--help" || a == "-h") {
        print!("{USAGE}");
        return ExitCode::SUCCESS;
    }
    let Some(args) = parse_args(argv) else {
        eprint!("{USAGE}");
        return ExitCode::from(2);
    };
    let catalogue = match required(&args.catalogue, "--catalogue") {
        Ok(value) => value,
        Err(code) => return code,
    };
    let backup_dir = match required(&args.backup_dir, "--backup-dir") {
        Ok(value) => value,
        Err(code) => return code,
    };
    let provenance_path = match required(&args.provenance, "--provenance") {
        Ok(value) => value,
        Err(code) => return code,
    };
    if args.documents.is_empty() {
        eprintln!(
            "boudoir-replace: BDR-PARAMS: at least one `--document` is required \
             (this face replaces a named set; an unnamed set is not a set)"
        );
        return ExitCode::from(2);
    }
    let provenance = match read_json(provenance_path, "provenance") {
        Ok(value) => value,
        Err(code) => return code,
    };
    let mut documents = Vec::new();
    for path in &args.documents {
        match read_json(path, "document") {
            Ok(value) => documents.push(value),
            Err(code) => return code,
        }
    }

    let root = PathBuf::from(catalogue);
    let mut store = match Store::open(&root) {
        Ok(store) => store,
        Err(e) => {
            eprintln!(
                "boudoir-replace: cannot open catalogue at {}: {}",
                root.display(),
                e.message
            );
            return ExitCode::from(2);
        }
    };

    // R2 preflight, first half: the census must pass
    // untouched — this face never replaces into a
    // catalogue its own census already refuses.
    let census = store.validate_all();
    if census["ok"] != Value::Bool(true) {
        let first = census["failures"]
            .as_array()
            .and_then(|f| f.first())
            .cloned()
            .unwrap_or(Value::Null);
        eprintln!(
            "boudoir-replace: BDR-FREEZE: preflight census refuses the catalogue as it stands: {first}"
        );
        return ExitCode::from(1);
    }

    // R2 preflight, second half: every document names an
    // eligible enrolled cell and keeps its identity.
    let mut plan: Vec<PlanItem> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    for document in &documents {
        let (id, format, family) = match validate_family_document(document) {
            Ok(value) => value,
            Err(e) => {
                eprintln!("boudoir-replace: {}: {}", e.code, e.message);
                return ExitCode::from(1);
            }
        };
        if !seen.insert(id.clone()) {
            eprintln!(
                "boudoir-replace: BDR-PARAMS: a document for id `{id}` is named twice in one run"
            );
            return ExitCode::from(2);
        }
        let Some(entry) = store.get_entry(&id) else {
            eprintln!(
                "boudoir-replace: BDR-NOTFOUND: no catalogue entry with id `{id}` — \
                 replacement governs an enrolled cell; new content enrols"
            );
            return ExitCode::from(1);
        };
        if entry.status == "pending" {
            eprintln!(
                "boudoir-replace: BDR-PENDING: entry `{id}` is a pending enrolment — \
                 fulfilling a pending slot is enrolment's act, not replacement's"
            );
            return ExitCode::from(1);
        }
        if entry.family != family || entry.format != format {
            eprintln!(
                "boudoir-replace: BDR-MANIFEST: entry `{id}` is family `{}` / format `{}`; \
                 the replacement document is family `{family}` / format `{format}` — \
                 a replacement may not change a cell's identity",
                entry.family, entry.format
            );
            return ExitCode::from(1);
        }
        let freeze = freeze_of(document);
        let previous_freeze = entry.sha256.clone().unwrap_or_default();
        plan.push(PlanItem {
            path: entry
                .path
                .clone()
                .unwrap_or_else(|| format!("templates/{id}.json")),
            no_op: freeze == previous_freeze,
            id,
            previous_freeze,
            freeze,
        });
    }

    // R3: the backup, written once, before any write to
    // the catalogue.
    let backup = PathBuf::from(backup_dir);
    if backup.exists() {
        let non_empty =
            !backup.is_dir() || std::fs::read_dir(&backup).is_ok_and(|mut d| d.next().is_some());
        if non_empty {
            eprintln!(
                "boudoir-replace: backup directory {} already exists and is not empty — \
                 a backup is written once, never merged",
                backup.display()
            );
            return ExitCode::from(1);
        }
    }
    if let Err(e) = write_backup(&root, &backup, &plan) {
        eprintln!(
            "boudoir-replace: cannot write the backup at {}: {e}",
            backup.display()
        );
        return ExitCode::from(2);
    }

    // Every entry's recorded freeze before the run, for
    // the changed-set assertion after it.
    let before: Vec<(String, Option<String>)> = store
        .entries()
        .iter()
        .map(|e| (e.id.clone(), e.sha256.clone()))
        .collect();

    // R4: the replacements, each the store's own
    // transaction, and each outcome checked against the
    // preflight plan it was admitted under.
    let mut outcomes = Vec::new();
    for (document, item) in documents.iter().zip(plan.iter()) {
        match store.replace(document, &provenance) {
            Ok(outcome) => {
                if outcome.id != item.id
                    || outcome.previous_freeze_sha256 != item.previous_freeze
                    || outcome.freeze_sha256 != item.freeze
                    || outcome.no_op != item.no_op
                {
                    eprintln!(
                        "boudoir-replace: the store's outcome for `{}` does not match the preflight plan",
                        item.id
                    );
                    return rollback(&root, &backup, &plan);
                }
                outcomes.push(outcome);
            }
            Err(e) => {
                eprintln!("boudoir-replace: {}: {}", e.code, e.message);
                return rollback(&root, &backup, &plan);
            }
        }
    }

    // Final verification: freeze-verified readback of
    // each named cell, a clean whole-catalogue census,
    // and no entry outside the named set moved.
    for item in &plan {
        match store.get_document(&item.id) {
            Ok((_, document)) if freeze_of(&document) == item.freeze => {}
            Ok(_) => {
                eprintln!(
                    "boudoir-replace: readback of `{}` does not compute its planned freeze",
                    item.id
                );
                return rollback(&root, &backup, &plan);
            }
            Err(e) => {
                eprintln!("boudoir-replace: {}: {}", e.code, e.message);
                return rollback(&root, &backup, &plan);
            }
        }
    }
    let final_census = store.validate_all();
    if final_census["ok"] != Value::Bool(true) {
        let first = final_census["failures"]
            .as_array()
            .and_then(|f| f.first())
            .cloned()
            .unwrap_or(Value::Null);
        eprintln!("boudoir-replace: post-replacement census failed: {first}");
        return rollback(&root, &backup, &plan);
    }
    let changed: HashSet<&str> = store
        .entries()
        .iter()
        .filter(|e| {
            before
                .iter()
                .find(|(id, _)| id == &e.id)
                .map(|(_, sha)| sha)
                != Some(&e.sha256)
        })
        .map(|e| e.id.as_str())
        .collect();
    let planned: HashSet<&str> = plan
        .iter()
        .filter(|p| !p.no_op)
        .map(|p| p.id.as_str())
        .collect();
    if changed != planned {
        eprintln!(
            "boudoir-replace: the changed set {changed:?} is not the planned set {planned:?}"
        );
        return rollback(&root, &backup, &plan);
    }

    for outcome in &outcomes {
        println!(
            "{}",
            json!({
                "id": outcome.id,
                "family": outcome.family,
                "format": outcome.format,
                "previous_freeze": outcome.previous_freeze_sha256,
                "freeze": outcome.freeze_sha256,
                "no_op": outcome.no_op,
            })
        );
    }
    println!(
        "{}",
        json!({
            "census": {"checked": final_census["checked"], "ok": true},
            "backup": backup.display().to_string(),
        })
    );
    ExitCode::SUCCESS
}

fn main() -> ExitCode {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    run(&argv)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_args_accepts_forms() {
        assert!(parse_args(&[]).is_some());
        let parsed = parse_args(&[
            "--catalogue".to_string(),
            "/tmp/cat".to_string(),
            "--backup-dir".to_string(),
            "/tmp/bak".to_string(),
            "--provenance".to_string(),
            "/tmp/prov.json".to_string(),
            "--document".to_string(),
            "/tmp/a.json".to_string(),
            "--document".to_string(),
            "/tmp/b.json".to_string(),
        ])
        .expect("valid args");
        assert_eq!(parsed.catalogue.as_deref(), Some("/tmp/cat"));
        assert_eq!(parsed.backup_dir.as_deref(), Some("/tmp/bak"));
        assert_eq!(parsed.provenance.as_deref(), Some("/tmp/prov.json"));
        assert_eq!(
            parsed.documents,
            vec!["/tmp/a.json".to_string(), "/tmp/b.json".to_string()]
        );
        assert!(parse_args(&["--bogus".to_string()]).is_none());
        assert!(parse_args(&["--catalogue".to_string()]).is_none());
        assert!(parse_args(&["--document".to_string()]).is_none());
    }

    #[test]
    fn required_refuses_by_name() {
        // The refusal text is the contract a probing caller
        // reads: it names the missing argument and states
        // that no default stands behind it.
        let missing: Option<String> = None;
        assert!(required(&missing, "--catalogue").is_err());
        let present = Some("/tmp/cat".to_string());
        assert_eq!(
            required(&present, "--catalogue").expect("present"),
            "/tmp/cat"
        );
    }
}
