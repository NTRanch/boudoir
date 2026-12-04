//! garment-build — the G-W1 foundry builder's code surface.
//!
//! Subcommands:
//!   draft   inputs -> garment-draft/1 JSON
//!   build   inputs -> garment GLB + garment-draft/1 +
//!           garment-fit-report/1 in an output directory
//!           (--output sewn|pieces, --materials <doc>,
//!           --no-uv: the clothing-harvest surface)
//!   verify  a built GLB against its fit report
//!   check   a built GLB against the authoring-spec
//!           acceptance bars (U1/G3/M1, and G4 with
//!           --body-glb)
//!   hash    a JSON document's freeze (dialect A or B)
//!   behaviour  verify + summarise a garment-behaviour/1
//!           document (the cloth behaviour spec, Lane GC C1)
//!   template2  verify + summarise a garment-template/1|2
//!           document (the /2 state anatomy, S1)
//!   instance  verify + summarise a garment-instance/1
//!           document; with --base <file> (or
//!           --base-pending) the relational instance law
//!           runs against the named base
//!   offbuild  convert a worn garment GLB into an `off`
//!           build (S3 don/doff selection form): --glb
//!           <worn.glb> --template <template/2 doc>
//!           --form held|dropped --out <file.glb>; the
//!           template must declare fasteners
//!   build/check --tear <id> [--extent <e>]  tear a
//!           declared tear line at build extent e (S5);
//!           extent 0 is the untorn build byte for byte
//!
//! Inputs are always verified: the resolved document and the
//! body document against their freezes of record, the body
//! document's identity against the resolved document, the
//! body GLB by S0 census + skeleton presence.

use std::collections::HashMap;
use std::process::ExitCode;

use serde_json::{json, Value};
use garment_build::body::BodySurface;
use garment_build::build::{self, Thresholds};
use garment_build::canonical::{freeze_a, freeze_b, parse_exact, sha256_hex};
use garment_build::draft::Draft;
use garment_build::inputs::{
    load_constants, load_unpinned, verify_freeze, AnchorsDoc, BodyDoc, MaterialsDoc, ResolvedDoc,
};
use garment_build::{GwbError, GwbResult};

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("garment-build: {e}");
            ExitCode::FAILURE
        }
    }
}

fn run(args: &[String]) -> GwbResult<()> {
    let (cmd, rest) = args
        .split_first()
        .ok_or_else(|| GwbError::field("usage: garment-build <draft|build|verify|check|hash|behaviour|template2|instance|state-fit|offbuild> [options]".into()))?;
    let opts = parse_opts(rest);
    match cmd.as_str() {
        "draft" => cmd_draft(&opts),
        "build" => cmd_build(&opts),
        "verify" => cmd_verify(&opts),
        "check" => cmd_check(&opts),
        "state-fit" => cmd_state_fit(&opts),
        "offbuild" => cmd_offbuild(&opts),
        "hash" => cmd_hash(&opts),
        "behaviour" => cmd_behaviour(&opts),
        "template2" => cmd_template2(&opts),
        "instance" => cmd_instance(&opts),
        other => Err(GwbError::field(format!("unknown subcommand `{other}`"))),
    }
}

fn parse_opts(args: &[String]) -> HashMap<String, String> {
    let mut out = HashMap::new();
    let mut i = 0;
    while i < args.len() {
        let a = &args[i];
        if let Some(key) = a.strip_prefix("--") {
            if i + 1 < args.len() && !args[i + 1].starts_with("--") {
                out.insert(key.to_string(), args[i + 1].clone());
                i += 2;
            } else {
                out.insert(key.to_string(), "true".to_string());
                i += 1;
            }
        } else {
            i += 1;
        }
    }
    out
}

fn req(opts: &HashMap<String, String>, key: &str) -> GwbResult<String> {
    opts.get(key)
        .cloned()
        .ok_or_else(|| GwbError::field(format!("missing required option --{key}")))
}

fn read_file(path: &str) -> GwbResult<Vec<u8>> {
    std::fs::read(path).map_err(|e| GwbError::field(format!("read {path}: {e}")))
}

fn read_text(path: &str) -> GwbResult<String> {
    let bytes = read_file(path)?;
    String::from_utf8(bytes).map_err(|_| GwbError::field(format!("{path}: not UTF-8")))
}

struct Inputs {
    resolved: ResolvedDoc,
    body_doc: BodyDoc,
    anchors: Option<AnchorsDoc>,
    body: BodySurface,
    constants: garment_build::inputs::Constants,
}

fn load_inputs(opts: &HashMap<String, String>) -> GwbResult<Inputs> {
    let constants = load_constants()?;
    let resolved_text = read_text(&req(opts, "resolved")?)?;
    let resolved_freeze = req(opts, "resolved-freeze")?;
    let resolved = ResolvedDoc::parse(verify_freeze(
        &resolved_text,
        &resolved_freeze,
        "resolved document",
    )?)?;
    let body_text = read_text(&req(opts, "body")?)?;
    // The body document's freeze of record is the one the
    // resolved document carries; an explicit --body-freeze
    // must agree with it.
    if let Some(pinned) = opts.get("body-freeze") {
        if *pinned != resolved.body_freeze {
            return Err(GwbError::freeze(format!(
                "--body-freeze {pinned} disagrees with the resolved document's body \
                 reference {}",
                resolved.body_freeze
            )));
        }
    }
    let body_doc = BodyDoc::parse(verify_freeze(
        &body_text,
        &resolved.body_freeze,
        "body document",
    )?)?;
    let anchors = match opts.get("anchors") {
        Some(path) => {
            let text = read_text(path)?;
            let loaded = match opts.get("anchors-freeze") {
                Some(f) => verify_freeze(&text, f, "anchors document")?,
                None => load_unpinned(&text)?,
            };
            Some(AnchorsDoc::parse(loaded)?)
        }
        None => None,
    };
    let glb_bytes = read_file(&req(opts, "body-glb")?)?;
    let body_meshes: Option<Vec<String>> = opts
        .get("body-meshes")
        .map(|s| s.split(',').map(|x| x.trim().to_string()).collect());
    let body = BodySurface::load(&glb_bytes, body_meshes.as_deref())?;
    Ok(Inputs {
        resolved,
        body_doc,
        anchors,
        body,
        constants,
    })
}

fn cmd_draft(opts: &HashMap<String, String>) -> GwbResult<()> {
    let inputs = load_inputs(opts)?;
    let draft = garment_build::draft::draft(
        &inputs.resolved,
        &inputs.body_doc,
        inputs.anchors.as_ref(),
        &inputs.body,
        &inputs.constants,
    )?;
    let doc = draft.to_doc(
        &inputs.resolved,
        &inputs.body_doc,
        &inputs.body.file_sha256,
        inputs.anchors.as_ref().map(|a| a.loaded.freeze.as_str()),
        &inputs.constants,
    );
    let out = req(opts, "out")?;
    let text = garment_build::canonical::to_canonical_a(&doc);
    std::fs::write(&out, text)
        .map_err(|e| GwbError::field(format!("write {out}: {e}")))?;
    println!("draft freeze: {}", freeze_a(&doc));
    println!("wrote {out}");
    Ok(())
}

