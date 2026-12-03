// Garment state-effects S4 gates: the cling field, the
// Wet amount law, the wet->cling binding, and the
// material factor law with its censuses. The planted
// controls of PLAN S4 at unit scale: wet on a template
// with no wet block refuses GTM-STATE-WET; a doctored
// response fails the declaration census by name; a
// stamped dry factor that differs from the artefact's
// fails GWB-CHECK-WET-DRY; a cling census whose
// clearances did not shrink fails the dry state's table
// GWB-CHECK-STATE-ABSENT.

use std::collections::BTreeMap;

use garment_build::body::{BodySurface, CLASS_COUNT};
use garment_build::build::{PanelCensus, PanelShellPopulation};
use garment_build::instance::{Expect, Negatives, StateTable, TableEntry};
use garment_build::state::{
    displaced_positions, effective_morph_amounts, generate_cling_field, judge_populations,
    validate_amounts,
};
use garment_build::template::{StateAnatomy, WetDecl};
use garment_build::wet::{
    evaluate_factors, judge_declaration, judge_factors, resolve_response, DryFactors,
};
use serde_json::json;

const CLING: &str = "Grm_Swim_Cling";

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

fn wet_decl() -> WetDecl {
    WetDecl {
        darken: 0.62,
        roughness_hi: 1.0,
        roughness_lo: 0.3,
        cling_max: 0.6,
        translucency: 0.2,
        cling_channel: Some(CLING.to_string()),
    }
}

fn wet_anatomy() -> StateAnatomy {
    StateAnatomy {
        tears: Vec::new(),
        displacements: Vec::new(),
        fasteners: Vec::new(),
        wet: Some(wet_decl()),
    }
}

fn amounts(pairs: &[(&str, f64)]) -> BTreeMap<String, f64> {
    pairs.iter().map(|(k, v)| (k.to_string(), *v)).collect()
}

#[test]
fn cling_field_closes_the_gap_by_the_channel_value() {
    let body = cube_body();
    // One vertex 0.04 outside the +x face, one 0.02 inside it.
    let verts = vec![[0.09f32, 0.0, 0.0], [0.03f32, 0.0, 0.0]];
    let field = generate_cling_field(&body, &verts);
    assert!((field[0][0] - -0.04).abs() < 1e-6, "field {field:?}");
    assert!((field[1][0] - 0.02).abs() < 1e-6, "field {field:?}");
    let fields = vec![(CLING.to_string(), field)];
    for (value, want_out, want_in) in [(0.0, 0.04f64, -0.02f64), (0.6, 0.016, -0.008), (1.0, 0.0, 0.0)] {
        let out = displaced_positions(&verts, &fields, &amounts(&[(CLING, value)]));
        let clearance_out = out[0][0] as f64 - 0.05;
        let clearance_in = out[1][0] as f64 - 0.05;
        assert!(
            (clearance_out - want_out).abs() < 1e-6,
            "value {value}: outside clearance {clearance_out}, want {want_out}"
        );
        assert!(
            (clearance_in - want_in).abs() < 1e-6,
            "value {value}: inside clearance {clearance_in}, want {want_in}"
        );
    }
}

#[test]
fn wet_amount_law() {
    let anatomy = wet_anatomy();
    assert!(validate_amounts(&anatomy, &amounts(&[("Wet", 0.5)])).is_ok());
    assert!(validate_amounts(&anatomy, &amounts(&[(CLING, 0.6)])).is_ok());
    let err = validate_amounts(&anatomy, &amounts(&[("Wet", 1.5)])).unwrap_err();
    assert_eq!(err.code, "GTM-BOUND", "{err}");
    // The cling channel's bound is the wet block's cling_max.
    let err = validate_amounts(&anatomy, &amounts(&[(CLING, 0.9)])).unwrap_err();
    assert_eq!(err.code, "GTM-BOUND", "{err}");
    let err = validate_amounts(&anatomy, &amounts(&[("Grm_Nope", 0.5)])).unwrap_err();
    assert_eq!(err.code, "GTM-STATE-CHANNEL", "{err}");
    // Wet against an anatomy with no wet block refuses by name.
    let bare = StateAnatomy::default();
    let err = validate_amounts(&bare, &amounts(&[("Wet", 0.5)])).unwrap_err();
    assert_eq!(err.code, "GTM-STATE-WET", "{err}");
}

#[test]
fn wet_drives_cling_unless_the_cling_channel_is_named() {
    let anatomy = wet_anatomy();
    let driven = effective_morph_amounts(&anatomy, &amounts(&[("Wet", 1.0)]));
    assert_eq!(driven.get(CLING), Some(&0.6));
    let half = effective_morph_amounts(&anatomy, &amounts(&[("Wet", 0.5)]));
    assert_eq!(half.get(CLING), Some(&0.3));
    let explicit = effective_morph_amounts(&anatomy, &amounts(&[("Wet", 1.0), (CLING, 0.2)]));
    assert_eq!(explicit.get(CLING), Some(&0.2));
    // Wet itself is never a morph amount.
    assert!(!driven.contains_key("Wet"));
}

