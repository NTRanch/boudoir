//! StrapSlip cure gates (2026-12-03): the re-authored
//! `Grm_Blouse_StrapSlipR` declaration in
//! `prima-blouse-2-cured.json`, the `prima-blouse-instance-3`
//! binding, and the cured field's census on a canonical
//! frame.
//!
//! The declaration was picked on measured direction
//! evidence over the real Prima panel (STRAPSLIP-CURE-RECORD):
//! region-only flip and region+v-flip both slide the strap
//! UP the shoulder slope (mean dY +0.0098 / +0.0094 over
//! 3,205 moved vertices); the cured direction [-1.0, +0.35]
//! slides it down (mean dY -0.0139, core mean dY -0.0321,
//! max |delta| at the 0.04 bound). The v-only control below
//! is the planted wrong-way slide: this test must catch its
//! sign, by name.
//!
//! Verifier clause: the instance-3 binding ships its
//! planted control — the same instance against the uncured
//! template must refuse `BDR-FREEZE`.

use garment_build::body::{BodySurface, CLASS_COUNT};
use garment_build::inputs::load_unpinned;
use garment_build::instance::{BaseResolution, Expect, InstanceDoc, Negatives};
use garment_build::state::{falloff_weight, generate_field};
use garment_build::template::{DisplacementDecl, Template};
use serde_json::json;

const FIX: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/fixtures");

fn read(path: &str) -> String {
    std::fs::read_to_string(path).unwrap_or_else(|e| panic!("read {path}: {e}"))
}

fn fixture(name: &str) -> String {
    read(&format!("{FIX}/{name}"))
}

fn garment(text: &str) -> garment_build::template::GarmentTemplate {
    match Template::parse(text).expect("template parses") {
        Template::Garment(g) => g,
        other => panic!("expected a garment template, got {}", other.id()),
    }
}

fn cured_decl() -> DisplacementDecl {
    let g = garment(&fixture("prima-blouse-2-cured.json"));
    let anatomy = g.state_anatomy.as_ref().expect("anatomy present");
    anatomy.displacements[0].clone()
}

fn parse_instance(text: &str) -> InstanceDoc {
    let loaded = load_unpinned(text).expect("instance loads unpinned");
    InstanceDoc::parse(loaded).expect("instance parses")
}

// ---------------------------------------------------------------------
// The cured fixture declares the measured anatomy; the rest
// of the template is the v2 fixture's.

#[test]
fn prima_blouse_2_cured_declares_the_measured_strap_slip() {
    let g = garment(&fixture("prima-blouse-2-cured.json"));
    assert_eq!(g.id, "prima-outfit-ivory-blouse");
    let anatomy = g.state_anatomy.as_ref().expect("anatomy present");
    assert_eq!(anatomy.displacements.len(), 1);
    let d = &anatomy.displacements[0];
    assert_eq!(d.channel, "Grm_Blouse_StrapSlipR");
    assert_eq!(d.panel, "blouse");
    assert_eq!(d.region_u, [0.78, 1.0]);
    assert_eq!(d.region_v, [0.0, 0.15]);
    assert_eq!(d.field_kind, "surface_slide");
    assert_eq!(d.dir_uv, [-1.0, 0.35]);
    assert!((d.max_slide_m - 0.04).abs() < 1e-12);
    assert_eq!(d.falloff, "smooth");
    assert_eq!(anatomy.fasteners.len(), 2);
    assert_eq!(anatomy.fasteners[0].id, "waistband");
    assert_eq!(anatomy.fasteners[1].id, "neck_closure");
    // The uncured fixture still declares the original
    // (empty-field) anatomy — the cure is a new document,
    // never an in-place alteration.
    let orig = garment(&fixture("prima-blouse-2.json"));
    let od = &orig
        .state_anatomy
        .as_ref()
        .expect("anatomy present")
        .displacements[0];
    assert_eq!(od.region_v, [0.85, 1.0]);
    assert_eq!(od.dir_uv, [1.0, -0.35]);
}