fn cmd_build(opts: &HashMap<String, String>) -> GwbResult<()> {
    let inputs = load_inputs(opts)?;
    let out_dir = req(opts, "out-dir")?;
    std::fs::create_dir_all(&out_dir)
        .map_err(|e| GwbError::field(format!("create {out_dir}: {e}")))?;
    let station_bar: f64 = opts
        .get("station-bar")
        .map(|s| s.parse())
        .transpose()
        .map_err(|_| GwbError::field("--station-bar must be a number".into()))?
        .unwrap_or(0.040);
    let thresholds = Thresholds {
        station_bar_m: station_bar,
        note: opts
            .get("thresholds-note")
            .cloned()
            .unwrap_or_else(|| {
                "bars are the design's §3.9 bars with the station-check bar re-derived \
                 from the tranche's measured residual distribution (record §4); \
                 thresholds_from_measured_distribution flips when the DESIGN §3.9 \
                 amendment lands"
                    .to_string()
            }),
    };
    // Candidate body documents for the best-match margin
    // evidence (recorded, not gated in this tranche).
    if let Some(list) = opts.get("candidates") {
        for path in list.split(',') {
            let text = read_text(path.trim())?;
            if let Ok(doc) = BodyDoc::parse(load_unpinned(&text)?) {
                let residuals = build::station_residuals(&inputs.body, &doc);
                let worst = residuals
                    .iter()
                    .map(|(_, _, _, r)| *r)
                    .fold(0.0f64, f64::max);
                println!(
                    "candidate {}: {} stations, worst residual {:.4} m",
                    doc.id,
                    residuals.len(),
                    worst
                );
                for (station, doc_m, measured_m, residual) in &residuals {
                    println!(
                        "  {station}: doc {doc_m:.4} measured {measured_m:.4} residual {residual:.4}"
                    );
                }
            }
        }
    }
    let draft_override = match opts.get("from-draft") {
        Some(path) => {
            let text = read_text(path)?;
            let doc = parse_exact(&text)?;
            let recorded = doc
                .get("inputs")
                .and_then(|i| i.get("body_glb_sha256"))
                .and_then(Value::as_str)
                .unwrap_or("");
            if recorded != inputs.body.file_sha256 {
                return Err(GwbError::freeze(format!(
                    "draft was drafted against body GLB {recorded}, not the provided {}",
                    inputs.body.file_sha256
                )));
            }
            Some(Draft::from_doc(&doc)?)
        }
        None => None,
    };
    // Clothing-harvest surface (AUTHORING-SPEC §4):
    // output form, material resolution, UV generation.
    let materials = match opts.get("materials") {
        Some(path) => {
            let text = read_text(path)?;
            Some(MaterialsDoc::parse(load_unpinned(&text)?)?)
        }
        None => None,
    };
    let form = match opts.get("output").map(|s| s.as_str()) {
        None | Some("sewn") => build::OutputForm::Sewn,
        Some("pieces") => build::OutputForm::Pieces,
        Some(other) => {
            return Err(GwbError::field(format!(
                "unknown --output form `{other}` (sewn|pieces)"
            )));
        }
    };
    let state_request = load_state_request(opts, &inputs.resolved, &inputs.body_doc)?;
    let options = build::BuildOptions {
        form,
        materials,
        uv: !opts.contains_key("no-uv"),
        state: state_request,
    };
    let mut report_sink: Option<Value> = None;
    let result = build::build(
        &inputs.resolved,
        &inputs.body_doc,
        inputs.anchors.as_ref(),
        &inputs.body,
        &inputs.constants,
        &thresholds,
        draft_override,
        &options,
        &mut report_sink,
    );
    match result {
        Ok(output) => {
            let glb_path = format!("{out_dir}/garment.glb");
            std::fs::write(&glb_path, &output.glb_bytes)
                .map_err(|e| GwbError::field(format!("write {glb_path}: {e}")))?;
            let draft_path = format!("{out_dir}/garment-draft.json");
            std::fs::write(
                &draft_path,
                garment_build::canonical::to_canonical_a(&output.draft_doc),
            )
            .map_err(|e| GwbError::field(format!("write {draft_path}: {e}")))?;
            let report_path = format!("{out_dir}/garment-fit-report.json");
            std::fs::write(
                &report_path,
                garment_build::canonical::to_canonical_a(&output.report_doc),
            )
            .map_err(|e| GwbError::field(format!("write {report_path}: {e}")))?;
            println!("glb sha256: {}", sha256_hex(&output.glb_bytes));
            println!("draft freeze: {}", output.draft_freeze);
            println!("report freeze: {}", output.report_freeze);
            println!("wrote {glb_path}, {draft_path}, {report_path}");
            if let Some(outcome) = &output.state_outcome {
                println!(
                    "state: {} ({} channels emitted: {})",
                    outcome.state_name,
                    outcome.emitted_channels.len(),
                    outcome.emitted_channels.join(", ")
                );
                for row in &outcome.census_rows {
                    println!("state census: {row}");
                }
                if let Some(tear) = &outcome.tear {
                    println!(
                        "state tear: {} extent {} ({} separated spine vertices, \
                         max separation {:.6} m, max fray {:.6} m, void {}/{})",
                        tear.id,
                        tear.extent,
                        tear.measures.separated_vertices,
                        tear.measures.max_separation_m,
                        tear.measures.max_fray_m,
                        tear.measures.void_covered,
                        tear.measures.void_samples
                    );
                }
                if let Some(wet) = &outcome.wet {
                    println!(
                        "state wet: {}={} ({} styles resolved)",
                        garment_build::wet::WET_CHANNEL,
                        wet.amount,
                        wet.slots.len()
                    );
                    for (style, factors) in &wet.factors {
                        println!(
                            "state wet factors: {style} {}",
                            garment_build::wet::factors_json(factors)
                        );
                    }
                }
            }
            Ok(())
        }
        Err(e) => {
            if let Some(report) = &report_sink {
                let report_path = format!("{out_dir}/garment-fit-report.json");
                let _ = std::fs::write(
                    &report_path,
                    garment_build::canonical::to_canonical_a(report),
                );
                eprintln!("partial fit report written to {report_path}");
            }
            Err(e)
        }
    }
}

fn cmd_verify(opts: &HashMap<String, String>) -> GwbResult<()> {
    let glb_path = req(opts, "glb")?;
    let bytes = read_file(&glb_path)?;
    let doc = garment_build::mesh::glb::GlbDocument::parse(&bytes)
        .map_err(|e| GwbError::field(format!("GLB parse: {e}")))?;
    let embedded = doc
        .json
        .get("extras")
        .and_then(|e| e.get("garment-build"))
        .and_then(|g| g.get("fit_report_freeze"))
        .and_then(Value::as_str)
        .ok_or_else(|| GwbError::field("GLB carries no garment-build fit_report_freeze".into()))?
        .to_string();
    let report_text = read_text(&req(opts, "report")?)?;
    let report = parse_exact(&report_text)?;
    let report_freeze = freeze_a(&report);
    if report_freeze != embedded {
        return Err(GwbError::freeze(format!(
            "report freeze {report_freeze} != GLB-embedded {embedded}"
        )));
    }
    let meshes = doc
        .json
        .get("meshes")
        .and_then(Value::as_array)
        .map(|m| m.len())
        .unwrap_or(0);
    let skins = doc
        .json
        .get("skins")
        .and_then(Value::as_array)
        .map(|s| s.len())
        .unwrap_or(0);
    println!("verify: report freeze matches GLB manifest extras");
    println!("verify: meshes {meshes}, skins {skins}");
    println!("verify: glb sha256 {}", sha256_hex(&bytes));
    Ok(())
}

