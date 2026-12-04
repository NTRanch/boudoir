// Garment state-effects S2: builder-generated displacement
// morphs + the G4-S census (DESIGN.md §2/§5 of the garment
// state-effects programme; PLAN.md tranche S2).
//
// A displacement channel is a panel-space field declaration
// in `garment-template/2`'s `state_anatomy`. The builder turns
// it into a `Grm_` morph target by the SURFACE-SLIDE SOLVE:
// every vertex in the declared region slides over the body
// surface — its signed clearance preserved, its direction the
// panel Jacobian applied to the declared (du, dv) — by the
// falloff-weighted slide distance. No free-form vertex pushes:
// a morph this builder emits is a field evaluation, and the
// field is the declaration (L-230's corollary: displacement is
// authored against the posed body by declaration, never by
// hand-moving built vertices into a state the declaration
// does not describe).
//
// The slide solve runs on the BUILT vertex set (post
// STRIP-REFINE), so builder-inserted vertices carry morph
// deltas exactly like drafted ones — the strip population
// L-230 named is inside the solve by construction.
//
// G4-S (DESIGN §5): per (panel, shell, state) the instance
// table declares `clear` / `contact` / `void`; undeclared
// defaults to the worn `clear` bar. `contact` fails BOTH
// directions: a population shallower than the declared
// envelope (or absent) fails GWB-CHECK-STATE-ABSENT; deeper
// fails GWB-CHECK-STATE-ENVELOPE. The census measure is the
// per-shell one (L-221): a densified sample is inside a shell
// iff its closest-triangle signed distance to that shell is
// negative AND its generalized winding number against the
// shell exceeds one half.

use std::collections::BTreeMap;

use serde_json::{json, Value};

use crate::body::{dot, BodySurface};
use crate::build::{measure_signed_clearance, PanelCensus};
use crate::error::{GwbError, GwbResult};
use crate::instance::{Expect, Negatives, StateTable};
use crate::template::{DisplacementDecl, StateAnatomy};

/// Projection steps of the slide solve. Each step moves a
/// quarter of the vertex's slide distance along the body
/// tangent plane, then re-projects onto the surface at the
/// vertex's original signed clearance.
const SLIDE_STEPS: usize = 4;

/// What a state build was asked to produce: the instance
/// state being built, its G4-S table, the channel amounts
/// (absent channel = 0.0), and the template anatomy the
/// channels are declared in.
pub struct StateRequest {
    pub state_name: String,
    pub table: StateTable,
    pub amounts: BTreeMap<String, f64>,
    pub anatomy: StateAnatomy,
    /// The template's material (slot, style) pairs, for
    /// resolving the wet response per slot (S4).
    pub wet_slots: Vec<(String, String)>,
    /// The tear request, when the build tears (S5): a
    /// declared tear id and its extent. Extent 0 (or no
    /// request) leaves the build untorn, byte for byte.
    pub tear: Option<crate::tear::TearRequest>,
    /// The base template's freeze — the fray hash's
    /// template input and the tear stamp's pin (S5).
    pub template_freeze: String,
}

/// The wet arm of a state build's outcome (S4): the
/// wet amount the build was invoked with, the resolved
/// per-style response, the factor set evaluated at that
/// amount, and the cling channel's effective value when
/// the wet scalar drove it (wet x cling_max).
pub struct WetBuildOutcome {
    pub amount: f64,
    pub slots: Vec<crate::wet::WetSlotResponse>,
    pub factors: Vec<(String, crate::wet::WetFactors)>,
    pub cling_value: Option<f64>,
}

/// The outcome of a state build, for the CLI surface: which
/// channels were emitted as morph targets (empty when every
/// amount is zero — the build is then the stateless build,
/// byte for byte), and the G4-S census rows.
pub struct StateBuildOutcome {
    pub state_name: String,
    pub emitted_channels: Vec<String>,
    pub census_rows: Vec<Value>,
    /// The wet outcome, present when the build named the
    /// Wet channel with a nonzero amount (S4).
    pub wet: Option<WetBuildOutcome>,
    /// The tear outcome, present when the build tore at
    /// extent > 0 (S5).
    pub tear: Option<crate::tear::TearBuildOutcome>,
}