fn response() -> garment_build::wet::WetSlotResponse {
    let dry = vec![(
        "fabric".to_string(),
        DryFactors {
            albedo: [0.8, 0.6, 0.4, 1.0],
            roughness: 0.9,
            metallic: 0.1,
        },
    )];
    let slots = vec![("main".to_string(), "fabric".to_string())];
    resolve_response(&wet_decl(), &slots, &dry).remove(0)
}

#[test]
fn factor_law_endpoints_are_exact() {
    let r = response();
    assert_eq!(r.wet_roughness, 0.9 - (1.0 - 0.3));
    let at_zero = evaluate_factors(&r, 0.0);
    assert_eq!(at_zero.albedo, [0.8, 0.6, 0.4, 1.0]);
    assert_eq!(at_zero.roughness, 0.9);
    assert_eq!(at_zero.metallic, 0.1);
    assert_eq!(at_zero.transmission, 0.0);
    let at_one = evaluate_factors(&r, 1.0);
    assert_eq!(at_one.albedo, [0.8 * 0.62, 0.6 * 0.62, 0.4 * 0.62, 1.0]);
    assert_eq!(at_one.roughness, r.wet_roughness);
    assert_eq!(at_one.transmission, 0.2);
    let at_half = evaluate_factors(&r, 0.5);
    assert_eq!(at_half.roughness, 0.9 + (r.wet_roughness - 0.9) * 0.5);
    assert_eq!(at_half.transmission, 0.1);
}

#[test]
fn factor_census_controls() {
    let r = response();
    let dry = vec![(
        "fabric".to_string(),
        DryFactors {
            albedo: [0.8, 0.6, 0.4, 1.0],
            roughness: 0.9,
            metallic: 0.1,
        },
    )];
    assert!(judge_declaration(&wet_decl(), &[r.clone()]).is_empty());
    assert!(judge_factors(&[r.clone()], &dry).is_empty());

    // Planted: an inverted darken in the response (the
    // PLAN wrong-curve control) fails the declaration
    // census by name.
    let mut doctored = r.clone();
    doctored.darken = 1.0 / 0.62;
    let failures = judge_declaration(&wet_decl(), &[doctored]);
    assert!(
        failures.iter().any(|(code, _)| *code == "GWB-CHECK-WET-RANGE"),
        "{failures:?}"
    );

    // Planted: a wet roughness end off the declared span.
    let mut doctored = r.clone();
    doctored.wet_roughness = 0.45;
    let failures = judge_declaration(&wet_decl(), &[doctored]);
    assert!(
        failures.iter().any(|(code, _)| *code == "GWB-CHECK-WET-RANGE"),
        "{failures:?}"
    );

    // Planted: a stamped dry factor that is not the
    // artefact's fails GWB-CHECK-WET-DRY.
    let mut doctored = r.clone();
    doctored.dry_roughness = 0.5;
    let failures = judge_factors(&[doctored], &dry);
    assert!(
        failures.iter().any(|(code, _)| *code == "GWB-CHECK-WET-DRY"),
        "{failures:?}"
    );

    // Planted: a response naming a style the artefact
    // does not carry fails GWB-CHECK-WET-DECL.
    let mut doctored = r.clone();
    doctored.style = "ghost".to_string();
    let failures = judge_factors(&[doctored], &dry);
    assert!(
        failures.iter().any(|(code, _)| *code == "GWB-CHECK-WET-DECL"),
        "{failures:?}"
    );
}

#[test]
fn cling_census_against_the_dry_table_fails_absent() {
    // The PLAN cling control at judge scale: the worn
    // (dry) table declares the contact the dry geometry
    // produces; the cling-shrunk census no longer reaches
    // the declared envelope, so the contact is absent.
    let table = StateTable {
        state: "worn".to_string(),
        entries: vec![TableEntry {
            panel: "front_panel".to_string(),
            shell: "Torso".to_string(),
            expect: Expect::Contact {
                depth_m: [-0.030, -0.024],
                negatives: Negatives::Nonzero,
            },
        }],
    };
    let census = |negatives: usize, worst: f64| {
        vec![PanelCensus {
            panel: "front_panel".to_string(),
            samples: 100,
            populations: vec![PanelShellPopulation {
                shell: "Seed_Body_Torso".to_string(),
                negatives,
                worst_m: worst,
            }],
        }]
    };
    let dry = judge_populations(&census(62, -0.0275), &table);
    assert!(dry.failures.is_empty(), "{:?}", dry.failures);
    let wet = judge_populations(&census(45, -0.0192), &table);
    assert!(
        wet.failures
            .iter()
            .any(|(code, _)| *code == "GWB-CHECK-STATE-ABSENT"),
        "{:?}",
        wet.failures
    );
}