fn cmd_behaviour(opts: &HashMap<String, String>) -> GwbResult<()> {
    let text = read_text(&req(opts, "doc")?)?;
    let loaded = match opts.get("freeze") {
        Some(f) => verify_freeze(&text, f, "behaviour document")?,
        None => load_unpinned(&text)?,
    };
    let doc = garment_build::behaviour::BehaviourDoc::parse(loaded)?;
    println!("behaviour: {} (template {})", doc.id, doc.template_id);
    println!("behaviour: freeze {} (dialect {})", doc.loaded.freeze, doc.loaded.dialect);
    println!(
        "behaviour: default class {} ({} correctives)",
        doc.default.class.as_str(),
        doc.default.correctives.len()
    );
    for p in &doc.panels {
        let route = match p.class {
            garment_build::behaviour::BehaviourClass::Rigid => {
                format!("anchor {}", p.anchor_joint.as_deref().unwrap_or("?"))
            }
            garment_build::behaviour::BehaviourClass::FittedFlex => {
                format!("{} correctives", p.correctives.len())
            }
            garment_build::behaviour::BehaviourClass::Loose => match &p.bake {
                Some(b) => format!(
                    "bake {} frames {}..{} ({} channels)",
                    b.source,
                    b.frame_start,
                    b.frame_end,
                    b.channels.len()
                ),
                None => "bake ?".to_string(),
            },
        };
        println!("behaviour: panel {} -> {} ({route})", p.panel, p.class.as_str());
    }
    match &doc.material {
        Some(m) => println!(
            "behaviour: material {} sheen {:?}@{:.3} gloss_roughness {:.3}",
            m.treatment, m.sheen_color, m.sheen_roughness, m.gloss_roughness
        ),
        None => println!("behaviour: material (none declared)"),
    }
    Ok(())
}

/// The authoring-spec acceptance bars as a standalone
/// check (clothing-harvest AUTHORING-SPEC §4):
///   U1  every primitive carries TEXCOORD_0
///   G3  every primitive whose material declares a
///       normal map carries TANGENT
///   M1  with --materials: every GLB material resolves
///       in the document and carries baseColorTexture
///   G4  with --body-glb: the densified census (every
///       triangle sampled at its edge midpoints and
///       centroid, signed PER SHELL -- a sample counts
///       only when it reads inside a named body shell)
///       reads worst-sample >= 0, with the negative-sample
///       count always reported beside the vertex census.
///       The merged-soup M0 and union ray-parity readings
///       print as diagnostics, never as the verdict.
///       Without --body-glb the bar is reported NOT RUN,
///       never silently passed.
/// A clean result is meaningful only with its planted
/// controls in the same session (the verifier clause):
/// pre-change outputs and --no-uv builds must FAIL.
fn cmd_check(opts: &HashMap<String, String>) -> GwbResult<()> {
    let glb_path = req(opts, "glb")?;
    let bytes = read_file(&glb_path)?;
    let doc = garment_build::mesh::glb::GlbDocument::parse(&bytes)
        .map_err(|e| GwbError::field(format!("GLB parse: {e}")))?;
    let materials_doc = match opts.get("materials") {
        Some(path) => {
            let text = read_text(path)?;
            Some(MaterialsDoc::parse(load_unpinned(&text)?)?)
        }
        None => None,
    };
    let materials_json = doc
        .json
        .get("materials")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let meshes = doc
        .json
        .get("meshes")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let mut failures: Vec<String> = Vec::new();
    for (mi, mesh) in meshes.iter().enumerate() {
        let name = mesh.get("name").and_then(Value::as_str).unwrap_or("");
        let prims = mesh
            .get("primitives")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        let mut verts = 0usize;
        for (pi, prim) in prims.iter().enumerate() {
            let attrs = prim.get("attributes").cloned().unwrap_or(json!({}));
            if attrs.get("TEXCOORD_0").is_none() {
                failures.push(format!(
                    "GWB-CHECK-UV: mesh {mi} (`{name}`) primitive {pi} lacks \
                     TEXCOORD_0 (bar U1)"
                ));
            }
            let mat_idx = prim
                .get("material")
                .and_then(Value::as_u64)
                .unwrap_or(0) as usize;
            let has_normal = materials_json
                .get(mat_idx)
                .and_then(|m| m.get("normalTexture"))
                .is_some();
            if has_normal && attrs.get("TANGENT").is_none() {
                failures.push(format!(
                    "GWB-CHECK-TANGENT: mesh {mi} (`{name}`) primitive {pi}: \
                     material declares a normal map but the primitive \
                     lacks TANGENT (bar G3)"
                ));
            }
            if let Some(pos) = attrs.get("POSITION").and_then(Value::as_u64) {
                verts += doc.accessor_count(pos as usize).unwrap_or(0);
            }
        }
        println!("check: mesh {mi} `{name}`: {verts} vertices");
    }
    if let Some(mdoc) = &materials_doc {
        for (mi, m) in materials_json.iter().enumerate() {
            let style = m.get("name").and_then(Value::as_str).unwrap_or("");
            match mdoc.style(style) {
                Some(ms) if ms.albedo.is_some() => {
                    let has_tex = m
                        .get("pbrMetallicRoughness")
                        .and_then(|p| p.get("baseColorTexture"))
                        .is_some();
                    if !has_tex {
                        failures.push(format!(
                            "GWB-CHECK-MATERIAL: material {mi} (`{style}`) \
                             resolves in the materials document but carries \
                             no baseColorTexture (bar M1)"
                        ));
                    }
                }
                _ => failures.push(format!(
                    "GWB-CHECK-MATERIAL: material {mi} (`{style}`) does not \
                     resolve with an albedo in the materials document \
                     (bar M1)"
                )),
            }
        }
    }
    // Bar G4 (densified census, AUTHORING-SPEC §2): with
    // --body-glb, the garment's surface -- not just its
    // vertices -- is censused against the body PER SHELL:
    // a sample counts only when it reads inside a named
    // body shell, and the shell is named in the report.
    // The merged-soup M0 and union ray-parity readings
    // print below as diagnostics, never as the verdict.
    if let Some(body_path) = opts.get("body-glb") {
        let body_bytes = read_file(body_path)?;
        let body_meshes: Option<Vec<String>> = opts
            .get("body-meshes")
            .map(|s| s.split(',').map(|x| x.trim().to_string()).collect());
        let body = BodySurface::load(&body_bytes, body_meshes.as_deref())?;
        let (verts, tris) = garment_triangles(&doc)?;
        let census = build::densified_census(&verts, &tris, &body);
        let shell_suffix = |s: &Option<String>| match s {
            Some(name) => format!(" (shell `{name}`)"),
            None => String::new(),
        };
        println!(
            "check: vertex census (per-shell): {} vertices, {} negative, worst {:+.3} mm{}",
            verts.len(),
            census.vertex_negative,
            census.vertex_worst_m * 1000.0,
            shell_suffix(&census.vertex_worst_shell)
        );
        println!(
            "check: densified census (bar G4, per-shell): {} samples, {} negative, worst {:+.3} mm{}",
            census.samples,
            census.negative,
            census.worst_m * 1000.0,
            shell_suffix(&census.worst_shell)
        );
        if !census.shell_negatives.is_empty() {
            let parts: Vec<String> = census
                .shell_negatives
                .iter()
                .map(|(name, n)| format!("{name} {n}"))
                .collect();
            println!(
                "check: densified per-shell negatives: {}",
                parts.join(", ")
            );
        }
        println!(
            "check: diagnostic (merged-soup M0, not the verdict): {} samples, {} negative, worst {:+.3} mm",
            census.samples,
            census.m0_negative,
            census.m0_worst_m * 1000.0
        );
        match census.union_worst_m {
            Some(w) => println!(
                "check: diagnostic (union ray-parity, not the verdict): {} samples inside, worst {:+.3} mm",
                census.union_negative,
                w * 1000.0
            ),
            None => println!(
                "check: diagnostic (union ray-parity, not the verdict): 0 samples inside"
            ),
        }
        if census.worst_m < 0.0 {
            failures.push(format!(
                "GWB-CHECK-DENSIFIED: densified census worst {:+.3} mm{} over {} samples \
                 ({} negative) against body GLB {} (bar G4)",
                census.worst_m * 1000.0,
                shell_suffix(&census.worst_shell),
                census.samples,
                census.negative,
                body.file_sha256
            ));
        }
    } else {
        println!("check: bar G4 (densified census) NOT RUN -- no --body-glb given");
    }
    if opts.contains_key("instance") {
        failures.extend(run_check_state(opts, &doc)?);
    }
    if failures.is_empty() {
        println!("check: PASS ({} meshes)", meshes.len());
        Ok(())
    } else {
        for f in &failures {
            eprintln!("check: FAIL {f}");
        }
        Err(GwbError::new(
            "GWB-CHECK",
            format!("{} acceptance check(s) failed", failures.len()),
        ))
    }
}