/// The `smooth` falloff weight of one panel-space point
/// against a displacement declaration: the product over the
/// two axes of a smoothstep ramp from the region edge to a
/// quarter of the region's span inward. Zero outside the
/// region; one at and inside the quarter-span core.
pub fn falloff_weight(decl: &DisplacementDecl, uv: [f64; 2]) -> f64 {
    fn axis(x: f64, range: [f64; 2]) -> f64 {
        let span = range[1] - range[0];
        // A hair of tolerance at the boundary: consumers
        // that un-map atlas UVs back to fractions land a
        // few ulps outside [0, 1] on the boundary rows,
        // which are the region's edge, not outside it.
        if x < range[0] - 1e-6 || x > range[1] + 1e-6 || span <= 0.0 {
            return 0.0;
        }
        let x = x.clamp(range[0], range[1]);
        let edge = ((x - range[0]).min(range[1] - x) / (0.25 * span)).clamp(0.0, 1.0);
        edge * edge * (3.0 - 2.0 * edge)
    }
    axis(uv[0], decl.region_u) * axis(uv[1], decl.region_v)
}

/// Per-vertex panel Jacobians (dp/du, dp/dv) from the panel
/// mesh's own triangles: for each incident triangle the
/// UV-to-position map's gradient, averaged. The u axis is
/// circular on wrap panels, so a triangle straddling the
/// u = 0/1 seam has its u coordinates unwrapped toward the
/// shared vertex before the gradient is taken.
fn panel_jacobians(
    positions: &[[f32; 3]],
    indices: &[u32],
    uvs: &[[f64; 2]],
) -> Vec<([f64; 3], [f64; 3])> {
    let mut acc = vec![([0.0f64; 3], [0.0f64; 3], 0usize); positions.len()];
    for tri in indices.chunks_exact(3) {
        let (a, b, c) = (tri[0] as usize, tri[1] as usize, tri[2] as usize);
        let pa = positions[a];
        let unwrap = |i: usize| -> [f64; 2] {
            let mut u = uvs[i][0];
            let anchor = uvs[a][0];
            while u - anchor > 0.5 {
                u -= 1.0;
            }
            while anchor - u > 0.5 {
                u += 1.0;
            }
            [u, uvs[i][1]]
        };
        let (ua, ub, uc) = (unwrap(a), unwrap(b), unwrap(c));
        let (du1, dv1) = (ub[0] - ua[0], ub[1] - ua[1]);
        let (du2, dv2) = (uc[0] - ua[0], uc[1] - ua[1]);
        let det = du1 * dv2 - du2 * dv1;
        if det.abs() < 1e-12 {
            continue;
        }
        let pb = positions[b];
        let pc = positions[c];
        let e1 = [
            (pb[0] - pa[0]) as f64,
            (pb[1] - pa[1]) as f64,
            (pb[2] - pa[2]) as f64,
        ];
        let e2 = [
            (pc[0] - pa[0]) as f64,
            (pc[1] - pa[1]) as f64,
            (pc[2] - pa[2]) as f64,
        ];
        let dpu = [
            (e1[0] * dv2 - e2[0] * dv1) / det,
            (e1[1] * dv2 - e2[1] * dv1) / det,
            (e1[2] * dv2 - e2[2] * dv1) / det,
        ];
        let dpv = [
            (e2[0] * du1 - e1[0] * du2) / det,
            (e2[1] * du1 - e1[1] * du2) / det,
            (e2[2] * du1 - e1[2] * du2) / det,
        ];
        for i in [a, b, c] {
            acc[i].0 = [
                acc[i].0[0] + dpu[0],
                acc[i].0[1] + dpu[1],
                acc[i].0[2] + dpu[2],
            ];
            acc[i].1 = [
                acc[i].1[0] + dpv[0],
                acc[i].1[1] + dpv[1],
                acc[i].1[2] + dpv[2],
            ];
            acc[i].2 += 1;
        }
    }
    acc.iter()
        .map(|&(su, sv, n)| {
            if n == 0 {
                ([0.0; 3], [0.0; 3])
            } else {
                let k = 1.0 / n as f64;
                (
                    [su[0] * k, su[1] * k, su[2] * k],
                    [sv[0] * k, sv[1] * k, sv[2] * k],
                )
            }
        })
        .collect()
}

