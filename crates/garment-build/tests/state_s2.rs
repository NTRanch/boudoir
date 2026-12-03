// Garment state-effects S2 gates: the surface-slide field,
// the G4-S judge, and the amount law. The judge controls
// are the planted controls of PLAN S2 at unit scale — a
// declared contact the geometry does not produce fails
// GWB-CHECK-STATE-ABSENT, a contact deeper than its
// envelope fails GWB-CHECK-STATE-ENVELOPE, an undeclared
// negative population fails as today's G4.

use std::collections::BTreeMap;

use garment_build::body::{BodySurface, CLASS_COUNT};
use garment_build::build::{PanelCensus, PanelShellPopulation};
use garment_build::instance::{Expect, Negatives, StateTable, TableEntry};
use garment_build::state::{
    displaced_positions, falloff_weight, generate_field, judge_populations, validate_amounts,
};
use garment_build::template::{DisplacementDecl, StateAnatomy};
use serde_json::json;

fn decl() -> DisplacementDecl {
    DisplacementDecl {
        channel: "Grm_Panel_Aside".to_string(),
        panel: "panel".to_string(),
        region_u: [0.5, 1.0],
        region_v: [0.0, 1.0],
        field_kind: "surface_slide".to_string(),
        dir_uv: [1.0, 0.0],
        max_slide_m: 0.01,
        falloff: "smooth".to_string(),
    }
}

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
    // Outward-wound triangles.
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

/// A 5x3 grid panel floating 0.01 above the cube's top
/// face; u runs along +x, v along +y.
fn grid_panel() -> (Vec<[f32; 3]>, Vec<u32>, Vec<[f64; 2]>) {
    let mut positions = Vec::new();
    let mut uvs = Vec::new();
    for r in 0..3 {
        for c in 0..5 {
            let x = -0.04 + 0.02 * c as f32;
            let y = -0.02 + 0.02 * r as f32;
            positions.push([x, y, 0.06]);
            uvs.push([c as f64 / 4.0, r as f64 / 2.0]);
        }
    }
    let mut indices = Vec::new();
    for r in 0..2u32 {
        for c in 0..4u32 {
            let a = r * 5 + c;
            let b = a + 1;
            let d = a + 5;
            let e = d + 1;
            indices.extend_from_slice(&[a, b, e, a, e, d]);
        }
    }
    (positions, indices, uvs)
}

#[test]
fn falloff_ramps_from_the_region_edge() {
    let d = decl();
    assert_eq!(falloff_weight(&d, [0.4, 0.5]), 0.0, "outside the region");
    assert_eq!(falloff_weight(&d, [0.75, 0.5]), 1.0, "quarter-span core");
    let mid = falloff_weight(&d, [0.5625, 0.5]);
    assert!((mid - 0.5).abs() < 1e-9, "smoothstep midpoint: {mid}");
}

#[test]
fn slide_field_moves_along_the_surface_and_nowhere_else() {
    let body = cube_body();
    let (positions, indices, uvs) = grid_panel();
    let d = decl();
    let field = generate_field(&body, &positions, &indices, &uvs, &d, d.dir_uv, d.max_slide_m);
    // Vertex 7: u = 0.5 is the region's left edge (weight 0
    // on the u axis) — no motion.
    assert_eq!(field[7], [0.0, 0.0, 0.0]);
    // Vertex 2 (u = 0.5, v = 0): also on the edge.
    assert_eq!(field[2], [0.0, 0.0, 0.0]);
    // Vertex 8: u = 0.75, v = 0.5 — full weight, slides
    // +x by max_slide_m, staying on the surface plane.
    let d8 = field[8];
    assert!((d8[0] - 0.01).abs() < 0.001, "slide distance: {d8:?}");
    assert!(d8[1].abs() < 0.001, "no lateral drift: {d8:?}");
    assert!(d8[2].abs() < 0.001, "clearance preserved: {d8:?}");
    // Every delta is finite.
    for f in &field {
        assert!(f.iter().all(|x| x.is_finite()));
    }
}

#[test]
fn displaced_positions_are_linear_in_the_amount() {
    let base = vec![[0.0f32, 0.0, 0.0], [1.0, 0.0, 0.0]];
    let field = vec![[0.02f32, 0.0, 0.0], [0.0, 0.04, 0.0]];
    let fields = vec![("Grm_X".to_string(), field)];
    let mut amounts = BTreeMap::new();
    amounts.insert("Grm_X".to_string(), 0.5);
    let out = displaced_positions(&base, &fields, &amounts);
    assert!((out[0][0] - 0.01).abs() < 1e-7);
    assert!((out[1][1] - 0.02).abs() < 1e-7);
    let mut zero = BTreeMap::new();
    zero.insert("Grm_X".to_string(), 0.0);
    assert_eq!(displaced_positions(&base, &fields, &zero), base);
}

fn census_with(panel: &str, shell: &str, negatives: usize, worst: f64) -> Vec<PanelCensus> {
    vec![PanelCensus {
        panel: panel.to_string(),
        samples: 100,
        populations: vec![PanelShellPopulation {
            shell: shell.to_string(),
            negatives,
            worst_m: worst,
        }],
    }]
}