/// Verify + summarise a garment template document
/// (`garment-template/1` or `/2`). With `--freeze`, the
/// document's freeze verifies first (dialect A or B, the
/// family discipline); the typed reader then runs the
/// full template law, `/2` state anatomy included. The
/// freeze the reader computes over the parsed document
/// is printed beside the loaded freeze — the twin-freeze
/// surface: hand-edited JSON and reader-produced
/// documents verify identically.
fn cmd_template2(opts: &HashMap<String, String>) -> GwbResult<()> {
    let text = read_text(&req(opts, "doc")?)?;
    let loaded = match opts.get("freeze") {
        Some(f) => verify_freeze(&text, f, "template document")?,
        None => load_unpinned(&text)?,
    };
    let template = garment_build::template::Template::parse(&text)
        .map_err(|e| GwbError::new(e.code, e.message.clone()))?;
    println!(
        "template2: {} ({}) version {}",
        template.id(),
        template.format(),
        template.version()
    );
    println!(
        "template2: freeze {} (dialect {}), reader freeze {}",
        loaded.freeze,
        loaded.dialect,
        template.freeze_sha256()
    );
    if template.freeze_sha256() != loaded.freeze {
        return Err(GwbError::freeze(format!(
            "template reader freeze {} disagrees with the loaded freeze {}",
            template.freeze_sha256(),
            loaded.freeze
        )));
    }
    match template.state_anatomy() {
        Some(anatomy) => {
            println!(
                "template2: state anatomy: {} tears, {} displacements, {} fasteners, wet {}",
                anatomy.tears.len(),
                anatomy.displacements.len(),
                anatomy.fasteners.len(),
                if anatomy.wet.is_some() {
                    "declared"
                } else {
                    "absent"
                }
            );
            for d in &anatomy.displacements {
                println!(
                    "template2: channel {} on panel {} ({} slide to {:.3} m)",
                    d.channel, d.panel, d.field_kind, d.max_slide_m
                );
            }
            for t in &anatomy.tears {
                println!(
                    "template2: tear {} on panel {} ({} points, lip {:.4} m, fray {:.4} m)",
                    t.id,
                    t.panel,
                    t.line.len(),
                    t.lip_lift_m,
                    t.fray_m
                );
            }
            for f in &anatomy.fasteners {
                println!(
                    "template2: fastener {} ({}) joins {}",
                    f.id,
                    f.kind,
                    f.panels.join(", ")
                );
            }
            if let Some(w) = &anatomy.wet {
                println!(
                    "template2: wet darken {:.3}, roughness [{:.3}, {:.3}], cling {:.3}, translucency {:.3}{}",
                    w.darken,
                    w.roughness_lo,
                    w.roughness_hi,
                    w.cling_max,
                    w.translucency,
                    match &w.cling_channel {
                        Some(c) => format!(", cling channel {c}"),
                        None => String::new(),
                    }
                );
            }
        }
        None => println!("template2: state anatomy (none — stateless garment)"),
    }
    Ok(())
}

/// Verify + summarise a `garment-instance/1` document.
/// The intrinsic law always runs. The relational law
/// (base resolution + anatomy binding) runs when the
/// caller supplies the base: `--base <file>` resolves an
/// enrolled base template document, `--base-pending`
/// states the named base is a pending enrolment. With
/// neither, the relational stage is reported NOT RUN —
/// never silently passed (the `check` G4 discipline).
fn cmd_instance(opts: &HashMap<String, String>) -> GwbResult<()> {
    use garment_build::instance::{BaseResolution, InstanceDoc};
    let text = read_text(&req(opts, "doc")?)?;
    let loaded = match opts.get("freeze") {
        Some(f) => verify_freeze(&text, f, "instance document")?,
        None => load_unpinned(&text)?,
    };
    let doc = InstanceDoc::parse(loaded)?;
    println!(
        "instance: {} (base {} {}, body {})",
        doc.id, doc.base_template.id, doc.base_template.format, doc.body.id
    );
    println!(
        "instance: freeze {} (dialect {})",
        doc.loaded.freeze, doc.loaded.dialect
    );
    println!(
        "instance: rest state {} ({} channels at rest)",
        doc.rest_state.state,
        doc.rest_state.channels.len()
    );
    let (tables, rows) = doc.summary_counts();
    println!("instance: {tables} state tables, {rows} G4-S rows");
    if let Some(base_path) = opts.get("base") {
        let base_text = read_text(base_path)?;
        let base = garment_build::template::Template::parse(&base_text)
            .map_err(|e| GwbError::new(e.code, e.message.clone()))?;
        doc.verify_base(&BaseResolution::Enrolled(&base))?;
        println!("instance: base law PASS (enrolled base {})", base.id());
    } else if opts.contains_key("base-pending") {
        doc.verify_base(&BaseResolution::Pending)?;
        println!("instance: base law PASS (pending base)");
    } else {
        println!(
            "instance: base law NOT RUN — no --base given \
             (relational verdicts BDR-*/anatomy binding unverified)"
        );
    }
    Ok(())
}

fn cmd_hash(opts: &HashMap<String, String>) -> GwbResult<()> {
    let text = read_text(&req(opts, "file")?)?;
    let dialect = opts.get("dialect").map(|s| s.as_str()).unwrap_or("a");
    let freeze = match dialect {
        "a" => freeze_a(&parse_exact(&text)?),
        "b" => {
            let value: Value = serde_json::from_str(&text)
                .map_err(|e| GwbError::field(format!("parse: {e}")))?;
            freeze_b(&value)
        }
        other => return Err(GwbError::field(format!("unknown dialect `{other}`"))),
    };
    println!("{freeze}");
    Ok(())
}