/// The unit displacement field of one channel over one panel
/// mesh: `positions`/`indices`/`uvs` are the panel's built
/// vertices (any consistent ordering), the declaration gives
/// region, direction, slide distance and falloff. Returns one
/// delta per input vertex — the amount-1.0 morph field. This
/// is the surface-slide solve; it is shared verbatim by the
/// builder (which feeds it the built panel set) and the
/// `state-fit` hand surface (which fits declarations against
/// it).
pub fn generate_field(
    body: &BodySurface,
    positions: &[[f32; 3]],
    indices: &[u32],
    uvs: &[[f64; 2]],
    decl: &DisplacementDecl,
    dir_uv: [f64; 2],
    max_slide_m: f64,
) -> Vec<[f32; 3]> {
    let jacobians = panel_jacobians(positions, indices, uvs);
    // Active vertices: positive falloff weight, a usable
    // Jacobian direction. Everything else stays at delta 0.
    let mut active: Vec<usize> = Vec::new();
    let mut dirs: Vec<[f64; 3]> = Vec::new();
    let mut dists: Vec<f64> = Vec::new();
    for (i, &uv) in uvs.iter().enumerate() {
        let w = falloff_weight(decl, uv);
        if w <= 0.0 {
            continue;
        }
        let (ju, jv) = jacobians[i];
        let d = [
            ju[0] * dir_uv[0] + jv[0] * dir_uv[1],
            ju[1] * dir_uv[0] + jv[1] * dir_uv[1],
            ju[2] * dir_uv[0] + jv[2] * dir_uv[1],
        ];
        let len = dot(d, d).sqrt();
        if len < 1e-12 {
            continue;
        }
        active.push(i);
        dirs.push([d[0] / len, d[1] / len, d[2] / len]);
        dists.push(w * max_slide_m);
    }
    let mut out = vec![[0f32; 3]; positions.len()];
    if active.is_empty() {
        return out;
    }
    let origins: Vec<[f32; 3]> = active.iter().map(|&i| positions[i]).collect();
    let base = measure_signed_clearance(&origins, body);
    let rest: Vec<f64> = base.iter().map(|s| s.signed_m).collect();
    let mut cur: Vec<[f64; 3]> = origins
        .iter()
        .map(|p| [p[0] as f64, p[1] as f64, p[2] as f64])
        .collect();
    for _ in 0..SLIDE_STEPS {
        let cur32: Vec<[f32; 3]> = cur
            .iter()
            .map(|p| [p[0] as f32, p[1] as f32, p[2] as f32])
            .collect();
        let samples = measure_signed_clearance(&cur32, body);
        let mut next: Vec<[f64; 3]> = Vec::with_capacity(cur.len());
        for (k, p) in cur.iter().enumerate() {
            let n = samples[k].normal;
            let d = dirs[k];
            let dn = dot(d, n);
            let mut t = [d[0] - n[0] * dn, d[1] - n[1] * dn, d[2] - n[2] * dn];
            let tl = dot(t, t).sqrt();
            if tl < 1e-9 {
                next.push(*p);
                continue;
            }
            t = [t[0] / tl, t[1] / tl, t[2] / tl];
            let step = dists[k] / SLIDE_STEPS as f64;
            next.push([p[0] + t[0] * step, p[1] + t[1] * step, p[2] + t[2] * step]);
        }
        let next32: Vec<[f32; 3]> = next
            .iter()
            .map(|p| [p[0] as f32, p[1] as f32, p[2] as f32])
            .collect();
        let landed = measure_signed_clearance(&next32, body);
        for (k, p) in next.iter().enumerate() {
            let s = &landed[k];
            let nl = dot(s.normal, s.normal).sqrt();
            if nl < 0.5 {
                cur[k] = *p;
            } else {
                cur[k] = [
                    s.closest[0] + s.normal[0] * rest[k],
                    s.closest[1] + s.normal[1] * rest[k],
                    s.closest[2] + s.normal[2] * rest[k],
                ];
            }
        }
    }
    for (k, &i) in active.iter().enumerate() {
        let o = origins[k];
        let mut d = [
            cur[k][0] - o[0] as f64,
            cur[k][1] - o[1] as f64,
            cur[k][2] - o[2] as f64,
        ];
        // The declaration's bound is hard: max_slide_m is
        // the slide distance at full weight. A vertex whose
        // rest position sits deep inside a shell (a declared
        // contact population) re-projects onto its closest
        // triangle each step, and that projection can carry
        // it further than the slide itself travelled; the
        // realised delta is clamped to the vertex's own
        // weighted distance, direction preserved. The census
        // measures the clamped field, never the raw path.
        let len = dot(d, d).sqrt();
        if len > dists[k] && len > 0.0 {
            let s = dists[k] / len;
            d = [d[0] * s, d[1] * s, d[2] * s];
        }
        out[i] = [d[0] as f32, d[1] as f32, d[2] as f32];
    }
    out
}