// ---------------------------------------------------------------------
// Instance-3 binds to the cured template — and refuses the
// uncured one by name (planted control).

#[test]
fn prima_blouse_instance_3_binds_to_the_cured_template() {
    let doc = parse_instance(&fixture("prima-blouse-instance-3.json"));
    assert_eq!(doc.version, 3);
    let cured = Template::parse(&fixture("prima-blouse-2-cured.json")).expect("cured parses");
    doc.verify_base(&BaseResolution::Enrolled(&cured))
        .unwrap_or_else(|e| panic!("instance-3 base law: {} {}", e.code, e.detail));
    assert_eq!(doc.rest_state.state, "worn");
    let (tables, rows) = doc.summary_counts();
    assert_eq!((tables, rows), (2, 2));
    for state in ["worn", "displaced"] {
        let table = doc.table_for(state).expect("state table present");
        match &table.entries[0].expect {
            Expect::Contact { depth_m, negatives } => {
                assert_eq!(*depth_m, [-0.01, -0.007], "{state} envelope");
                assert_eq!(*negatives, Negatives::Nonzero, "{state} negatives");
            }
            other => panic!("{state} row must be contact, got {other:?}"),
        }
    }
}

#[test]
fn control_instance_3_refuses_the_uncured_template_by_name() {
    let doc = parse_instance(&fixture("prima-blouse-instance-3.json"));
    let uncured = Template::parse(&fixture("prima-blouse-2.json")).expect("uncured parses");
    match doc.verify_base(&BaseResolution::Enrolled(&uncured)) {
        Ok(()) => panic!("expected BDR-FREEZE refusal, base law passed"),
        Err(e) => assert_eq!(e.code, "BDR-FREEZE", "wrong refusal: {}", e.detail),
    }
}

// ---------------------------------------------------------------------
// The cured field census: the declaration's falloff core is
// populated, and the generated field over a canonical frame
// (u along +x, v downward along -y, floating over a body
// face) is non-empty, bounded by the declared slide, and
// directed down. The v-only flip is the planted control:
// it must read upward.

/// A closed cube body, half-size 0.05, one shell.
fn cube_body() -> BodySurface {
    let h = 0.05f32;
    let positions = vec![
        [-h, -h, -h],
        [h, -h, -h],
        [h, h, -h],
        [-h, h, -h],
        [-h, -h, h],
        [h, -h, h],
        [h, h, h],
        [-h, h, h],
    ];
    let indices: Vec<u32> = vec![
        0, 2, 1, 0, 3, 2, // bottom (-z)
        4, 5, 6, 4, 6, 7, // top (+z)
        0, 1, 5, 0, 5, 4, // front (-y)
        2, 3, 7, 2, 7, 6, // back (+y)
        1, 2, 6, 1, 6, 5, // right (+x)
        0, 4, 7, 0, 7, 3, // left (-x)
    ];
    BodySurface {
        positions,
        indices,
        joints: Vec::new(),
        weights: Vec::new(),
        class_mass: vec![[0.0; CLASS_COUNT]; 8],
        vertex_part: vec![0; 8],
        joint_names: Vec::new(),
        joint_positions: Vec::new(),
        inverse_bind_matrices: Vec::new(),
        skeleton_root: None,
        glb_json: json!({}),
        file_sha256: "test".to_string(),
        part_names: vec!["Test_Torso".to_string()],
        part_index_ranges: vec![(0, 36)],
        vertex_count_total: 8,
    }
}