/// Garment triangles in world space for the densified
/// census (bar G4): every primitive of every mesh, with
/// positions taken through the node world transforms --
/// the same treatment BodySurface::load gives the body.
/// Vertices are deduplicated by exact position so the
/// vertex census counts the garment's unique vertices
/// (builder GLBs share one POSITION accessor across
/// primitives).
fn garment_triangles(
    doc: &garment_build::mesh::glb::GlbDocument,
) -> GwbResult<(Vec<[f32; 3]>, Vec<[[f32; 3]; 3]>)> {
    use garment_build::mesh::geom;
    let parts = geom::extract_parts(doc)
        .map_err(|e| GwbError::field(format!("garment part extract: {e}")))?;
    let node_world = geom::node_world_transforms(doc)
        .map_err(|e| GwbError::field(format!("garment node transforms: {e}")))?;
    let nodes = doc
        .json
        .get("nodes")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let mut mesh_world: HashMap<usize, [f32; 16]> = HashMap::new();
    for (ni, node) in nodes.iter().enumerate() {
        if let Some(mesh_idx) = node.get("mesh").and_then(Value::as_u64) {
            if let Some(info) = node_world.get(ni) {
                mesh_world.entry(mesh_idx as usize).or_insert(info.world);
            }
        }
    }
    const IDENTITY16: [f32; 16] = [
        1.0, 0.0, 0.0, 0.0, //
        0.0, 1.0, 0.0, 0.0, //
        0.0, 0.0, 1.0, 0.0, //
        0.0, 0.0, 0.0, 1.0,
    ];
    let mut verts: Vec<[f32; 3]> = Vec::new();
    let mut seen: HashMap<(u32, u32, u32), usize> = HashMap::new();
    let mut tris: Vec<[[f32; 3]; 3]> = Vec::new();
    for part in &parts {
        let world = mesh_world
            .get(&part.mesh_index)
            .copied()
            .unwrap_or(IDENTITY16);
        let wp: Vec<[f32; 3]> = part
            .data
            .positions
            .iter()
            .map(|p| geom::transform_point(&world, *p))
            .collect();
        for p in &wp {
            let key = (p[0].to_bits(), p[1].to_bits(), p[2].to_bits());
            if !seen.contains_key(&key) {
                seen.insert(key, verts.len());
                verts.push(*p);
            }
        }
        for tri in part.data.indices.chunks_exact(3) {
            tris.push([
                wp[tri[0] as usize],
                wp[tri[1] as usize],
                wp[tri[2] as usize],
            ]);
        }
    }
    Ok((verts, tris))
}

// ---- Garment state-effects S2 surfaces -------------------

/// Parse a `--channels Grm_X=0.5,Grm_Y=1` option into an
/// amount map. Amount law itself is the library's
/// (`state::validate_amounts` at build; the anatomy check
/// at check).
fn parse_channels(
    opts: &HashMap<String, String>,
) -> GwbResult<std::collections::BTreeMap<String, f64>> {
    let mut map = std::collections::BTreeMap::new();
    if let Some(raw) = opts.get("channels") {
        for part in raw.split(',').map(|s| s.trim()).filter(|s| !s.is_empty()) {
            let (name, value) = part.split_once('=').ok_or_else(|| {
                GwbError::field(format!("--channels entry `{part}` is not Name=amount"))
            })?;
            let amount: f64 = value.parse().map_err(|_| {
                GwbError::field(format!("--channels amount `{value}` is not a number"))
            })?;
            map.insert(name.to_string(), amount);
        }
    }
    Ok(map)
}

/// Load the shared state context of the build/check state
/// surfaces: template (enrolled base), instance, state
/// name, its G4-S table, the channel amounts (the rest
/// state's channels are the defaults when the rest state is
/// named; `--channels` overlays), and the template anatomy.
fn load_state_context(
    opts: &HashMap<String, String>,
    template_key: &str,
) -> GwbResult<(
    garment_build::template::Template,
    garment_build::instance::InstanceDoc,
    String,
    garment_build::instance::StateTable,
    std::collections::BTreeMap<String, f64>,
    garment_build::template::StateAnatomy,
    Option<garment_build::tear::TearRequest>,
)> {
    use garment_build::instance::{BaseResolution, InstanceDoc};
    use garment_build::template::Template;
    let template_text = read_text(&req(opts, template_key)?)?;
    let template = Template::parse(&template_text)
        .map_err(|e| GwbError::new(e.code, e.message.clone()))?;
    let instance_text = read_text(&req(opts, "instance")?)?;
    let loaded = match opts.get("instance-freeze") {
        Some(f) => verify_freeze(&instance_text, f, "instance document")?,
        None => load_unpinned(&instance_text)?,
    };
    let doc = InstanceDoc::parse(loaded)?;
    doc.verify_base(&BaseResolution::Enrolled(&template))?;
    let state_name = opts
        .get("state")
        .cloned()
        .unwrap_or_else(|| doc.rest_state.state.clone());
    let table = doc.table_for(&state_name).cloned().ok_or_else(|| {
        GwbError::new(
            "GWB-STATE-TABLE",
            format!(
                "instance `{}` declares no G4-S table for state `{state_name}`",
                doc.id
            ),
        )
    })?;
    let mut amounts = std::collections::BTreeMap::new();
    if state_name == doc.rest_state.state {
        amounts = doc.rest_state.channels.iter().cloned().collect();
    }
    for (k, v) in parse_channels(opts)? {
        amounts.insert(k, v);
    }
    let anatomy = template
        .state_anatomy()
        .cloned()
        .unwrap_or(garment_build::template::StateAnatomy {
            tears: Vec::new(),
            displacements: Vec::new(),
            fasteners: Vec::new(),
            wet: None,
        });
    // The tear request (S5): `--tear <id> [--extent <e>]`,
    // extent defaulting to 1 (the fully separated line).
    // Declaration law itself is the library's
    // (`tear::validate_tear` at build; the stamp census at
    // check).
    let tear = match opts.get("tear") {
        Some(id) => {
            let extent = match opts.get("extent") {
                Some(raw) => raw.parse::<f64>().map_err(|_| {
                    GwbError::field(format!("--extent `{raw}` is not a number"))
                })?,
                None => 1.0,
            };
            Some(garment_build::tear::TearRequest {
                id: id.clone(),
                extent,
            })
        }
        None => None,
    };
    Ok((template, doc, state_name, table, amounts, anatomy, tear))
}

/// The build surface's state request, when any state option
/// is present. The template must be the resolved document's
/// own template and the instance's body the build's body —
/// a state build is one garment on one body, by name.
fn load_state_request(
    opts: &HashMap<String, String>,
    resolved: &garment_build::inputs::ResolvedDoc,
    body_doc: &garment_build::inputs::BodyDoc,
) -> GwbResult<Option<garment_build::state::StateRequest>> {
    let wants = opts.contains_key("template")
        || opts.contains_key("instance")
        || opts.contains_key("state")
        || opts.contains_key("channels")
        || opts.contains_key("tear");
    if !wants {
        return Ok(None);
    }
    let (template, doc, state_name, table, amounts, anatomy, tear) =
        load_state_context(opts, "template")?;
    if template.id() != resolved.template_id {
        return Err(GwbError::new(
            "GWB-INSTANCE",
            format!(
                "state template `{}` differs from the resolved document's template `{}`",
                template.id(),
                resolved.template_id
            ),
        ));
    }
    if doc.body.id != body_doc.id {
        return Err(GwbError::new(
            "GWB-INSTANCE",
            format!(
                "instance body `{}` differs from the build body `{}`",
                doc.body.id, body_doc.id
            ),
        ));
    }
    let wet_slots = template.material_pairs();
    let template_freeze = template.freeze_sha256();
    Ok(Some(garment_build::state::StateRequest {
        state_name,
        table,
        amounts,
        anatomy,
        wet_slots,
        tear,
        template_freeze,
    }))
}

