//! Garment state-effects S5 (tearing) — construction unit
//! battery: the deterministic split on a synthetic grid
//! panel, the profile/hash laws, and the refusal idiom.
//! The end-to-end gates (twin-run, monotonicity, planted
//! controls on the real fixtures) run in the S5 seat
//! harness; this file pins the construction's arithmetic.

use std::collections::HashMap;

use garment_build::tear::{
    apply_tear, fray_hash01, judge_tear, measure_tear, profile, validate_tear, TearRequest,
};
use garment_build::template::{StateAnatomy, TearDecl};

/// A 21x21 grid panel in the z=0 plane: vertex (i, j) at
/// (i/20, j/20, 0), frac (i/20, j/20), normal +z.
fn grid_panel() -> (Vec<[f32; 3]>, Vec<[f32; 3]>, Vec<u32>, HashMap<usize, [f32; 2]>) {
    let n = 21usize;
    let mut verts = Vec::new();
    let mut normals = Vec::new();
    let mut fracs = HashMap::new();
    for j in 0..n {
        for i in 0..n {
            let idx = j * n + i;
            verts.push([i as f32 / 20.0, j as f32 / 20.0, 0.0]);
            normals.push([0.0, 0.0, 1.0]);
            fracs.insert(idx, [i as f32 / 20.0, j as f32 / 20.0]);
        }
    }
    let mut indices = Vec::new();
    for j in 0..n - 1 {
        for i in 0..n - 1 {
            let a = (j * n + i) as u32;
            let b = a + 1;
            let c = a + n as u32 + 1;
            let d = a + n as u32;
            indices.extend_from_slice(&[a, b, c, a, c, d]);
        }
    }
    (verts, normals, indices, fracs)
}

fn decl() -> TearDecl {
    TearDecl {
        id: "tear_test".to_string(),
        panel: "panel".to_string(),
        line: vec![[0.5, 0.2], [0.5, 0.8]],
        lip_lift_m: 0.004,
        fray_m: 0.0015,
    }
}

#[test]
fn profile_law() {
    assert_eq!(profile(0.0, 1.0), 0.0);
    assert!((profile(0.5, 1.0) - 1.0).abs() < 1e-12);
    assert_eq!(profile(1.0, 1.0), 0.0);
    assert_eq!(profile(0.75, 0.5), 0.0);
    assert_eq!(profile(0.3, 0.0), 0.0);
}

#[test]
fn fray_hash_is_pure_and_bounded() {
    let a = fray_hash01("freeze-a", "tear_test", 42);
    let b = fray_hash01("freeze-a", "tear_test", 42);
    assert_eq!(a, b);
    assert!((0.0..1.0).contains(&a));
    assert_ne!(a, fray_hash01("freeze-a", "tear_test", 43));
    assert_ne!(a, fray_hash01("freeze-b", "tear_test", 42));
}

#[test]
fn validate_tear_refusals() {
    let anatomy = StateAnatomy {
        tears: vec![decl()],
        displacements: Vec::new(),
        fasteners: Vec::new(),
        wet: None,
    };
    let undeclared = validate_tear(
        &anatomy,
        &TearRequest {
            id: "tear_nope".to_string(),
            extent: 0.5,
        },
    );
    assert_eq!(undeclared.unwrap_err().code, "GTM-STATE-TEAR");
    let over = validate_tear(
        &anatomy,
        &TearRequest {
            id: "tear_test".to_string(),
            extent: 1.5,
        },
    );
    assert_eq!(over.unwrap_err().code, "GTM-BOUND");
}

#[test]
fn construction_on_grid() {
    let (mut verts, normals, mut indices, fracs) = grid_panel();
    let order: Vec<usize> = (0..verts.len()).collect();
    let d = decl();
    let outcome = apply_tear(&d, 1.0, "freeze-a", &mut verts, &normals, &mut indices, &order, &fracs)
        .expect("construction");
    // The spine runs along the u=0.5 column between v=0.2
    // and 0.8: the 13 column vertices (grid rows j=4..=16)
    // plus the split vertices where the line crosses the
    // grid's diagonal edges.
    assert!(outcome.measures.separated_vertices >= 13);
    // Separation peaks at the declared lip lift.
    assert!(
        (outcome.measures.max_separation_m - 0.004).abs() < 1e-6,
        "max separation {}",
        outcome.measures.max_separation_m
    );
    assert!(
        outcome.measures.worst_separation_err_m < 1e-6,
        "separation err {}",
        outcome.measures.worst_separation_err_m
    );
    assert!(outcome.measures.max_fray_m <= 0.0015 + 1e-9);
    assert!(outcome.measures.max_fray_m > 0.0);
    assert_eq!(outcome.measures.void_covered, 0);
    assert!(outcome.measures.void_samples > 0);
    let failures = judge_tear(&d, 1.0, &outcome.measures);
    assert!(failures.is_empty(), "{failures:?}");
    // Deterministic: a twin construction is byte-identical.
    let (mut verts2, normals2, mut indices2, fracs2) = grid_panel();
    let outcome2 = apply_tear(&d, 1.0, "freeze-a", &mut verts2, &normals2, &mut indices2, &order, &fracs2)
        .expect("twin construction");
    assert_eq!(verts, verts2);
    assert_eq!(indices, indices2);
    assert_eq!(
        outcome.measures.max_separation_m,
        outcome2.measures.max_separation_m
    );
}

#[test]
fn extent_monotonicity_on_grid() {
    let d = decl();
    let mut last_count = 0usize;
    let mut last_arc = 0.0f64;
    let mut last_sep = 0.0f64;
    for extent in [0.25, 0.5, 0.75, 1.0] {
        let (mut verts, normals, mut indices, fracs) = grid_panel();
        let order: Vec<usize> = (0..verts.len()).collect();
        let outcome = apply_tear(&d, extent, "freeze-a", &mut verts, &normals, &mut indices, &order, &fracs)
            .expect("construction");
        assert!(outcome.measures.separated_vertices >= last_count);
        assert!(outcome.measures.separated_arc_m >= last_arc - 1e-12);
        assert!(outcome.measures.max_separation_m >= last_sep - 1e-9);
        last_count = outcome.measures.separated_vertices;
        last_arc = outcome.measures.separated_arc_m;
        last_sep = outcome.measures.max_separation_m;
    }
    assert!(last_count > 1);
}

#[test]
fn void_control_untorn_panel_fails() {
    // The planted control at unit scale: measure the
    // UNTORN grid against the tear's spine — the exposed
    // region still carries garment samples, so the void
    // population must fail by name.
    let (mut verts, normals, mut indices, fracs) = grid_panel();
    let order: Vec<usize> = (0..verts.len()).collect();
    let d = decl();
    let outcome = apply_tear(&d, 1.0, "freeze-a", &mut verts, &normals, &mut indices, &order, &fracs)
        .expect("construction");
    let (verts0, _n, indices0, _f) = grid_panel();
    let tris: Vec<[[f32; 3]; 3]> = indices0
        .chunks_exact(3)
        .map(|t| {
            [
                verts0[t[0] as usize],
                verts0[t[1] as usize],
                verts0[t[2] as usize],
            ]
        })
        .collect();
    let measures = measure_tear(&d, 1.0, &outcome.spine, &verts0, &tris);
    let failures = judge_tear(&d, 1.0, &measures);
    assert!(
        failures.iter().any(|(code, _)| *code == "GWB-CHECK-STATE-VOID"),
        "untorn panel must fail the void population by name: {failures:?}"
    );
}
