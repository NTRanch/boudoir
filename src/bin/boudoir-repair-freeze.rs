//! boudoir-repair-freeze — the CLI face for governed
//! manifest freeze repair (`Store::repair_freezes`).
//!
//! The manifest records each enrolled document's freeze;
//! where a recorded freeze disagrees with the freeze the
//! document on disk computes under the store's own law,
//! and the document side has been determined artefact-true
//! (the determination is the operator's, evidenced outside
//! this face), this face re-records the computed freezes
//! through the store's own machinery: exact parse, family
//! validation, manifest rewrite, whole-catalogue census
//! with rollback. It never writes a document and never
//! edits `catalogue.json` by hand.
//!
//! Like `boudoir-enrol`, the catalogue is named by
//! argument and there is no default target — an invocation
//! that does not name `--catalogue` refuses by name, so
//! this face can never write to the live catalogue by
//! accident.
//!
//! Usage: `boudoir-repair-freeze --catalogue <dir>`.
//!
//! Exit codes: 0 repaired (or no repair needed); 1 a
//! domain refusal (BDR-*); 2 a usage or catalogue-open
//! failure.

#![forbid(unsafe_code)]

use std::path::PathBuf;
use std::process::ExitCode;

use serde_json::json;

use boudoir::catalogue::Store;

const USAGE: &str = "\
boudoir-repair-freeze — repair drifted manifest freezes in a boudoir catalogue

USAGE:
    boudoir-repair-freeze --catalogue <dir>

ARGUMENTS:
    --catalogue <dir>        Catalogue directory to repair.
                             REQUIRED — this face has no default
                             catalogue target and never writes to
                             the live catalogue implicitly.

The repair itself is the store's own: every enrolled document
is read through the store's exact parser, must validate under
its family's law, and has its manifest freeze re-recorded as
the freeze the document computes. The manifest is rewritten
through the store's manifest writer and the whole-catalogue
census re-runs with rollback on failure. On success the
repair report is printed as one line of JSON.

Exit codes: 0 repaired (or no repair needed); 1 a domain
refusal (BDR-*); 2 a usage or catalogue-open failure.
";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut catalogue: Option<String> = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--catalogue" => {
                i += 1;
                match args.get(i) {
                    Some(value) => catalogue = Some(value.clone()),
                    None => {
                        eprintln!("boudoir-repair-freeze: --catalogue needs a value\n{USAGE}");
                        return ExitCode::from(2);
                    }
                }
            }
            other => {
                eprintln!("boudoir-repair-freeze: unknown argument: {other}\n{USAGE}");
                return ExitCode::from(2);
            }
        }
        i += 1;
    }
    let Some(catalogue) = catalogue else {
        eprintln!("boudoir-repair-freeze: --catalogue is required\n{USAGE}");
        return ExitCode::from(2);
    };

    let mut store = match Store::open(&PathBuf::from(&catalogue)) {
        Ok(store) => store,
        Err(e) => {
            eprintln!("boudoir-repair-freeze: {}: {}", e.code, e.message);
            return ExitCode::from(2);
        }
    };
    match store.repair_freezes() {
        Ok(repairs) => {
            let census = store.validate_all();
            let repaired: Vec<_> = repairs
                .iter()
                .map(|r| {
                    json!({
                        "id": r.id,
                        "recorded": r.recorded,
                        "computed": r.computed,
                    })
                })
                .collect();
            println!(
                "{}",
                json!({
                    "repaired": repaired,
                    "census": census,
                })
            );
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("boudoir-repair-freeze: {}: {}", e.code, e.message);
            ExitCode::from(1)
        }
    }
}