/// The check surface's G4-S census: the GLB's own displaced
/// geometry (base positions + its morph targets, which the
/// builder already amount-scaled) judged per (panel, shell)
/// against the instance table. Pieces form only — panel
/// attribution is per-mesh; the sewn form refuses by name.
/// Returns failure strings in cmd_check's format.
fn run_check_state(
    opts: &HashMap<String, String>,
    glb: &garment_build::mesh::glb::GlbDocument,
) -> GwbResult<Vec<String>> {
    use garment_build::state::g4s_census;
    let Some(body_path) = opts.get("body-glb") else {
        println!("check: bar G4-S NOT RUN -- no --body-glb given");
        return Ok(Vec::new());
    };
    let (template, _doc, state_name, table, amounts, anatomy, tear_req) =
        load_state_context(opts, "base")?;
    let body_bytes = read_file(body_path)?;
    let body_meshes: Option<Vec<String>> = opts
        .get("body-meshes")
        .map(|s| s.split(',').map(|x| x.trim().to_string()).collect());
    let body = BodySurface::load(&body_bytes, body_meshes.as_deref())?;
    let meshes = glb
        .json
        .get("meshes")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    if meshes.len() <= 1 {
        return Err(GwbError::new(
            "GWB-CHECK-STATE-FORM",
            "G4-S check runs on the pieces form (panel attribution is per-mesh); \
             a single-mesh (sewn) GLB refuses by name"
                .to_string(),
        ));
    }
    // Channels the artefact carries, per mesh targetNames.
    let mut present: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
    for mesh in &meshes {
        let names: Vec<String> = mesh
            .get("extras")
            .and_then(|e| e.get("targetNames"))
            .and_then(Value::as_array)
            .map(|a| {
                a.iter()
                    .filter_map(|v| v.as_str().map(|s| s.to_string()))
                    .collect()
            })
            .unwrap_or_default();
        for n in &names {
            present.insert(n.clone());
        }
    }
    for ch in &present {
        if anatomy.displacement(ch).is_none() && !anatomy.is_cling_channel(ch) {
            return Err(GwbError::new(
                "GTM-STATE-CHANNEL",
                format!(
                    "the artefact carries morph channel `{ch}`, which the template's \
                     state anatomy does not declare"
                ),
            ));
        }
    }
    let morph_amounts =
        garment_build::state::effective_morph_amounts(&anatomy, &amounts);
    let expected: std::collections::BTreeSet<String> = anatomy
        .channels()
        .into_iter()
        .filter(|ch| morph_amounts.get(*ch).copied().unwrap_or(0.0) != 0.0)
        .map(|ch| ch.to_string())
        .collect();
    if present != expected {
        return Err(GwbError::new(
            "GWB-CHECK-STATE-CHANNELS",
            format!(
                "the artefact carries channels {present:?} but the check request \
                 (state `{state_name}`, amounts {amounts:?}) expects {expected:?} — \
                 restate the build's channel amounts with --channels"
            ),
        ));
    }
    // The wet factor census (S4): when the artefact
    // carries a wet stamp, its resolved response is
    // judged against the template's wet block (the
    // declaration census) and against the artefact's own
    // materials (the factor census: wet = 0 reproduces
    // the dry factors exactly, wet = 1 hits the declared
    // response end). A check request naming the Wet
    // channel against an artefact with no stamp refuses
    // by name — the channel was asked for and is absent.
    let mut wet_failures: Vec<String> = Vec::new();
    let wet_stamp = glb
        .json
        .pointer("/extras/garment-build/wet")
        .cloned();
    match &wet_stamp {
        Some(stamp) => {
            let (stamp_amount, responses) =
                garment_build::wet::parse_stamp(stamp).map_err(GwbError::field)?;
            if let Some(&asked) = amounts.get(garment_build::wet::WET_CHANNEL) {
                if asked != stamp_amount {
                    wet_failures.push(format!(
                        "GWB-CHECK-WET-DECL: the artefact's wet stamp records amount \
                         {stamp_amount} but the check request names Wet={asked} — \
                         restate the build's channel amounts with --channels"
                    ));
                }
            }
            let Some(decl) = &anatomy.wet else {
                return Err(GwbError::new(
                    "GWB-CHECK-WET-DECL",
                    "the artefact carries a wet stamp but the template declares \
                     no wet block"
                        .to_string(),
                ));
            };
            let template_slots: std::collections::BTreeSet<String> =
                template.material_pairs().into_iter().map(|(slot, _)| slot).collect();
            for response in &responses {
                for slot in &response.slots {
                    if !template_slots.contains(slot) {
                        wet_failures.push(format!(
                            "GWB-CHECK-WET-DECL: the wet stamp names slot `{slot}` \
                             (style `{}`), which the template does not declare",
                            response.style
                        ));
                    }
                }
            }
            for (code, detail) in garment_build::wet::judge_declaration(decl, &responses) {
                wet_failures.push(format!("{code}: {detail}"));
            }
            let artefact_dry: Vec<(String, garment_build::wet::DryFactors)> = glb
                .json
                .get("materials")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default()
                .iter()
                .filter_map(|material| {
                    let name = material.get("name")?.as_str()?.to_string();
                    let pbr = material.get("pbrMetallicRoughness");
                    let albedo = pbr
                        .and_then(|p| p.get("baseColorFactor"))
                        .and_then(Value::as_array)
                        .map(|components| {
                            let mut out = [1.0; 4];
                            for (i, component) in components.iter().enumerate().take(4) {
                                out[i] = component.as_f64().unwrap_or(1.0);
                            }
                            out
                        })
                        .unwrap_or([1.0, 1.0, 1.0, 1.0]);
                    let factor = |key: &str, default: f64| {
                        pbr.and_then(|p| p.get(key))
                            .and_then(Value::as_f64)
                            .unwrap_or(default)
                    };
                    Some((
                        name,
                        garment_build::wet::DryFactors {
                            albedo,
                            roughness: factor("roughnessFactor", 1.0),
                            metallic: factor("metallicFactor", 0.0),
                        },
                    ))
                })
                .collect();
            for (code, detail) in garment_build::wet::judge_factors(&responses, &artefact_dry)
            {
                wet_failures.push(format!("{code}: {detail}"));
            }
            for response in &responses {
                for w in [0.0, 0.5, 1.0] {
                    let factors = garment_build::wet::evaluate_factors(response, w);
                    println!(
                        "check: WET style={} wet={w} factors={}",
                        response.style,
                        garment_build::wet::factors_json(&factors)
                    );
                }
            }
            if wet_failures.is_empty() {
                println!("check: bar WET PASS (wet factor census)");
            }
        }
        None => {
            if amounts
                .get(garment_build::wet::WET_CHANNEL)
                .copied()
                .unwrap_or(0.0)
                > 0.0
            {
                return Err(GwbError::new(
                    "GWB-CHECK-WET-DECL",
                    "the check request names the Wet channel but the artefact \
                     carries no wet stamp"
                        .to_string(),
                ));
            }
        }
    }
    // Displaced triangles per panel, from the artefact
    // itself: base positions + morph target deltas.
    let mut panel_tris: Vec<(String, Vec<[[f32; 3]; 3]>)> = Vec::new();
    let mut panel_positions: Vec<(String, Vec<[f32; 3]>)> = Vec::new();
    let mut displaced_all: Vec<[f32; 3]> = Vec::new();
    for mesh in &meshes {
        let mesh_name = mesh.get("name").and_then(Value::as_str).unwrap_or("");
        let panel = mesh_name.split("__").next().unwrap_or(mesh_name).to_string();
        let prim = mesh
            .get("primitives")
            .and_then(Value::as_array)
            .and_then(|ps| ps.first().cloned())
            .ok_or_else(|| GwbError::field(format!("mesh `{mesh_name}` has no primitive")))?;
        let attrs = prim
            .get("attributes")
            .ok_or_else(|| GwbError::field("primitive lacks attributes".into()))?;
        let pos_idx = attrs["POSITION"]
            .as_u64()
            .ok_or_else(|| GwbError::field("primitive lacks POSITION".into()))? as usize;
        let positions = glb
            .accessor_vec3(pos_idx)
            .map_err(|e| GwbError::field(format!("positions read: {e}")))?;
        let mut displaced = positions.clone();
        if let Some(targets) = prim.get("targets").and_then(Value::as_array) {
            for t in targets {
                let acc = t
                    .get("POSITION")
                    .and_then(Value::as_u64)
                    .ok_or_else(|| GwbError::field("morph target lacks POSITION".into()))?
                    as usize;
                let deltas = glb
                    .accessor_vec3(acc)
                    .map_err(|e| GwbError::field(format!("morph target read: {e}")))?;
                if deltas.len() != displaced.len() {
                    return Err(GwbError::field(format!(
                        "morph target on mesh `{mesh_name}` carries {} vertices against \
                         the primitive's {}",
                        deltas.len(),
                        displaced.len()
                    )));
                }
                for (d, delta) in displaced.iter_mut().zip(deltas.iter()) {
                    d[0] += delta[0];
                    d[1] += delta[1];
                    d[2] += delta[2];
                }
            }
        }
        let idx_idx = prim
            .get("indices")
            .and_then(Value::as_u64)
            .ok_or_else(|| GwbError::field("primitive lacks indices".into()))? as usize;
        let indices = glb
            .accessor_indices(idx_idx)
            .map_err(|e| GwbError::field(format!("indices read: {e}")))?;
        let tris: Vec<[[f32; 3]; 3]> = indices
            .chunks_exact(3)
            .map(|t| {
                [
                    displaced[t[0] as usize],
                    displaced[t[1] as usize],
                    displaced[t[2] as usize],
                ]
            })
            .collect();
        displaced_all.extend_from_slice(&displaced);
        panel_positions.push((panel.clone(), displaced));
        panel_tris.push((panel, tris));
    }
    // The tear census (S5, DESIGN §6 rule 3): when the
    // artefact carries a tear stamp, its construction is
    // measured against the declaration — lip separation
    // vs the declared profile, the fray census inside
    // its declared band, and the exposed region reading
    // void for garment samples. A check request naming a
    // tear the artefact does not carry refuses by name;
    // stamp/request/declaration skew is
    // GWB-CHECK-TEAR-DECL.
    let mut tear_failures: Vec<String> = Vec::new();
    let tear_stamp = glb
        .json
        .pointer("/extras/garment-build/tear")
        .cloned();
    match (&tear_req, &tear_stamp) {
        (Some(req), None) if req.extent > 0.0 => {
            return Err(GwbError::new(
                "GWB-CHECK-TEAR-DECL",
                format!(
                    "the check request names tear `{}` at extent {} but the artefact \
                     carries no tear stamp",
                    req.id, req.extent
                ),
            ));
        }
        (_, Some(stamp)) => {
            let stamp_id = stamp
                .get("id")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string();
            let (stamp_extent, spine) =
                garment_build::tear::parse_stamp(stamp).map_err(GwbError::field)?;
            if let Some(req) = &tear_req {
                if req.id != stamp_id || (req.extent - stamp_extent).abs() > 1e-12 {
                    tear_failures.push(format!(
                        "GWB-CHECK-TEAR-DECL: the artefact's tear stamp records tear \
                         `{stamp_id}` at extent {stamp_extent} but the check request \
                         names tear `{}` at extent {} — restate the build's tear \
                         with --tear/--extent",
                        req.id, req.extent
                    ));
                }
            }
            let stamp_freeze = stamp
                .get("template_freeze")
                .and_then(Value::as_str)
                .unwrap_or("");
            if stamp_freeze != template.freeze_sha256() {
                tear_failures.push(format!(
                    "GWB-CHECK-TEAR-DECL: the tear stamp pins template freeze \
                     {stamp_freeze} but the base template freezes {}",
                    template.freeze_sha256()
                ));
            }
            match anatomy.tears.iter().find(|t| t.id == stamp_id) {
                None => tear_failures.push(format!(
                    "GWB-CHECK-TEAR-DECL: the artefact's tear stamp names tear \
                     `{stamp_id}`, which the template's state anatomy does not declare"
                )),
                Some(decl) => {
                    let stamp_panel = stamp
                        .get("panel")
                        .and_then(Value::as_str)
                        .unwrap_or("");
                    let scalars_match = stamp
                        .get("lip_lift_m")
                        .and_then(Value::as_f64)
                        .map(|v| v == decl.lip_lift_m)
                        .unwrap_or(false)
                        && stamp
                            .get("fray_m")
                            .and_then(Value::as_f64)
                            .map(|v| v == decl.fray_m)
                            .unwrap_or(false);
                    if stamp_panel != decl.panel || !scalars_match {
                        tear_failures.push(format!(
                            "GWB-CHECK-TEAR-DECL: the tear stamp's panel/scalars \
                             (panel `{stamp_panel}`) differ from tear `{}`'s \
                             declaration (panel `{}`)",
                            decl.id, decl.panel
                        ));
                    }
                    let positions = panel_positions
                        .iter()
                        .find(|(name, _)| *name == decl.panel)
                        .map(|(_, p)| p.as_slice())
                        .unwrap_or(&[]);
                    let tris = panel_tris
                        .iter()
                        .find(|(name, _)| *name == decl.panel)
                        .map(|(_, t)| t.as_slice())
                        .unwrap_or(&[]);
                    let measures = garment_build::tear::measure_tear(
                        decl, stamp_extent, &spine, positions, tris,
                    );
                    println!(
                        "check: TEAR tear={} extent={} separated={} max_separation={:.6} \
                         separation_err={:.6} max_fray={:.6} void={}/{}",
                        decl.id,
                        stamp_extent,
                        measures.separated_vertices,
                        measures.max_separation_m,
                        measures.worst_separation_err_m,
                        measures.max_fray_m,
                        measures.void_covered,
                        measures.void_samples
                    );
                    for (code, detail) in
                        garment_build::tear::judge_tear(decl, stamp_extent, &measures)
                    {
                        tear_failures.push(format!("{code}: {detail}"));
                    }
                    if tear_failures.is_empty() {
                        println!("check: bar TEAR PASS (tear construction census)");
                    }
                }
            }
        }
        _ => {}
    }
    let verdict = g4s_census(&displaced_all, &panel_tris, &body, &table);
    for row in &verdict.rows {
        println!("check: G4-S {row}");
    }
    if verdict.failures.is_empty() {
        println!("check: bar G4-S PASS (state `{state_name}`)");
    }
    let mut failures: Vec<String> = verdict
        .failures
        .iter()
        .map(|(code, detail)| format!("{code}: {detail}"))
        .collect();
    failures.extend(wet_failures);
    failures.extend(tear_failures);
    Ok(failures)
}