/// The cling unit field (S4, DESIGN §3.2 term 2): the
/// full-closure field — every vertex's offset to its
/// closest point on the body surface. The cling
/// channel's VALUE is the closure fraction (its declared
/// bounds are [0, cling_max] in the anatomy's channel
/// list), so the emitted morph is this field and the
/// channel value scales it, exactly as a displacement's
/// unit field is scaled by its amount: at value v a
/// vertex at signed clearance c sits at (1 - v) * c —
/// outside vertices move in, penetrating vertices move
/// out toward the surface, and no vertex crosses the
/// surface at any value in [0, 1]. One field over the
/// whole built vertex set: welded seam vertices are one
/// vertex here and move once. Deterministic: the
/// clearance measurement reduces candidates by
/// (distance, triangle index).
pub fn generate_cling_field(
    body: &crate::body::BodySurface,
    verts: &[[f32; 3]],
) -> Vec<[f32; 3]> {
    crate::build::measure_signed_clearance(verts, body)
        .iter()
        .zip(verts.iter())
        .map(|(sample, v)| {
            [
                (sample.closest[0] - v[0] as f64) as f32,
                (sample.closest[1] - v[1] as f64) as f32,
                (sample.closest[2] - v[2] as f64) as f32,
            ]
        })
        .collect()
}

/// The morph amounts a state request's channel amounts
/// drive (S4): the displacement channels and the cling
/// channel, with the Wet scalar resolved into the cling
/// channel when the cling channel is not named itself —
/// the binding law is that Wet drives cling at
/// wet x cling_max unless the instance names the cling
/// channel explicitly. The Wet scalar itself is not a
/// morph amount: it drives material factors (crate::wet)
/// and, through this function, the cling morph. Build
/// and check share this derivation, so the artefact a
/// build emits and the artefact a check reconstructs
/// are the same function of the same amounts.
pub fn effective_morph_amounts(
    anatomy: &StateAnatomy,
    amounts: &BTreeMap<String, f64>,
) -> BTreeMap<String, f64> {
    let mut out: BTreeMap<String, f64> = BTreeMap::new();
    for (name, &amount) in amounts {
        if name == crate::wet::WET_CHANNEL {
            continue;
        }
        if anatomy.displacement(name).is_some() || anatomy.is_cling_channel(name) {
            out.insert(name.clone(), amount);
        }
    }
    if let (Some(wet_decl), Some(cling)) = (&anatomy.wet, anatomy.cling_channel_name()) {
        if !out.contains_key(cling) {
            if let Some(&w) = amounts.get(crate::wet::WET_CHANNEL) {
                out.insert(cling.to_string(), w * wet_decl.cling_max);
            }
        }
    }
    out
}

/// Positions of a garment under a set of channel amounts:
/// base + Σ amount × unit field, per channel. The morph
/// linearity gate (PLAN S2) is this function's definition —
/// the amount-0.5 field is exactly half the amount-1.0 field.
pub fn displaced_positions(
    verts: &[[f32; 3]],
    unit_fields: &[(String, Vec<[f32; 3]>)],
    amounts: &BTreeMap<String, f64>,
) -> Vec<[f32; 3]> {
    let mut out = verts.to_vec();
    for (channel, field) in unit_fields {
        let amount = amounts.get(channel).copied().unwrap_or(0.0);
        if amount == 0.0 {
            continue;
        }
        for (o, d) in out.iter_mut().zip(field.iter()) {
            o[0] += (d[0] as f64 * amount) as f32;
            o[1] += (d[1] as f64 * amount) as f32;
            o[2] += (d[2] as f64 * amount) as f32;
        }
    }
    out
}

