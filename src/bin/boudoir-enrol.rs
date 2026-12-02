//! boudoir-enrol — the general CLI face for governed
//! enrolment (the `template_enrol` verb).
//!
//! Enrolment otherwise had only the MCP face: the one
//! CLI-shaped artefact was `enrol-gw1`, a garments-tranche
//! scratch binary with four hardcoded enrolments against
//! the live catalogue (its source was removed at that
//! tranche's cleanup; a stale build artefact survives in
//! the mirror's `target/` — do not run it). This face is
//! the general one: the document, the content label, the
//! provenance, and the catalogue are all named by
//! arguments, and there is no default catalogue target —
//! an invocation that does not name `--catalogue` refuses
//! by name instead of resolving one the way the server
//! does, so this face can never write to the live
//! catalogue by accident.
//!
//! One implementation, two faces: this binary builds the
//! same argument object the MCP verb receives and calls
//! `boudoir::tools::dispatch` — the exact function
//! `server.rs` dispatches through — so every governance
//! refusal (`BDR-PROVENANCE`, `BDR-LABEL`, `BDR-DUPLICATE`,
//! the family law, the whole-catalogue census with
//! rollback) is the store's own law, not a CLI
//! re-implementation.
//!
//! The document file is parsed with
//! `boudoir::canonical::parse_exact` — the store's own
//! document parser — never with serde_json: serde_json's
//! float parser is a fast approximate path that lands one
//! ulp off on some 17-significant-digit tokens (the
//! measured case in `canonical.rs`), and freeze identity
//! is only meaningful over the true values. A document
//! read through serde_json here would enrol under a
//! different freeze than the same document served to the
//! store in canonical form.
//!
//! Usage: `boudoir-enrol --catalogue <dir> --document
//! <file.json> --content-label <label> --provenance
//! <file.json>`.
//!
//! Exit codes: 0 enrolled; 1 a domain refusal (`BDR-*`);
//! 2 a usage, read, or catalogue-open failure.

#![forbid(unsafe_code)]

use std::path::PathBuf;
use std::process::ExitCode;

use serde_json::{Value, json};

use boudoir::catalogue::Store;
use boudoir::tools;

const USAGE: &str = "\
boudoir-enrol — enrol one template document into a boudoir catalogue

USAGE:
    boudoir-enrol --catalogue <dir> --document <file.json> \\
        --content-label <nsfw|nsfw-pure|sfw> --provenance <file.json>

ARGUMENTS:
    --catalogue <dir>        Catalogue directory to enrol into.
                             REQUIRED — this face has no default
                             catalogue target and never writes to
                             the live catalogue implicitly.
    --document <file.json>   The template document to enrol (a
                             JSON object, exactly as authored).
    --content-label <label>  Bloch content label: `nsfw`,
                             `nsfw-pure`, or `sfw` (the closed
                             set; anything else refuses BDR-LABEL).
    --provenance <file.json> Manifest-grade provenance object
                             (source_workflow, record, date).

The enrolment itself is the store's own: this face calls the
same dispatch the MCP `template_enrol` verb serves, so the
governance law (provenance, label, duplicate, family law,
whole-catalogue census with rollback) is identical on both
faces. On success the verb's result object is printed as one
line of JSON.

Exit codes: 0 enrolled; 1 domain refusal (BDR-*); 2 usage,
read, or catalogue-open failure.
";

#[derive(Default)]
struct Args {
    catalogue: Option<String>,
    document: Option<String>,
    content_label: Option<String>,
    provenance: Option<String>,
}

fn parse_args(args: &[String]) -> Option<Args> {
    let mut parsed = Args::default();
    let mut i = 0;
    while i < args.len() {
        let slot = match args[i].as_str() {
            "--catalogue" => &mut parsed.catalogue,
            "--document" => &mut parsed.document,
            "--content-label" => &mut parsed.content_label,
            "--provenance" => &mut parsed.provenance,
            other => {
                eprintln!("boudoir-enrol: unknown argument: {other}");
                return None;
            }
        };
        i += 1;
        *slot = Some(args.get(i)?.clone());
        i += 1;
    }
    Some(parsed)
}

/// A required argument, refused by name when absent. No
/// argument of this face has a default: each one names a
/// part of the enrolment the caller must state outright.
fn required<'a>(value: &'a Option<String>, flag: &str) -> Result<&'a str, ExitCode> {
    value.as_deref().ok_or_else(|| {
        eprintln!(
            "boudoir-enrol: BDR-PARAMS: argument `{flag}` is required \
             (this face has no default for it; name it explicitly)"
        );
        ExitCode::from(2)
    })
}

fn read_json(path: &str, what: &str) -> Result<Value, ExitCode> {
    let text = std::fs::read_to_string(path).map_err(|e| {
        eprintln!("boudoir-enrol: cannot read {what} at {path}: {e}");
        ExitCode::from(2)
    })?;
    // parse_exact, not serde_json::from_str: see the
    // module docs — freeze identity is only meaningful
    // over correctly-rounded values.
    boudoir::canonical::parse_exact(&text).map_err(|e| {
        eprintln!("boudoir-enrol: {what} at {path} is not valid JSON: {e}");
        ExitCode::from(2)
    })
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
    let document_path = match required(&args.document, "--document") {
        Ok(value) => value,
        Err(code) => return code,
    };
    let content_label = match required(&args.content_label, "--content-label") {
        Ok(value) => value.to_string(),
        Err(code) => return code,
    };
    let provenance_path = match required(&args.provenance, "--provenance") {
        Ok(value) => value,
        Err(code) => return code,
    };
    let document = match read_json(document_path, "document") {
        Ok(value) => value,
        Err(code) => return code,
    };
    let provenance = match read_json(provenance_path, "provenance") {
        Ok(value) => value,
        Err(code) => return code,
    };

    let root = PathBuf::from(catalogue);
    let mut store = match Store::open(&root) {
        Ok(store) => store,
        Err(e) => {
            eprintln!(
                "boudoir-enrol: cannot open catalogue at {}: {}",
                root.display(),
                e.message
            );
            return ExitCode::from(2);
        }
    };

    let arguments = json!({
        "document": document,
        "content_label": content_label,
        "provenance": provenance,
    });
    match tools::dispatch(&mut store, "template_enrol", &arguments) {
        Ok(outcome) => {
            println!(
                "{}",
                serde_json::to_string(&outcome).expect("enrolment result serializes")
            );
            ExitCode::SUCCESS
        }
        Err(failure) => {
            eprintln!("boudoir-enrol: {}: {}", failure.code, failure.message);
            if failure.is_params {
                ExitCode::from(2)
            } else {
                ExitCode::from(1)
            }
        }
    }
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
            "--document".to_string(),
            "/tmp/doc.json".to_string(),
            "--content-label".to_string(),
            "nsfw".to_string(),
            "--provenance".to_string(),
            "/tmp/prov.json".to_string(),
        ])
        .expect("valid args");
        assert_eq!(parsed.catalogue.as_deref(), Some("/tmp/cat"));
        assert_eq!(parsed.document.as_deref(), Some("/tmp/doc.json"));
        assert_eq!(parsed.content_label.as_deref(), Some("nsfw"));
        assert_eq!(parsed.provenance.as_deref(), Some("/tmp/prov.json"));
        assert!(parse_args(&["--bogus".to_string()]).is_none());
        assert!(parse_args(&["--catalogue".to_string()]).is_none());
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