/// Garment state-effects S3: emit an `off` build (DESIGN
/// §3.3) from a worn garment GLB. The template of record
/// must declare fasteners; the conversion itself is
/// `offbuild::convert_off_build` — deterministic, and the
/// gated build path is untouched.
fn cmd_offbuild(opts: &HashMap<String, String>) -> GwbResult<()> {
    let glb_path = req(opts, "glb")?;
    let form = garment_build::offbuild::OffForm::parse(&req(opts, "form")?)?;
    let text = read_text(&req(opts, "template")?)?;
    let template = garment_build::template::Template::parse(&text)
        .map_err(|e| GwbError::new(e.code, e.message.clone()))?;
    let fastener_count = template
        .state_anatomy()
        .map(|a| a.fasteners.len())
        .unwrap_or(0);
    let bytes = read_file(&glb_path)?;
    let (out, outcome) = garment_build::offbuild::convert_off_build(&bytes, form, fastener_count)?;
    let out_path = req(opts, "out")?;
    std::fs::write(&out_path, &out).map_err(|e| {
        GwbError::field(format!("cannot write off build to {out_path}: {e}"))
    })?;
    println!(
        "offbuild: {} form of {} ({} fasteners declared)",
        form.as_str(),
        template.id(),
        fastener_count
    );
    println!("offbuild: source sha256 {}", outcome.source_sha256);
    println!(
        "offbuild: {} meshes, {} vertices, {} triangles",
        outcome.meshes, outcome.vertices, outcome.triangles
    );
    println!("offbuild: wrote {out_path} (sha256 {})", outcome.output_sha256);
    Ok(())
}