fn table(expect: Expect) -> StateTable {
    StateTable {
        state: "displaced".to_string(),
        entries: vec![TableEntry {
            panel: "front_panel".to_string(),
            shell: "Pelvis".to_string(),
            expect,
        }],
    }
}

fn contact() -> Expect {
    Expect::Contact {
        depth_m: [-0.006, -0.0002],
        negatives: Negatives::Nonzero,
    }
}

#[test]
fn g4s_contact_in_envelope_passes() {
    let v = judge_populations(
        &census_with("front_panel", "Seed_Body_Pelvis", 40, -0.003),
        &table(contact()),
    );
    assert!(v.failures.is_empty(), "{:?}", v.failures);
}

#[test]
fn g4s_declared_contact_that_does_not_occur_fails_absent() {
    // No population at all.
    let v = judge_populations(&[], &table(contact()));
    assert_eq!(v.failures.len(), 1);
    assert_eq!(v.failures[0].0, "GWB-CHECK-STATE-ABSENT");
    // A population shallower than the envelope is the same
    // failure — contact failing in the shallow direction.
    let v = judge_populations(
        &census_with("front_panel", "Seed_Body_Pelvis", 3, -0.0001),
        &table(contact()),
    );
    assert_eq!(v.failures[0].0, "GWB-CHECK-STATE-ABSENT");
}

#[test]
fn g4s_contact_deeper_than_the_envelope_fails_envelope() {
    let v = judge_populations(
        &census_with("front_panel", "Seed_Body_Pelvis", 9, -0.008),
        &table(contact()),
    );
    assert_eq!(v.failures[0].0, "GWB-CHECK-STATE-ENVELOPE");
}

#[test]
fn g4s_void_and_clear_and_undeclared_populations_fail() {
    let pop = census_with("front_panel", "Seed_Body_Pelvis", 5, -0.001);
    let v = judge_populations(&pop, &table(Expect::Void));
    assert_eq!(v.failures[0].0, "GWB-CHECK-STATE-VOID");
    let v = judge_populations(&pop, &table(Expect::Clear));
    assert_eq!(v.failures[0].0, "GWB-CHECK-DENSIFIED");
    // Undeclared: an empty table defaults the pair to clear.
    let empty = StateTable {
        state: "displaced".to_string(),
        entries: Vec::new(),
    };
    let v = judge_populations(&pop, &empty);
    assert_eq!(v.failures[0].0, "GWB-CHECK-DENSIFIED");
}

#[test]
fn g4s_contact_with_zero_negatives_declared_but_read_fails() {
    let zero = Expect::Contact {
        depth_m: [-0.006, -0.0002],
        negatives: Negatives::Zero,
    };
    let v = judge_populations(
        &census_with("front_panel", "Seed_Body_Pelvis", 2, -0.001),
        &table(zero),
    );
    assert_eq!(v.failures[0].0, "GWB-CHECK-STATE-ENVELOPE");
}

#[test]
fn amount_law_refuses_undeclared_channels_and_out_of_range_amounts() {
    let anatomy = StateAnatomy {
        tears: Vec::new(),
        displacements: vec![decl()],
        fasteners: Vec::new(),
        wet: None,
    };
    let mut ok = BTreeMap::new();
    ok.insert("Grm_Panel_Aside".to_string(), 0.5);
    assert!(validate_amounts(&anatomy, &ok).is_ok());
    let mut swapped = BTreeMap::new();
    swapped.insert("Grm_OtherGarments_Channel".to_string(), 0.5);
    let e = validate_amounts(&anatomy, &swapped).unwrap_err();
    assert_eq!(e.code, "GTM-STATE-CHANNEL");
    let mut over = BTreeMap::new();
    over.insert("Grm_Panel_Aside".to_string(), 1.5);
    let e = validate_amounts(&anatomy, &over).unwrap_err();
    assert_eq!(e.code, "GTM-BOUND");
}

#[test]
fn slide_field_never_exceeds_the_declared_slide_distance() {
    // A panel through the cube's middle: its vertices rest
    // deep inside the shell, where the re-projection step
    // can overshoot. The realised delta still honours the
    // declaration's bound, per vertex, at every weight.
    let body = cube_body();
    let mut positions = Vec::new();
    let mut uvs = Vec::new();
    for r in 0..3 {
        for c in 0..5 {
            positions.push([-0.04 + 0.02 * c as f32, -0.02 + 0.02 * r as f32, 0.0]);
            uvs.push([c as f64 / 4.0, r as f64 / 2.0]);
        }
    }
    let mut indices = Vec::new();
    for r in 0..2u32 {
        for c in 0..4u32 {
            let a = r * 5 + c;
            indices.extend_from_slice(&[a, a + 1, a + 6, a, a + 6, a + 5]);
        }
    }
    let d = decl();
    let field = generate_field(&body, &positions, &indices, &uvs, &d, d.dir_uv, d.max_slide_m);
    for (f, uv) in field.iter().zip(uvs.iter()) {
        let len = (f[0] * f[0] + f[1] * f[1] + f[2] * f[2]).sqrt() as f64;
        let bound = falloff_weight(&d, *uv) * d.max_slide_m;
        assert!(
            len <= bound + 1e-6,
            "delta {len} exceeds weighted bound {bound} at uv {uv:?}"
        );
        assert!(f.iter().all(|x| x.is_finite()));
    }
}