/// A dense 21x21 grid panel floating 0.01 in front of the
/// cube's +z face: u along +x, v downward along -y (the
/// blouse top band's orientation: v = 0 at the top).
fn top_band_panel() -> (Vec<[f32; 3]>, Vec<u32>, Vec<[f64; 2]>) {
    let mut positions = Vec::new();
    let mut uvs = Vec::new();
    for r in 0..21 {
        for c in 0..21 {
            let u = c as f64 / 20.0;
            let v = r as f64 / 20.0;
            positions.push([-0.04 + 0.08 * u as f32, 0.04 - 0.08 * v as f32, 0.06]);
            uvs.push([u, v]);
        }
    }
    let mut indices = Vec::new();
    for r in 0..20u32 {
        for c in 0..20u32 {
            let a = r * 21 + c;
            let b = a + 1;
            let d = a + 21;
            let e = d + 1;
            indices.extend_from_slice(&[a, b, e, a, e, d]);
        }
    }
    (positions, indices, uvs)
}

fn mean_delta(field: &[[f32; 3]]) -> ([f64; 3], usize, f64) {
    let mut sum = [0.0f64; 3];
    let mut moved = 0usize;
    let mut max_abs = 0.0f64;
    for f in field {
        let m = (f[0] as f64).hypot((f[1] as f64).hypot(f[2] as f64));
        if m > 0.0 {
            moved += 1;
            max_abs = max_abs.max(m);
            for k in 0..3 {
                sum[k] += f[k] as f64;
            }
        }
    }
    if moved > 0 {
        for k in 0..3 {
            sum[k] /= moved as f64;
        }
    }
    (sum, moved, max_abs)
}

#[test]
fn cured_strap_slip_field_is_non_empty_bounded_and_slips_down() {
    let d = cured_decl();
    // Declaration-level census: the falloff core (weight 1)
    // is populated inside the cured region, and no weight
    // exists outside it.
    let mut core = 0usize;
    let mut support = 0usize;
    for i in 0..=200 {
        for j in 0..=200 {
            let uv = [i as f64 / 200.0, j as f64 / 200.0];
            let w = falloff_weight(&d, uv);
            if w > 0.0 {
                support += 1;
                assert!(
                    uv[0] >= d.region_u[0] && uv[0] <= d.region_u[1]
                        && uv[1] >= d.region_v[0] && uv[1] <= d.region_v[1],
                    "weight outside the region at {uv:?}"
                );
                if w == 1.0 {
                    core += 1;
                }
            }
        }
    }
    assert!(support > 0, "cured field support is empty");
    assert!(core > 0, "cured field has no full-weight core");

    // Generated field over the canonical frame.
    let body = cube_body();
    let (positions, indices, uvs) = top_band_panel();
    let field = generate_field(&body, &positions, &indices, &uvs, &d, d.dir_uv, d.max_slide_m);
    let (mean, moved, max_abs) = mean_delta(&field);
    assert!(moved > 0, "cured field moves no vertices");
    assert!(
        max_abs <= d.max_slide_m + 1e-6,
        "slide exceeds the declared bound: {max_abs}"
    );
    assert!(mean[1] < 0.0, "cured slide must run downward, mean dY {}", mean[1]);
    assert!(mean[0] < 0.0, "cured slide must run down-slope (-u), mean dX {}", mean[0]);
    // No motion outside the region.
    for (i, f) in field.iter().enumerate() {
        if f.iter().any(|x| *x != 0.0) {
            assert!(falloff_weight(&d, uvs[i]) > 0.0, "motion outside the falloff support");
        }
    }

    // Planted control: the region-only flip (dir left at
    // [1.0, -0.35]) slides the same population UP — the
    // sign this gate exists to catch.
    let mut wrong = d.clone();
    wrong.dir_uv = [1.0, -0.35];
    let wrong_field = generate_field(
        &body,
        &positions,
        &indices,
        &uvs,
        &wrong,
        wrong.dir_uv,
        wrong.max_slide_m,
    );
    let (wrong_mean, wrong_moved, _) = mean_delta(&wrong_field);
    assert!(wrong_moved > 0, "control field must also be non-empty");
    assert!(
        wrong_mean[1] > 0.0,
        "control (region-only flip) must read upward, mean dY {}",
        wrong_mean[1]
    );
}