/// One panel's mesh from a pieces GLB: positions, indices,
/// panel-local UVs. The state-fit hand surface's intake.
fn panel_mesh_from_glb(
    path: &str,
    panel: &str,
    rect: Option<[f64; 4]>,
) -> GwbResult<(Vec<[f32; 3]>, Vec<u32>, Vec<[f64; 2]>)> {
    let bytes = read_file(path)?;
    let doc = garment_build::mesh::glb::GlbDocument::parse(&bytes)
        .map_err(|e| GwbError::new("GWB-STATE-FIT", format!("GLB parse of {path}: {e}")))?;
    let meshes = doc
        .json
        .get("meshes")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    for mesh in &meshes {
        let name = mesh.get("name").and_then(Value::as_str).unwrap_or("");
        if name != panel && !name.starts_with(&format!("{panel}__")) {
            continue;
        }
        let prim = mesh
            .get("primitives")
            .and_then(Value::as_array)
            .and_then(|ps| ps.first().cloned())
            .ok_or_else(|| {
                GwbError::new("GWB-STATE-FIT", format!("mesh `{name}` has no primitive"))
            })?;
        let attrs = prim
            .get("attributes")
            .ok_or_else(|| GwbError::new("GWB-STATE-FIT", "primitive lacks attributes".into()))?;
        let pos_idx = attrs["POSITION"].as_u64().ok_or_else(|| {
            GwbError::new("GWB-STATE-FIT", "primitive lacks POSITION".into())
        })? as usize;
        let positions = doc
            .accessor_vec3(pos_idx)
            .map_err(|e| GwbError::new("GWB-STATE-FIT", format!("positions read: {e}")))?;
        let uv_idx = attrs
            .get("TEXCOORD_0")
            .and_then(Value::as_u64)
            .ok_or_else(|| {
                GwbError::new(
                    "GWB-STATE-FIT",
                    "state-fit needs panel-local UVs — a pieces build with UV \
                     generation on"
                        .into(),
                )
            })? as usize;
        let uv_flat = doc
            .accessor_f32(uv_idx)
            .map_err(|e| GwbError::new("GWB-STATE-FIT", format!("uv read: {e}")))?;
        // TEXCOORD_0 carries the atlas mapping; the field
        // family lives in panel parameter space, so un-map
        // through the panel's atlas rect (from the build's
        // fit report) back to the [0, 1]^2 fractions.
        let rect = rect.ok_or_else(|| {
            GwbError::new(
                "GWB-STATE-FIT",
                "state-fit needs the build's fit report (--report) to un-map                  atlas UVs into panel parameter space"
                    .to_string(),
            )
        })?;
        let uvs: Vec<[f64; 2]> = uv_flat
            .chunks_exact(2)
            .map(|p| {
                [
                    (p[0] as f64 - rect[0]) / rect[2],
                    (p[1] as f64 - rect[1]) / rect[3],
                ]
            })
            .collect();
        let idx_idx = prim
            .get("indices")
            .and_then(Value::as_u64)
            .ok_or_else(|| GwbError::new("GWB-STATE-FIT", "primitive lacks indices".into()))?
            as usize;
        let indices = doc
            .accessor_indices(idx_idx)
            .map_err(|e| GwbError::new("GWB-STATE-FIT", format!("indices read: {e}")))?;
        return Ok((positions, indices, uvs));
    }
    Err(GwbError::new(
        "GWB-STATE-FIT",
        format!("no mesh for panel `{panel}` in {path} — state-fit runs on the pieces form"),
    ))
}

/// The bench hand surface (DESIGN §7, behaviour R4 pattern):
/// pose a built panel by hand in the bench, save the posed
/// pieces GLB, and fit the pose back to a displacement
/// declaration. The fit emits a CANDIDATE declaration —
/// adoption into the template is the template's own act,
/// never this command's.
fn cmd_state_fit(opts: &HashMap<String, String>) -> GwbResult<()> {
    use garment_build::state::fit_declaration;
    use garment_build::template::Template;
    let template = Template::parse(&read_text(&req(opts, "template")?)?)
        .map_err(|e| GwbError::new(e.code, e.message.clone()))?;
    let anatomy = template.state_anatomy().ok_or_else(|| {
        GwbError::new(
            "GTM-STATELESS",
            format!(
                "template `{}` declares no state anatomy — nothing to fit",
                template.id()
            ),
        )
    })?;
    let channel = req(opts, "channel")?;
    let decl = anatomy.displacement(&channel).ok_or_else(|| {
        GwbError::new(
            "GTM-STATE-CHANNEL",
            format!("channel `{channel}` is not declared in the template's displacement anatomy"),
        )
    })?;
    let body_bytes = read_file(&req(opts, "body-glb")?)?;
    let body = BodySurface::load(&body_bytes, None)?;
    // The panel's atlas rect, from the base build's fit
    // report (panels[].uv_rect is [x, y, width, height]).
    let report_text = read_text(&req(opts, "report")?)?;
    let report: Value = serde_json::from_str(&report_text)
        .map_err(|e| GwbError::field(format!("fit report parse: {e}")))?;
    let rect = report
        .get("panels")
        .and_then(Value::as_array)
        .and_then(|panels| {
            panels
                .iter()
                .find(|p| p.get("name").and_then(Value::as_str) == Some(decl.panel.as_str()))
                .and_then(|p| p.get("uv_rect"))
                .and_then(Value::as_array)
        })
        .map(|r| {
            [
                r[0].as_f64().unwrap_or(0.0),
                r[1].as_f64().unwrap_or(0.0),
                r[2].as_f64().unwrap_or(1.0),
                r[3].as_f64().unwrap_or(1.0),
            ]
        });
    let (positions, indices, uvs) =
        panel_mesh_from_glb(&req(opts, "glb")?, &decl.panel, rect)?;
    let (target, _, _) = panel_mesh_from_glb(&req(opts, "target-glb")?, &decl.panel, rect)?;
    let (dir, scale, rel) =
        fit_declaration(&body, &positions, &indices, &uvs, decl, &target)?;
    let bar: f64 = opts
        .get("bar")
        .and_then(|s| s.parse().ok())
        .unwrap_or(0.35);
    println!(
        "state-fit: channel {} on panel {} ({} vertices)",
        decl.channel,
        decl.panel,
        positions.len()
    );
    println!(
        "state-fit: candidate declaration: dir_uv [{:.4}, {:.4}], max_slide_m {:.4}",
        dir[0], dir[1], scale
    );
    println!("state-fit: relative residual {rel:.4} (bar {bar:.2})");
    if rel > bar {
        return Err(GwbError::new(
            "GWB-STATE-FIT",
            format!(
                "the hand pose leaves a relative residual of {rel:.4} against the \
                 surface-slide family — the loose-bake case: this displacement is not \
                 a slide over the declared region, and no declaration is emitted"
            ),
        ));
    }
    println!("state-fit: candidate only — adopting it into the template is a separate act");
    Ok(())
}