/// Shell-name matching between an instance table row and a
/// body part: the table names the anatomy (`Pelvis`), the
/// body names its parts (`Seed_Body_Pelvis`); a row matches a
/// part on equality or containment, the convention the
/// draft's dip shells already use.
pub fn shell_matches(table_shell: &str, part_name: &str) -> bool {
    part_name == table_shell || part_name.contains(table_shell)
}

/// The G4-S verdict: failures as (code, detail) pairs — a
/// build or check refuses on the first — and the census rows
/// the fit report and CLI surfaces carry.
pub struct G4sVerdict {
    pub failures: Vec<(&'static str, String)>,
    pub rows: Vec<Value>,
}

/// Judge per-panel shell populations against one state's
/// table (DESIGN §5). Pure: the census is measured elsewhere,
/// so the planted controls exercise this function directly.
pub fn judge_populations(census: &[PanelCensus], table: &StateTable) -> G4sVerdict {
    let mut failures: Vec<(&'static str, String)> = Vec::new();
    let mut rows: Vec<Value> = Vec::new();
    let mut fail = |code: &'static str,
                    detail: String,
                    failures: &mut Vec<(&'static str, String)>| {
        failures.push((code, detail));
    };
    // Declared rows first: every declaration is judged,
    // including contacts that read nothing (STATE-ABSENT).
    for entry in &table.entries {
        let pops: Vec<&crate::build::PanelShellPopulation> = census
            .iter()
            .filter(|c| c.panel == entry.panel)
            .flat_map(|c| c.populations.iter())
            .filter(|p| shell_matches(&entry.shell, &p.shell))
            .collect();
        let negatives: usize = pops.iter().map(|p| p.negatives).sum();
        let worst: Option<f64> = pops.iter().map(|p| p.worst_m).fold(None, |acc, w| {
            Some(acc.map_or(w, |a: f64| a.min(w)))
        });
        let mut verdict = "pass".to_string();
        match &entry.expect {
            Expect::Clear => {
                if negatives > 0 {
                    verdict = format!(
                        "fail: declared clear but {negatives} densified samples read inside"
                    );
                    fail(
                        "GWB-CHECK-DENSIFIED",
                        format!(
                            "state `{}`: panel `{}` reads {negatives} negative densified samples \
                             (worst {:.6} m) inside shell `{}` under a clear declaration (bar G4-S)",
                            table.state, entry.panel, worst.unwrap_or(0.0), entry.shell
                        ),
                        &mut failures,
                    );
                }
            }
            Expect::Void => {
                if negatives > 0 {
                    verdict = format!(
                        "fail: declared void but {negatives} densified samples read inside"
                    );
                    fail(
                        "GWB-CHECK-STATE-VOID",
                        format!(
                            "state `{}`: panel `{}` reads {negatives} negative densified samples \
                             inside shell `{}`, which the state declares void",
                            table.state, entry.panel, entry.shell
                        ),
                        &mut failures,
                    );
                }
            }
            Expect::Contact { depth_m, negatives: sign } => match sign {
                Negatives::Zero => {
                    if negatives > 0 {
                        verdict = format!(
                            "fail: declared contact with zero negatives but read {negatives}"
                        );
                        fail(
                            "GWB-CHECK-STATE-ENVELOPE",
                            format!(
                                "state `{}`: panel `{}` declares contact with shell `{}` and \
                                 zero negatives, but {negatives} densified samples read inside",
                                table.state, entry.panel, entry.shell
                            ),
                            &mut failures,
                        );
                    }
                }
                Negatives::Nonzero => {
                    if negatives == 0 || worst.map_or(true, |w| w > depth_m[1]) {
                        verdict = "fail: declared contact does not occur".to_string();
                        fail(
                            "GWB-CHECK-STATE-ABSENT",
                            format!(
                                "state `{}`: panel `{}` declares contact with shell `{}` in \
                                 [{:.6}, {:.6}] m, but the census reads {} negative samples \
                                 (worst {})",
                                table.state,
                                entry.panel,
                                entry.shell,
                                depth_m[0],
                                depth_m[1],
                                negatives,
                                worst
                                    .map(|w| format!("{w:.6} m"))
                                    .unwrap_or_else(|| "none".to_string())
                            ),
                            &mut failures,
                        );
                    } else if worst.map_or(false, |w| w < depth_m[0]) {
                        verdict = "fail: contact deeper than the declared envelope".to_string();
                        fail(
                            "GWB-CHECK-STATE-ENVELOPE",
                            format!(
                                "state `{}`: panel `{}` contact with shell `{}` reads worst \
                                 {:.6} m, deeper than the declared envelope [{:.6}, {:.6}] m",
                                table.state,
                                entry.panel,
                                entry.shell,
                                worst.unwrap_or(0.0),
                                depth_m[0],
                                depth_m[1]
                            ),
                            &mut failures,
                        );
                    }
                }
            },
        }
        rows.push(json!({
            "panel": entry.panel,
            "shell": entry.shell,
            "declared": true,
            "negatives": negatives,
            "worst_m": worst,
            "verdict": verdict,
        }));
    }
    // Undeclared populations: the default is the worn clear
    // bar — a negative population the table does not name
    // fails exactly as today's G4.
    for c in census {
        for p in &c.populations {
            if p.negatives == 0 {
                continue;
            }
            let declared = table
                .entries
                .iter()
                .any(|e| e.panel == c.panel && shell_matches(&e.shell, &p.shell));
            if !declared {
                fail(
                    "GWB-CHECK-DENSIFIED",
                    format!(
                        "state `{}`: panel `{}` reads {} negative densified samples (worst \
                         {:.6} m) inside shell `{}`, undeclared in the state table (bar G4-S: \
                         undeclared defaults to clear)",
                        table.state, c.panel, p.negatives, p.worst_m, p.shell
                    ),
                    &mut failures,
                );
                rows.push(json!({
                    "panel": c.panel,
                    "shell": p.shell,
                    "declared": false,
                    "negatives": p.negatives,
                    "worst_m": p.worst_m,
                    "verdict": "fail: undeclared negative population",
                }));
            }
        }
    }
    G4sVerdict { failures, rows }
}

/// The full G4-S census: densified per-(panel, shell)
/// populations of the displaced vertex set, judged against
/// the state's table.
pub fn g4s_census(
    displaced: &[[f32; 3]],
    panel_tris: &[(String, Vec<[[f32; 3]; 3]>)],
    body: &BodySurface,
    table: &StateTable,
) -> G4sVerdict {
    let census = crate::build::panel_shell_census(displaced, panel_tris, body);
    judge_populations(&census, table)
}

/// Fit a displacement declaration back from a hand-posed
/// target (the bench hand surface, DESIGN §7): the target's
/// per-vertex deltas against the base panel set are fitted
/// over the slide direction's full circle — 720 half-degree
/// steps — with the slide distance as the least-squares
/// scale. Returns (dir_uv, max_slide_m, relative residual):
/// the fitted declaration and how much of the hand pose the
/// field family cannot express. A residual over the caller's
/// bar is the loose-bake case and refuses by name there.
pub fn fit_declaration(
    body: &BodySurface,
    positions: &[[f32; 3]],
    indices: &[u32],
    uvs: &[[f64; 2]],
    decl: &DisplacementDecl,
    target: &[[f32; 3]],
) -> GwbResult<([f64; 2], f64, f64)> {
    if target.len() != positions.len() {
        return Err(GwbError::new(
            "GWB-STATE-FIT",
            format!(
                "target carries {} vertices against the base panel's {} — a hand pose must \
                 displace the built panel set, not replace it",
                target.len(),
                positions.len()
            ),
        ));
    }
    let deltas: Vec<[f64; 3]> = positions
        .iter()
        .zip(target.iter())
        .map(|(p, t)| {
            [
                (t[0] - p[0]) as f64,
                (t[1] - p[1]) as f64,
                (t[2] - p[2]) as f64,
            ]
        })
        .collect();
    let d_norm = deltas
        .iter()
        .map(|d| dot(*d, *d))
        .sum::<f64>()
        .sqrt();
    if d_norm < 1e-9 {
        return Err(GwbError::new(
            "GWB-STATE-FIT",
            "the target pose is identical to the base build — nothing to fit".to_string(),
        ));
    }
    // Two-parameter search over the builder's own
    // field family: (direction, max_slide_m) jointly.
    // The slide-bound clamp makes the field nonlinear
    // in max_slide_m, so a unit field times a scalar
    // cannot represent it — the candidate declaration's
    // field IS the prediction, and the residual is
    // ||delta - field|| / ||delta|| directly. Coarse
    // grid (24 directions x 6 slide bounds) then
    // refines: direction +/-15 degrees at 1 degree
    // steps at the best bound, then the bound by
    // bracketed factors at the best direction.
    let mut evaluate = |theta: f64, slide: f64| -> Option<(f64, [f64; 2], f64)> {
        let dir = [theta.cos(), theta.sin()];
        let mut p = decl.clone();
        p.dir_uv = dir;
        p.max_slide_m = slide;
        let field = generate_field(body, positions, indices, uvs, &p, dir, slide);
        let mut resid2 = 0.0f64;
        let mut any = false;
        for (d, f) in deltas.iter().zip(field.iter()) {
            if f[0] != 0.0 || f[1] != 0.0 || f[2] != 0.0 {
                any = true;
            }
            let r = [
                d[0] - f[0] as f64,
                d[1] - f[1] as f64,
                d[2] - f[2] as f64,
            ];
            resid2 += dot(r, r);
        }
        if !any {
            return None;
        }
        Some((resid2.sqrt() / d_norm, dir, slide))
    };
    let mut best: Option<(f64, [f64; 2], f64)> = None;
    let mut best_theta = 0.0f64;
    for step in 0..24usize {
        let theta = (step as f64) * std::f64::consts::PI / 12.0;
        for slide in [0.02f64, 0.035, 0.05, 0.07, 0.1, 0.15] {
            if let Some(cand) = evaluate(theta, slide) {
                if best.as_ref().map_or(true, |(b, _, _)| cand.0 < *b) {
                    best_theta = theta;
                    best = Some(cand);
                }
            }
        }
    }
    if best.is_some() {
        let slide0 = best.as_ref().expect("checked").2;
        for step in -15..=15i32 {
            let theta = best_theta + (step as f64).to_radians();
            if let Some(cand) = evaluate(theta, slide0) {
                if cand.0 < best.as_ref().expect("checked").0 {
                    best_theta = theta;
                    best = Some(cand);
                }
            }
        }
        let theta0 = best_theta;
        for factor in [0.8f64, 0.9, 1.1, 1.25] {
            let slide = best.as_ref().expect("checked").2 * factor;
            if let Some(cand) = evaluate(theta0, slide) {
                if cand.0 < best.as_ref().expect("checked").0 {
                    best = Some(cand);
                }
            }
        }
    }
    match best {
        Some((rel, dir, scale)) => Ok((dir, scale, rel)),
        None => Err(GwbError::new(
            "GWB-STATE-FIT",
            "no slide direction fits the target pose at all — the displacement is not a \
             surface slide over the declared region"
                .to_string(),
        )),
    }
}

/// Validate a state build's channel amounts against the
/// template anatomy: every amount names a declared
/// channel — a displacement, the cling channel, or the
/// reserved Wet channel (S4) — and sits inside its
/// bounds. Displacement and Wet amounts are in [0, 1];
/// the cling channel's value is a closure fraction
/// bounded by the wet block's cling_max (its declared
/// bounds in the anatomy's channel list). The Wet
/// channel is lawful only where the template declares
/// a wet block; naming it against a template without
/// one refuses GTM-STATE-WET. The refusal names are the
/// template family's (DESIGN §2).
pub fn validate_amounts(
    anatomy: &StateAnatomy,
    amounts: &BTreeMap<String, f64>,
) -> GwbResult<()> {
    for (channel, amount) in amounts {
        if channel == crate::wet::WET_CHANNEL {
            if anatomy.wet.is_none() {
                return Err(GwbError::new(
                    "GTM-STATE-WET",
                    format!(
                        "channel `{channel}` is not declared: the template declares \
                         no wet block"
                    ),
                ));
            }
            if !(0.0..=1.0).contains(amount) || !amount.is_finite() {
                return Err(GwbError::new(
                    "GTM-BOUND",
                    format!("amount for channel `{channel}` is {amount}, outside [0, 1]"),
                ));
            }
            continue;
        }
        if anatomy.is_cling_channel(channel) {
            let hi = anatomy
                .wet
                .as_ref()
                .map(|wet| wet.cling_max)
                .unwrap_or(0.0);
            if !(0.0..=hi).contains(amount) || !amount.is_finite() {
                return Err(GwbError::new(
                    "GTM-BOUND",
                    format!(
                        "amount for channel `{channel}` is {amount}, outside [0, {hi}] \
                         (the wet block's cling_max)"
                    ),
                ));
            }
            continue;
        }
        if anatomy.displacement(channel).is_none() {
            return Err(GwbError::new(
                "GTM-STATE-CHANNEL",
                format!(
                    "channel `{channel}` is not declared in the template's displacement anatomy"
                ),
            ));
        }
        if !(0.0..=1.0).contains(amount) || !amount.is_finite() {
            return Err(GwbError::new(
                "GTM-BOUND",
                format!("amount for channel `{channel}` is {amount}, outside [0, 1]"),
            ));
        }
    }
    Ok(())
}

/// The fit report's state section: the channel → declaration
/// trace (DESIGN §8: a build report traces every emitted
/// morph to the declaration that generated it), the G4-S
/// census rows, and — for a wet build (S4) — the resolved
/// wet response with the factor set evaluated at the
/// build's wet amount: the mechanical factor census
/// surface the check command and the runtime consumer
/// gate against.
pub fn report_section(
    req: &StateRequest,
    emitted: &[String],
    census_rows: &[Value],
    wet: Option<&WetBuildOutcome>,
    tear: Option<&crate::tear::TearBuildOutcome>,
) -> Value {
    let channels: Vec<Value> = req
        .anatomy
        .displacements
        .iter()
        .map(|d| {
            json!({
                "channel": d.channel,
                "panel": d.panel,
                "region_u": d.region_u,
                "region_v": d.region_v,
                "field": d.field_kind,
                "dir_uv": d.dir_uv,
                "max_slide_m": d.max_slide_m,
                "falloff": d.falloff,
                "amount": req.amounts.get(&d.channel).copied().unwrap_or(0.0),
                "emitted": emitted.iter().any(|c| c == &d.channel),
            })
        })
        .collect();
    let mut section = json!({
        "state": req.state_name,
        "channels": channels,
        "g4s_census": census_rows,
    });
    if let Some(wet) = wet {
        let factors: serde_json::Map<String, Value> = wet
            .factors
            .iter()
            .map(|(style, factors)| (style.clone(), crate::wet::factors_json(factors)))
            .collect();
        section["wet"] = json!({
            "channel": crate::wet::WET_CHANNEL,
            "amount": wet.amount,
            "cling_channel": req.anatomy.cling_channel_name(),
            "cling_value": wet.cling_value,
            "slots": wet.slots.iter().map(|slot| json!({
                "style": slot.style,
                "slots": slot.slots,
                "dry_albedo": slot.dry_albedo,
                "dry_roughness": slot.dry_roughness,
                "dry_metallic": slot.dry_metallic,
                "wet_roughness": slot.wet_roughness,
                "darken": slot.darken,
                "translucency": slot.translucency,
            })).collect::<Vec<_>>(),
            "factors": factors,
        });
    }
    if let Some(tear) = tear {
        let decl = req.anatomy.tears.iter().find(|t| t.id == tear.id);
        section["tear"] = json!({
            "id": tear.id,
            "panel": tear.panel,
            "extent": tear.extent,
            "lip_lift_m": decl.map(|d| d.lip_lift_m),
            "fray_m": decl.map(|d| d.fray_m),
            "separated_vertices": tear.measures.separated_vertices,
            "separated_arc_m": tear.measures.separated_arc_m,
            "max_separation_m": tear.measures.max_separation_m,
            "worst_separation_err_m": tear.measures.worst_separation_err_m,
            "max_fray_m": tear.measures.max_fray_m,
            "void_samples": tear.measures.void_samples,
            "void_covered": tear.measures.void_covered,
            "appended_vertices": tear.appended.len(),
        });
    }
    section
}

