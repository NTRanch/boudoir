// Garment state-effects S5: tearing — the deterministic
// split construction (DESIGN.md §3.4 of the garment
// state-effects programme; PLAN.md tranche S5).
//
// A tear is an AUTHORED line: a polyline in panel parameter
// space, frozen in `garment-template/2`'s `state_anatomy`
// (S1's `TearDecl`). Its state is one scalar, the extent
// e in [0, 1] — the fraction of the line's length that has
// separated. Construction is build-time and deterministic:
//
// - The line is RESAMPLED ONTO THE LOFT GRID by splitting
//   the panel's faces along it in fraction space: every
//   vertex carries a signed fraction-space distance to
//   the polyline; a face whose vertices straddle the
//   line is split by the line, with new vertices at the
//   exact edge intersections (positions and normals
//   interpolated). The intersection chain — those new
//   vertices plus any original vertex the line passes
//   through — is the tear's spine, in line-arc order.
//   (A snapped-vertex spine was tried first and rejected
//   on measurement: a snapped vertex can sit off the
//   line with its whole face fan on one side, leaving a
//   lip with no faces. The split chain has two-sided
//   fans by construction.)
// - The SEPARATED PREFIX is the spine vertices whose line
//   arc fraction s satisfies s <= e (at e > 0 the prefix
//   always carries at least the first spine vertex).
// - Each panel face incident to a prefix spine vertex has
//   that vertex replaced by a SIDE COPY: faces reading on
//   the polyline's + side (any vertex at positive signed
//   distance) use the + copy, the rest the - copy. Copies
//   are shared per (vertex, side) — the two lips are
//   continuous strips, the panel-rebuild precedent's
//   duplicated vertices with per-face fans.
// - LIP LIFT: a copy at line arc fraction s is offset
//   along the vertex's panel normal by
//   side * lip_lift_m * profile(s, e) / 2, so the lip
//   separation at s is exactly lip_lift_m * profile(s, e).
//   The fixed profile is sin(pi * s) over the line's own
//   arc fraction, cut to 0 beyond the separated prefix:
//   zero at both ends of the line, peak (the full
//   lip_lift_m) at the line's midpoint. It is NOT
//   renormalized by the extent — a profile rescaled per
//   extent makes the widest separation oscillate with
//   the grid alignment of the discrete spine, and the
//   PLAN's extent monotonicity census would fail on
//   construction arithmetic, not on geometry. (DESIGN
//   §3.4's "peak at the separation tip" cannot also
//   vanish at that same endpoint; the profile of record
//   peaks at the line's middle and vanishes at both of
//   the line's ends and at every unseparated point.)
// - FRAY: each lip copy is additionally offset in the
//   panel's tangent plane, perpendicular to the tear's
//   3D direction, by a zigzag: the sign alternates with
//   the vertex's position along the spine chain (arc
//   length), the magnitude is fray_m * (1/2 + hash/2)
//   with hash a pure function of (template freeze, tear
//   id, source vertex index) — a splitmix64 over the
//   string form. Both side copies of one vertex carry the
//   SAME fray offset, so the measured lip separation is
//   the profile exactly, and the fray census is the
//   offset's magnitude against fray_m. No RNG anywhere:
//   twin builds are byte-identical by construction.
//
// Extent 0 is not a tear build at all: the stage does not
// run, no stamp is written, and the output is the untorn
// build byte for byte (the endpoint law the wet channel
// established in S4, applied to integrity).
//
// Torn-state gates (DESIGN §6 rule 3), shared verbatim by
// the builder (which refuses on failure) and the checker
// (which reports the same failures by name):
// - lip separation: measured per spine vertex against
//   lip_lift_m * profile — GWB-CHECK-TEAR-SEPARATION;
// - fray census: every lip vertex inside its declared
//   fray band — GWB-CHECK-TEAR-FRAY;
// - the exposed region reads `void`: at the slit
//   midpoint of every well-open spine vertex
//   (profile >= 1/2), no panel triangle still incident
//   to that vertex's untorn position may span the
//   midpoint — the tear did not open there — failing
//   GWB-CHECK-STATE-VOID (the G4-S void family).
//   Incidence, not bare distance, is the measure:
//   strip refinement leaves T-junction vertices on
//   neighbouring facets' interiors, so an unrelated
//   facet can pass through a midpoint on the same
//   sheet without covering the opening.
// The artefact carries the construction in a stamp at
// `extras.garment-build.tear` (the wet stamp's precedent):
// the declaration's scalars, the extent, the template
// freeze, and per separated spine vertex its line arc
// fraction and UNFRAYED lip positions — the checker's
// census surface, verified against the artefact itself,
// never trusted.

use std::collections::{HashMap, HashSet};

use serde_json::{json, Value};

use crate::body::dot;
use crate::error::{GwbError, GwbResult};
use crate::template::{StateAnatomy, TearDecl};

/// What a tear build was asked to produce: a declared
/// tear id and the extent in [0, 1].
#[derive(Debug, Clone)]
pub struct TearRequest {
    pub id: String,
    pub extent: f64,
}

/// One separated spine vertex of a built tear: its line
/// arc fraction, the vertex index it was built from (an
/// original panel vertex, or the split vertex the stage
/// appended for it), its untorn position, and the two
/// lips' unfrayed positions (the profile offset only —
/// the built vertices additionally carry the fray
/// offset, identical on both lips).
#[derive(Debug, Clone)]
pub struct SpinePoint {
    pub s: f64,
    pub src: usize,
    pub src_pos: [f64; 3],
    pub a_unfrayed: [f64; 3],
    pub b_unfrayed: [f64; 3],
}

/// One vertex the tear stage appended to the welded
/// vertex set: its new index, the source vertex whose
/// per-vertex array entries (home, skin weights, shared
/// UV/tangent) the caller copies for it, and its exact
/// panel fraction (for the state machinery's frac maps).
#[derive(Debug, Clone)]
pub struct AppendedVert {
    pub new_idx: usize,
    pub src_idx: usize,
    pub frac: [f32; 2],
}

/// The tear stage's outcome: the spine (the checker's
/// census surface and the stamp's payload), the appended
/// vertices, and the gate measurements.
#[derive(Debug, Clone)]
pub struct TearBuildOutcome {
    pub id: String,
    pub panel: String,
    pub extent: f64,
    pub spine: Vec<SpinePoint>,
    pub appended: Vec<AppendedVert>,
    pub measures: TearMeasures,
}

/// The torn-state gate measurements (DESIGN §6 rule 3),
/// counted mechanically over the built geometry.
#[derive(Debug, Clone, Default)]
pub struct TearMeasures {
    /// Spine vertices in the separated prefix.
    pub separated_vertices: usize,
    /// 3D arc length of the separated prefix along the
    /// spine's source positions (monotonicity surface).
    pub separated_arc_m: f64,
    /// Largest measured lip separation over the spine.
    pub max_separation_m: f64,
    /// Largest |measured - declared| lip separation.
    pub worst_separation_err_m: f64,
    /// Largest fray offset magnitude over the lip copies.
    pub max_fray_m: f64,
    /// Slit midpoints censused by the void gate.
    pub void_samples: usize,
    /// Slit midpoints carrying a garment sample.
    pub void_covered: usize,
}

/// The fixed lip profile: sin(pi * s) over the line's
/// own arc fraction s, applied at separated vertices
/// (s <= e), 0 beyond the separated prefix. The profile
/// is a fixed function of line position — NOT
/// renormalized by the extent — so the separated
/// prefix's separation set grows by inclusion as the
/// extent rises, and the extent monotonicity census
/// (PLAN S5) is a theorem of the construction, not a
/// hope. Zero at both ends of the line, peak (the full
/// lip_lift_m) at the line's midpoint.
pub fn profile(s: f64, extent: f64) -> f64 {
    if extent <= 0.0 || s > extent {
        return 0.0;
    }
    let v = (std::f64::consts::PI * s).sin();
    if v < 1e-15 {
        0.0
    } else {
        v
    }
}

/// The fray hash: a pure function of (template freeze,
/// tear id, source vertex index) in [0, 1). splitmix64
/// over the bytes of the string form — no RNG state, no
/// seed, identical on every build and every platform.
pub fn fray_hash01(template_freeze: &str, tear_id: &str, src_vertex: usize) -> f64 {
    let text = format!("{template_freeze}:{tear_id}:{src_vertex}");
    let mut state: u64 = 0x9E3779B97F4A7C15;
    for byte in text.bytes() {
        state = state.wrapping_add(byte as u64);
        state = (state ^ (state >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
        state = (state ^ (state >> 27)).wrapping_mul(0x94D049BB133111EB);
        state ^= state >> 31;
    }
    // One final splitmix64 round over the accumulated state.
    let mut z = state.wrapping_add(0x9E3779B97F4A7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
    z ^= z >> 31;
    (z >> 11) as f64 / (1u64 << 53) as f64
}

/// Validate a tear request against the template anatomy:
/// the id must name a declared tear (`GTM-STATE-TEAR`,
/// the template family's refusal idiom beside
/// `GTM-STATE-CHANNEL` / `GTM-STATE-WET`) and the extent
/// must sit in [0, 1] (`GTM-BOUND`). Returns the
/// declaration the request names.
pub fn validate_tear<'a>(anatomy: &'a StateAnatomy, req: &TearRequest) -> GwbResult<&'a TearDecl> {
    let decl = anatomy.tears.iter().find(|t| t.id == req.id).ok_or_else(|| {
        GwbError::new(
            "GTM-STATE-TEAR",
            format!(
                "tear `{}` is not declared in the template's state anatomy ({} declared)",
                req.id,
                anatomy.tears.len()
            ),
        )
    })?;
    if !req.extent.is_finite() || !(0.0..=1.0).contains(&req.extent) {
        return Err(GwbError::new(
            "GTM-BOUND",
            format!("tear extent {} is outside [0, 1]", req.extent),
        ));
    }
    Ok(decl)
}

// ---- polyline geometry in panel fraction space ------------------------------

/// Cumulative arc lengths of a polyline and its total.
fn polyline_arcs(line: &[[f64; 2]]) -> (Vec<f64>, f64) {
    let mut arcs = Vec::with_capacity(line.len());
    let mut acc = 0.0f64;
    for (i, p) in line.iter().enumerate() {
        if i > 0 {
            let d = [p[0] - line[i - 1][0], p[1] - line[i - 1][1]];
            acc += (d[0] * d[0] + d[1] * d[1]).sqrt();
        }
        arcs.push(acc);
    }
    (arcs, acc)
}

/// Nearest point of the polyline to `p`: (arc fraction,
/// nearest point, unit tangent of the owning segment).
fn nearest_on_line(line: &[[f64; 2]], arcs: &[f64], total: f64, p: [f64; 2]) -> (f64, [f64; 2], [f64; 2]) {
    let mut best = (f64::INFINITY, 0.0f64, line[0], [1.0f64, 0.0f64]);
    for i in 1..line.len() {
        let a = line[i - 1];
        let b = line[i];
        let ab = [b[0] - a[0], b[1] - a[1]];
        let len2 = ab[0] * ab[0] + ab[1] * ab[1];
        let t = if len2 > 0.0 {
            (((p[0] - a[0]) * ab[0] + (p[1] - a[1]) * ab[1]) / len2).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let q = [a[0] + ab[0] * t, a[1] + ab[1] * t];
        let d = [p[0] - q[0], p[1] - q[1]];
        let dist2 = d[0] * d[0] + d[1] * d[1];
        if dist2 < best.0 {
            let seg_len = len2.sqrt();
            let tangent = if seg_len > 0.0 {
                [ab[0] / seg_len, ab[1] / seg_len]
            } else {
                [1.0, 0.0]
            };
            let arc = if total > 0.0 {
                (arcs[i - 1] + t * seg_len) / total
            } else {
                0.0
            };
            best = (dist2, arc, q, tangent);
        }
    }
    (best.1, best.2, best.3)
}

/// A point's signed fraction-space distance to the
/// polyline: the sign is the 2D cross product of the
/// tangent at the nearest line point with the offset to
/// the point (a point on the line reads 0).
fn signed_distance(line: &[[f64; 2]], arcs: &[f64], total: f64, p: [f64; 2]) -> (f64, f64) {
    let (s, q, tangent) = nearest_on_line(line, arcs, total, p);
    let off = [p[0] - q[0], p[1] - q[1]];
    let dist = (off[0] * off[0] + off[1] * off[1]).sqrt();
    let cross = tangent[0] * off[1] - tangent[1] * off[0];
    (if cross < 0.0 { -dist } else { dist }, s)
}

// ---- 3D helpers ---------------------------------------------------------------

fn sub3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn cross3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn norm3(a: [f64; 3]) -> [f64; 3] {
    let len = dot(a, a).sqrt();
    if len < 1e-12 {
        [0.0, 0.0, 0.0]
    } else {
        [a[0] / len, a[1] / len, a[2] / len]
    }
}

fn dist3(a: [f64; 3], b: [f64; 3]) -> f64 {
    dot(sub3(a, b), sub3(a, b)).sqrt()
}

/// Distance from a point to a triangle (the standard
/// closest-point reduction, deterministic region tests).
fn point_triangle_distance(p: [f64; 3], tri: [[f64; 3]; 3]) -> f64 {
    // Ericson, Real-Time Collision Detection §5.1.5.
    let (a, b, c) = (tri[0], tri[1], tri[2]);
    let ab = sub3(b, a);
    let ac = sub3(c, a);
    let ap = sub3(p, a);
    let d1 = dot(ab, ap);
    let d2 = dot(ac, ap);
    if d1 <= 0.0 && d2 <= 0.0 {
        return dist3(p, a);
    }
    let bp = sub3(p, b);
    let d3 = dot(ab, bp);
    let d4 = dot(ac, bp);
    if d3 >= 0.0 && d4 <= d3 {
        return dist3(p, b);
    }
    let vc = d1 * d4 - d3 * d2;
    if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 {
        let v = d1 / (d1 - d3);
        return dist3(p, [a[0] + ab[0] * v, a[1] + ab[1] * v, a[2] + ab[2] * v]);
    }
    let cp = sub3(p, c);
    let d5 = dot(ab, cp);
    let d6 = dot(ac, cp);
    if d6 >= 0.0 && d5 <= d6 {
        return dist3(p, c);
    }
    let vb = d5 * d2 - d1 * d6;
    if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 {
        let w = d2 / (d2 - d6);
        return dist3(p, [a[0] + ac[0] * w, a[1] + ac[1] * w, a[2] + ac[2] * w]);
    }
    let va = d3 * d6 - d5 * d4;
    if va <= 0.0 && (d4 - d3) >= 0.0 && (d5 - d6) >= 0.0 {
        let bc = sub3(c, b);
        let w = (d4 - d3) / ((d4 - d3) + (d5 - d6));
        return dist3(p, [b[0] + bc[0] * w, b[1] + bc[1] * w, b[2] + bc[2] * w]);
    }
    let denom = 1.0 / (va + vb + vc);
    let v = vb * denom;
    let w = vc * denom;
    let q = [
        a[0] + ab[0] * v + ac[0] * w,
        a[1] + ab[1] * v + ac[1] * w,
        a[2] + ab[2] * v + ac[2] * w,
    ];
    dist3(p, q)
}

/// The panel fraction of a vertex: split/cut vertices
/// carry theirs in `extra_fracs`; originals read the
/// caller's map.
fn frac2(
    extra_fracs: &HashMap<usize, [f32; 2]>,
    frac_of: &HashMap<usize, [f32; 2]>,
    gi: usize,
) -> [f64; 2] {
    match extra_fracs.get(&gi) {
        Some(f) => [f[0] as f64, f[1] as f64],
        None => {
            let f = frac_of[&gi];
            [f[0] as f64, f[1] as f64]
        }
    }
}

fn normal2(
    extra_normals: &HashMap<usize, [f64; 3]>,
    normals: &[[f32; 3]],
    gi: usize,
) -> [f64; 3] {
    if let Some(n) = extra_normals.get(&gi) {
        *n
    } else {
        norm3([
            normals[gi][0] as f64,
            normals[gi][1] as f64,
            normals[gi][2] as f64,
        ])
    }
}

/// Create (or reuse) the cut vertex on edge (a, b) at
/// edge parameter `t`: position, fraction and normal
/// interpolated there. Reuse is keyed by the undirected
/// edge plus the cut fraction, so two faces sharing an
/// edge share the cut vertex — the cut surface is
/// watertight along the line before duplication opens
/// it — while one edge cut by two different segments of
/// a bent line still gets its two distinct vertices.
#[allow(clippy::too_many_arguments)]
fn make_cut_vertex(
    a: usize,
    b: usize,
    t: f64,
    frac_point: [f64; 2],
    normals: &[[f32; 3]],
    verts: &mut Vec<[f32; 3]>,
    appended: &mut Vec<AppendedVert>,
    extra_normals: &mut HashMap<usize, [f64; 3]>,
    extra_fracs: &mut HashMap<usize, [f32; 2]>,
    edge_cuts: &mut HashMap<(usize, usize), Vec<([f64; 2], usize)>>,
) -> usize {
    if t <= 1e-9 {
        return a;
    }
    if t >= 1.0 - 1e-9 {
        return b;
    }
    let key = (a.min(b), a.max(b));
    if let Some(list) = edge_cuts.get(&key) {
        for (fp, idx) in list {
            let d = [fp[0] - frac_point[0], fp[1] - frac_point[1]];
            if d[0] * d[0] + d[1] * d[1] < 1e-18 {
                return *idx;
            }
        }
    }
    let (pa, pb) = (verts[a], verts[b]);
    let pos = [
        (pa[0] as f64 + (pb[0] as f64 - pa[0] as f64) * t) as f32,
        (pa[1] as f64 + (pb[1] as f64 - pa[1] as f64) * t) as f32,
        (pa[2] as f64 + (pb[2] as f64 - pa[2] as f64) * t) as f32,
    ];
    let frac = [frac_point[0] as f32, frac_point[1] as f32];
    let (na, nb) = (
        normal2(extra_normals, normals, a),
        normal2(extra_normals, normals, b),
    );
    let n = norm3([
        na[0] + (nb[0] - na[0]) * t,
        na[1] + (nb[1] - na[1]) * t,
        na[2] + (nb[2] - na[2]) * t,
    ]);
    verts.push(pos);
    let idx = verts.len() - 1;
    appended.push(AppendedVert {
        new_idx: idx,
        src_idx: if t < 0.5 { a } else { b },
        frac,
    });
    extra_normals.insert(idx, n);
    extra_fracs.insert(idx, frac);
    edge_cuts.entry(key).or_default().push((frac_point, idx));
    idx
}

/// Create the cut vertex at an interior point of a
/// triangle (a tear segment endpoint inside the face):
/// position, fraction and normal interpolated by the
/// point's fraction-space barycentric weights over the
/// triangle's vertices.
#[allow(clippy::too_many_arguments)]
fn make_point_vertex(
    tri: [usize; 3],
    bary: [f64; 3],
    frac_point: [f64; 2],
    normals: &[[f32; 3]],
    verts: &mut Vec<[f32; 3]>,
    appended: &mut Vec<AppendedVert>,
    extra_normals: &mut HashMap<usize, [f64; 3]>,
    extra_fracs: &mut HashMap<usize, [f32; 2]>,
) -> usize {
    let mut pos = [0.0f64; 3];
    let mut n = [0.0f64; 3];
    for k in 0..3 {
        let p = verts[tri[k]];
        let nk = normal2(extra_normals, normals, tri[k]);
        for c in 0..3 {
            pos[c] += bary[k] * p[c] as f64;
            n[c] += bary[k] * nk[c];
        }
    }
    let frac = [frac_point[0] as f32, frac_point[1] as f32];
    verts.push([pos[0] as f32, pos[1] as f32, pos[2] as f32]);
    let idx = verts.len() - 1;
    let src = (0..3).max_by(|&x, &y| bary[x].partial_cmp(&bary[y]).unwrap()).unwrap();
    appended.push(AppendedVert {
        new_idx: idx,
        src_idx: tri[src],
        frac,
    });
    extra_normals.insert(idx, norm3(n));
    extra_fracs.insert(idx, frac);
    idx
}

/// 2D cross product (z of the 3D cross).
fn cross2(a: [f64; 2], b: [f64; 2]) -> f64 {
    a[0] * b[1] - a[1] * b[0]
}

// ---- the construction ---------------------------------------------------------

/// Apply the tear construction to one panel: split its
/// faces along the tear line, duplicate the separated
/// prefix's spine vertices into side copies, rewrite the
/// panel's index list, append every new vertex to
/// `verts`, and return the outcome (spine + appended
/// vertices + gate measures, measured on the constructed
/// geometry). `normals` are the panel's untorn per-vertex
/// normals (global array, indexed like `verts`); they are
/// read, never written — the caller recomputes normals on
/// the torn set. Split vertices carry interpolated
/// normals, computed here for the lip offsets.
#[allow(clippy::too_many_arguments)]
pub fn apply_tear(
    decl: &TearDecl,
    extent: f64,
    template_freeze: &str,
    verts: &mut Vec<[f32; 3]>,
    normals: &[[f32; 3]],
    panel_indices: &mut Vec<u32>,
    order: &[usize],
    frac_of: &HashMap<usize, [f32; 2]>,
) -> GwbResult<TearBuildOutcome> {
    let (arcs, total) = polyline_arcs(&decl.line);
    if total <= 0.0 {
        return Err(GwbError::new(
            "GTM-STATE-TEAR",
            format!(
                "tear `{}` on panel `{}`: the declared line has zero length",
                decl.id, decl.panel
            ),
        ));
    }
    // Signed fraction-space distance + line arc fraction
    // per panel vertex.
    let mut d_of: HashMap<usize, f64> = HashMap::new();
    let mut s_of: HashMap<usize, f64> = HashMap::new();
    for &gi in order {
        let f = frac_of[&gi];
        let (d, s) = signed_distance(&decl.line, &arcs, total, [f[0] as f64, f[1] as f64]);
        d_of.insert(gi, d);
        s_of.insert(gi, s);
    }
    let normal_of = |gi: usize, extra: &HashMap<usize, [f64; 3]>| -> [f64; 3] {
        if let Some(n) = extra.get(&gi) {
            *n
        } else {
            norm3([
                normals[gi][0] as f64,
                normals[gi][1] as f64,
                normals[gi][2] as f64,
            ])
        }
    };

    let mut appended: Vec<AppendedVert> = Vec::new();
    let mut extra_normals: HashMap<usize, [f64; 3]> = HashMap::new();
    let mut extra_fracs: HashMap<usize, [f32; 2]> = HashMap::new();

    // ---- Phase 1: cut faces along the finite line -----
    // The tear line is a FINITE polyline: faces are cut
    // segment by segment, each cut an explicit chord of
    // the segment through the triangle (two edge crossings,
    // a crossing and an interior endpoint, or both
    // endpoints interior). An earlier construction clipped
    // faces against the polyline's signed-distance field;
    // beyond the line's ends that field's sign comes from
    // the end segments' tangents — an infinite-line field —
    // and it split faces along the line's EXTENSION far
    // from the tear (the blouse's top ring read as spine
    // at s = 0). Segment cutting cannot do that: a chord
    // exists only where the segment itself passes.
    let mut edge_cuts: HashMap<(usize, usize), Vec<([f64; 2], usize)>> = HashMap::new();
    let mut work: Vec<[usize; 3]> = panel_indices
        .chunks_exact(3)
        .map(|t| [t[0] as usize, t[1] as usize, t[2] as usize])
        .collect();
    // One chord endpoint candidate: a vertex index, its
    // fraction, and where it sits — on triangle edge k
    // (0..3, the edge from vertex k to vertex k+1), at an
    // original vertex, or in the interior.
    #[derive(Clone, Copy, PartialEq)]
    enum Seat {
        Edge(usize),
        Vertex(usize),
        Interior,
    }
    #[derive(Clone, Copy)]
    struct Cut {
        v: usize,
        f: [f64; 2],
        seat: Seat,
    }
    for seg in 1..decl.line.len() {
        let la = decl.line[seg - 1];
        let lb = decl.line[seg];
        if lb[0] == la[0] && lb[1] == la[1] {
            continue;
        }
        let mut next: Vec<[usize; 3]> = Vec::with_capacity(work.len());
        for tri in &work {
            let f = [
                frac2(&extra_fracs, frac_of, tri[0]),
                frac2(&extra_fracs, frac_of, tri[1]),
                frac2(&extra_fracs, frac_of, tri[2]),
            ];
            // Chart unwrapping: a panel's u is periodic
            // (the loft wraps at a seam), so a seam
            // triangle carries fracs like {0.997, 0.0,
            // 0.997} — in the flat plane its seam edge
            // stretches across the whole u range and the
            // segment would "cross" it anywhere. Work in
            // the chart where the segment and the triangle
            // are both contiguous: shift the segment by
            // the integer that brings it next to the
            // triangle, and each vertex by the integer
            // that brings it next to the segment. Cut
            // fractions are wrapped back to [0, 1) when
            // stored; parameters along edges are
            // chart-invariant.
            // Only a triangle whose raw u-span exceeds
            // half the domain actually crosses the seam;
            // every other triangle is already contiguous
            // and must not be shifted at all (a shift at
            // the ±0.5 rounding boundary would tear it
            // apart in chart space).
            let span_u = f.iter().map(|p| p[0]).fold(f64::MIN, f64::max)
                - f.iter().map(|p| p[0]).fold(f64::MAX, f64::min);
            let (la_c, lb_c, fc) = if span_u > 0.5 {
                let mean_u = (f[0][0] + f[1][0] + f[2][0]) / 3.0;
                let seg_shift = (mean_u - la[0]).round();
                let la_c = [la[0] + seg_shift, la[1]];
                let lb_c = [lb[0] + seg_shift, lb[1]];
                let mut fc = [[0.0f64; 2]; 3];
                for k in 0..3 {
                    let sh = (la_c[0] - f[k][0]).round();
                    fc[k] = [f[k][0] + sh, f[k][1]];
                }
                (la_c, lb_c, fc)
            } else {
                (la, lb, f)
            };
            let ab = [lb_c[0] - la_c[0], lb_c[1] - la_c[1]];
            let ab_len2 = ab[0] * ab[0] + ab[1] * ab[1];
            let wrap = |p: [f64; 2]| -> [f64; 2] {
                let u = p[0].rem_euclid(1.0);
                [u, p[1]]
            };
            let mut cuts: Vec<Cut> = Vec::new();
            let mut push_cut = |cuts: &mut Vec<Cut>, c: Cut| {
                if !cuts.iter().any(|o: &Cut| {
                    let d = [o.f[0] - c.f[0], o.f[1] - c.f[1]];
                    d[0] * d[0] + d[1] * d[1] < 1e-18
                }) {
                    cuts.push(c);
                }
            };
            // Edge crossings of the segment itself.
            for k in 0..3 {
                let (i, j) = (tri[k], tri[(k + 1) % 3]);
                let (fi, fj) = (fc[k], fc[(k + 1) % 3]);
                let e = [fj[0] - fi[0], fj[1] - fi[1]];
                let denom = cross2(e, ab);
                let w = [la_c[0] - fi[0], la_c[1] - fi[1]];
                if denom.abs() < 1e-15 {
                    // Parallel: a collinear overlap registers
                    // the segment endpoints lying on the edge
                    // and the edge endpoints lying on the
                    // segment — vertices on the cut, but no
                    // chord (the cut runs along the edge).
                    if cross2(e, w).abs() < 1e-12 {
                        for (p, canon) in [(la_c, la), (lb_c, lb)] {
                            let u = if e[0].abs() > e[1].abs() {
                                (p[0] - fi[0]) / e[0]
                            } else if e[1].abs() > 1e-12 {
                                (p[1] - fi[1]) / e[1]
                            } else {
                                continue;
                            };
                            if (0.0..=1.0).contains(&u) {
                                let v = make_cut_vertex(
                                    i, j, u, canon, normals, verts, &mut appended,
                                    &mut extra_normals, &mut extra_fracs, &mut edge_cuts,
                                );
                                push_cut(&mut cuts, Cut { v, f: p, seat: Seat::Edge(k) });
                            }
                        }
                        for (v, fv) in [(i, fi), (j, fj)] {
                            let t = ((fv[0] - la_c[0]) * ab[0] + (fv[1] - la_c[1]) * ab[1]) / ab_len2;
                            if (0.0..=1.0).contains(&t) {
                                push_cut(&mut cuts, Cut {
                                    v,
                                    f: fv,
                                    seat: Seat::Vertex(k),
                                });
                            }
                        }
                    }
                    continue;
                }
                // Solve fi + u*e = la_c + t*ab by crossing
                // with each direction in turn.
                let u = cross2(w, ab) / denom;
                let t = cross2(w, e) / denom;
                if (0.0..=1.0).contains(&u) && (0.0..=1.0).contains(&t) {
                    let p = [fi[0] + u * e[0], fi[1] + u * e[1]];
                    let v = make_cut_vertex(
                        i, j, u, wrap(p), normals, verts, &mut appended,
                        &mut extra_normals, &mut extra_fracs, &mut edge_cuts,
                    );
                    push_cut(&mut cuts, Cut { v, f: p, seat: Seat::Edge(k) });
                }
            }
            // Segment endpoints: at a vertex, on an edge,
            // or interior (barycentric test in the chart).
            for (p, canon) in [(la_c, la), (lb_c, lb)] {
                if cuts.iter().any(|o| {
                    let d = [o.f[0] - p[0], o.f[1] - p[1]];
                    d[0] * d[0] + d[1] * d[1] < 1e-18
                }) {
                    continue;
                }
                let v0 = [fc[1][0] - fc[0][0], fc[1][1] - fc[0][1]];
                let v1 = [fc[2][0] - fc[0][0], fc[2][1] - fc[0][1]];
                let v2 = [p[0] - fc[0][0], p[1] - fc[0][1]];
                let den = cross2(v0, v1);
                if den.abs() < 1e-15 {
                    continue;
                }
                let w1 = cross2(v2, v1) / den;
                let w2 = cross2(v0, v2) / den;
                let bary = [1.0 - w1 - w2, w1, w2];
                if bary.iter().all(|&x| x >= -1e-9) {
                    if let Some(k) = (0..3).find(|&k| bary[k] > 1.0 - 1e-9) {
                        push_cut(&mut cuts, Cut { v: tri[k], f: p, seat: Seat::Vertex(k) });
                    } else if let Some(k) = (0..3).find(|&k| bary[k] < 1e-9) {
                        // On the edge opposite vertex k.
                        let (i, j) = (tri[(k + 1) % 3], tri[(k + 2) % 3]);
                        let (fi, fj) = (fc[(k + 1) % 3], fc[(k + 2) % 3]);
                        let e = [fj[0] - fi[0], fj[1] - fi[1]];
                        let u = if e[0].abs() > e[1].abs() {
                            (p[0] - fi[0]) / e[0]
                        } else {
                            (p[1] - fi[1]) / e[1]
                        };
                        let v = make_cut_vertex(
                            i, j, u, canon, normals, verts, &mut appended,
                            &mut extra_normals, &mut extra_fracs, &mut edge_cuts,
                        );
                        push_cut(&mut cuts, Cut { v, f: p, seat: Seat::Edge((k + 1) % 3) });
                    } else {
                        let v = make_point_vertex(
                            *tri, bary, canon, normals, verts, &mut appended,
                            &mut extra_normals, &mut extra_fracs,
                        );
                        push_cut(&mut cuts, Cut { v, f: p, seat: Seat::Interior });
                    }
                }
            }
            if cuts.len() < 2 {
                next.push(*tri);
                continue;
            }
            // The chord joins the two extreme cuts along
            // the segment direction.
            cuts.sort_by(|x, y| {
                let px = (x.f[0] - la_c[0]) * ab[0] + (x.f[1] - la_c[1]) * ab[1];
                let py = (y.f[0] - la_c[0]) * ab[0] + (y.f[1] - la_c[1]) * ab[1];
                px.partial_cmp(&py).unwrap_or(std::cmp::Ordering::Equal)
            });
            let c0 = cuts[0];
            let c1 = cuts[cuts.len() - 1];
            if c0.v == c1.v {
                next.push(*tri);
                continue;
            }
            // Register cut vertices as on the line (the
            // canonical fraction carries the true s).
            for c in [&c0, &c1] {
                d_of.insert(c.v, 0.0);
                let (_, s) = signed_distance(&decl.line, &arcs, total, wrap(c.f));
                s_of.insert(c.v, s);
            }
            // Augmented boundary: original vertices in
            // order, with edge-seated cuts inserted on
            // their edges.
            let mut ring: Vec<usize> = Vec::with_capacity(5);
            for k in 0..3 {
                ring.push(tri[k]);
                for c in [&c0, &c1] {
                    if c.seat == Seat::Edge(k) && c.v != tri[k] && c.v != tri[(k + 1) % 3] {
                        ring.push(c.v);
                    }
                }
            }
            if let Some(pos) = ring.iter().position(|&v| v == c0.v) {
                ring.rotate_left(pos);
            }
            let dir = [c1.f[0] - c0.f[0], c1.f[1] - c0.f[1]];
            let side = |v: usize| -> f64 {
                let fv = frac2(&extra_fracs, frac_of, v);
                let sh = (la_c[0] - fv[0]).round();
                let fv = [fv[0] + sh, fv[1]];
                cross2(dir, [fv[0] - c0.f[0], fv[1] - c0.f[1]])
            };
            let mut pos_poly: Vec<usize> = vec![c0.v];
            let mut neg_poly: Vec<usize> = vec![c0.v];
            for &v in &ring {
                if v == c0.v || v == c1.v {
                    continue;
                }
                let s = side(v);
                if s >= -1e-12 {
                    pos_poly.push(v);
                }
                if s <= 1e-12 {
                    neg_poly.push(v);
                }
            }
            pos_poly.push(c1.v);
            neg_poly.push(c1.v);
            for poly in [pos_poly, neg_poly] {
                let mut uniq: Vec<usize> = Vec::new();
                for v in poly {
                    if uniq.last() != Some(&v) {
                        uniq.push(v);
                    }
                }
                if uniq.len() >= 3 {
                    for k in 1..uniq.len().saturating_sub(1) {
                        next.push([uniq[0], uniq[k], uniq[k + 1]]);
                    }
                }
            }
        }
        work = next;
    }
    let split_indices: Vec<u32> = work
        .iter()
        .flat_map(|t| [t[0] as u32, t[1] as u32, t[2] as u32])
        .collect();

    // ---- Phase 2: the spine + separated prefix --------
    // Spine vertices: every vertex the cut placed on the
    // finite line (true fraction distance 0) that the
    // panel's faces reference — cut vertices plus any
    // original vertex the line passes through.
    let referenced: HashSet<usize> = split_indices.iter().map(|&i| i as usize).collect();
    let mut chain: Vec<usize> = referenced
        .iter()
        .copied()
        .filter(|gi| d_of[gi].abs() <= 1e-9)
        .collect();
    chain.sort_by(|&a, &b| {
        s_of[&a]
            .partial_cmp(&s_of[&b])
            .unwrap_or(std::cmp::Ordering::Equal)
            .then(a.cmp(&b))
    });
    chain.dedup();
    if chain.is_empty() {
        return Err(GwbError::new(
            "GTM-STATE-TEAR",
            format!(
                "tear `{}` on panel `{}`: the declared line crosses no panel face",
                decl.id, decl.panel
            ),
        ));
    }
    let mut prefix: Vec<usize> = chain
        .iter()
        .copied()
        .filter(|&gi| s_of[&gi] <= extent + 1e-12)
        .collect();
    if prefix.is_empty() {
        prefix.push(chain[0]);
    }
    let prefix_set: HashSet<usize> = prefix.iter().copied().collect();
    let chain_pos: HashMap<usize, usize> = prefix
        .iter()
        .enumerate()
        .map(|(i, &gi)| (gi, i))
        .collect();

    // Spine records: untorn positions + unfrayed lips.
    let mut spine: Vec<SpinePoint> = Vec::with_capacity(prefix.len());
    for &gi in &prefix {
        let p = verts[gi];
        let base = [p[0] as f64, p[1] as f64, p[2] as f64];
        let n = normal_of(gi, &extra_normals);
        let half = decl.lip_lift_m * profile(s_of[&gi], extent) / 2.0;
        spine.push(SpinePoint {
            s: s_of[&gi],
            src: gi,
            src_pos: base,
            a_unfrayed: [
                base[0] + n[0] * half,
                base[1] + n[1] * half,
                base[2] + n[2] * half,
            ],
            b_unfrayed: [
                base[0] - n[0] * half,
                base[1] - n[1] * half,
                base[2] - n[2] * half,
            ],
        });
    }
    let spine_pos: HashMap<usize, usize> = spine
        .iter()
        .enumerate()
        .map(|(i, sp)| (sp.src, i))
        .collect();

    // The fray offset of one spine vertex, shared by both
    // of its lip copies (see the module header).
    let fray_offset = |gi: usize| -> [f64; 3] {
        if decl.fray_m <= 0.0 {
            return [0.0; 3];
        }
        let pos = chain_pos[&gi];
        let sp = &spine[spine_pos[&gi]];
        let n = norm3(sub3(sp.a_unfrayed, sp.b_unfrayed));
        let tangent = if pos + 1 < spine.len() {
            sub3(spine[pos + 1].src_pos, sp.src_pos)
        } else if pos > 0 {
            sub3(sp.src_pos, spine[pos - 1].src_pos)
        } else {
            [0.0, 0.0, 0.0]
        };
        let mut dir = cross3(n, tangent);
        if dot(dir, dir) < 1e-12 {
            dir = cross3(n, [0.0, 1.0, 0.0]);
        }
        let dir = norm3(dir);
        let sign = if pos % 2 == 0 { 1.0 } else { -1.0 };
        let mag = decl.fray_m * (0.5 + 0.5 * fray_hash01(template_freeze, &decl.id, gi));
        [
            dir[0] * sign * mag,
            dir[1] * sign * mag,
            dir[2] * sign * mag,
        ]
    };

    // ---- Phase 3: duplication with per-face fans ------
    let mut copies: HashMap<(usize, i32), usize> = HashMap::new();
    let mut new_indices: Vec<u32> = Vec::with_capacity(split_indices.len());
    for tri in split_indices.chunks_exact(3) {
        let idx = [tri[0] as usize, tri[1] as usize, tri[2] as usize];
        if !idx.iter().any(|gi| prefix_set.contains(gi)) {
            new_indices.extend_from_slice(tri);
            continue;
        }
        // The face's side: post-split faces read wholly on
        // one side, except faces running along the line
        // itself (all d == 0), which take +.
        let side = if idx.iter().any(|gi| d_of[gi] > 0.0) {
            1
        } else if idx.iter().any(|gi| d_of[gi] < 0.0) {
            -1
        } else {
            1
        };
        for &gi in &idx {
            if !prefix_set.contains(&gi) {
                new_indices.push(gi as u32);
                continue;
            }
            let copy = match copies.get(&(gi, side)) {
                Some(&c) => c,
                None => {
                    let sp = spine
                        .iter()
                        .find(|sp| sp.src == gi)
                        .expect("prefix vertex has a spine record");
                    let unfrayed = if side > 0 { sp.a_unfrayed } else { sp.b_unfrayed };
                    let fray = fray_offset(gi);
                    verts.push([
                        (unfrayed[0] + fray[0]) as f32,
                        (unfrayed[1] + fray[1]) as f32,
                        (unfrayed[2] + fray[2]) as f32,
                    ]);
                    let c = verts.len() - 1;
                    copies.insert((gi, side), c);
                    appended.push(AppendedVert {
                        new_idx: c,
                        src_idx: gi,
                        // NB: a match, not unwrap_or — the
                        // fallback indexes frac_of, which a
                        // split spine vertex is not in; the
                        // index must evaluate only when the
                        // extra map misses.
                        frac: match extra_fracs.get(&gi) {
                            Some(f) => *f,
                            None => frac_of[&gi],
                        },
                    });
                    c
                }
            };
            new_indices.push(copy as u32);
        }
    }
    *panel_indices = new_indices;

    // Gate measures on the constructed geometry.
    let panel_positions: Vec<[f32; 3]> = {
        let mut set: Vec<usize> = panel_indices.iter().map(|&i| i as usize).collect();
        set.sort_unstable();
        set.dedup();
        set.iter().map(|&gi| verts[gi]).collect()
    };
    let panel_tris: Vec<[[f32; 3]; 3]> = panel_indices
        .chunks_exact(3)
        .map(|t| {
            [
                verts[t[0] as usize],
                verts[t[1] as usize],
                verts[t[2] as usize],
            ]
        })
        .collect();
    let measures = measure_tear(decl, extent, &spine, &panel_positions, &panel_tris);
    Ok(TearBuildOutcome {
        id: decl.id.clone(),
        panel: decl.panel.clone(),
        extent,
        spine,
        appended,
        measures,
    })
}

/// Measure a torn panel against its declaration: lip
/// separation per spine vertex (nearest built vertex to
/// each unfrayed lip position), fray magnitudes, and the
/// void census over slit midpoints. Shared verbatim by
/// the builder and the checker — one measure, two
/// surfaces. `panel_verts` is the panel's built vertex
/// set; `panel_tris` its built triangles.
pub fn measure_tear(
    decl: &TearDecl,
    extent: f64,
    spine: &[SpinePoint],
    panel_verts: &[[f32; 3]],
    panel_tris: &[[[f32; 3]; 3]],
) -> TearMeasures {
    let mut m = TearMeasures::default();
    // A lip copy sits within fray_m of its unfrayed
    // position; the search radius adds the same epsilon
    // the separation bar carries. A "lip" found farther
    // away is not a lip — it is some other vertex, and
    // reading it would fabricate a separation (an
    // unbounded nearest-vertex search measured 0.0099 m
    // of "separation" on an untorn artefact).
    let lip_radius = decl.fray_m + 0.0005;
    let mut arc = 0.0f64;
    for (i, sp) in spine.iter().enumerate() {
        if i > 0 {
            arc += dist3(sp.src_pos, spine[i - 1].src_pos);
        }
        let expected = decl.lip_lift_m * profile(sp.s, extent);
        // Lip identification is a PAIR decision, not two
        // independent nearest searches: in a dense loft a
        // neighbouring spine vertex's copy — or the slit
        // centre itself — can sit nearer an unfrayed lip
        // position than the true copy (whose fray offset
        // can exceed half the lift). The construction's
        // own signature decides: both copies of a vertex
        // carry the SAME fray vector, so the true pair's
        // separation equals the expected separation (to
        // float precision) and its midpoint sits within
        // fray_m of the spine position. Score every
        // candidate pair on those two facts.
        let cand = |target: [f64; 3]| -> Vec<(usize, [f64; 3], f64)> {
            let mut v: Vec<(usize, [f64; 3], f64)> = panel_verts
                .iter()
                .enumerate()
                .filter_map(|(idx, p)| {
                    let q = [p[0] as f64, p[1] as f64, p[2] as f64];
                    let d = dist3(q, target);
                    if d <= lip_radius {
                        Some((idx, q, d))
                    } else {
                        None
                    }
                })
                .collect();
            v.sort_by(|x, y| x.2.partial_cmp(&y.2).unwrap_or(std::cmp::Ordering::Equal));
            v.truncate(6);
            v
        };
        let ca = cand(sp.a_unfrayed);
        let cb = cand(sp.b_unfrayed);
        let mut best: Option<(f64, [f64; 3], [f64; 3], f64)> = None;
        for (ia, xa, _) in &ca {
            for (ib, xb, _) in &cb {
                // Distinct ENTRIES, not distinct positions:
                // at the line's ends the profile vanishes
                // and the two copies coincide in position —
                // they are still two vertices, and they are
                // the true pair there.
                if ia == ib {
                    continue;
                }
                let sep = dist3(*xa, *xb);
                let mid = [
                    (xa[0] + xb[0]) / 2.0,
                    (xa[1] + xb[1]) / 2.0,
                    (xa[2] + xb[2]) / 2.0,
                ];
                let mid_err = dist3(mid, sp.src_pos);
                // Separation error dominates: for the
                // true pair it is float-exact (the copies
                // share one fray vector), while the
                // midpoint term only breaks near-ties.
                let score = (sep - expected).abs() + 0.01 * mid_err;
                if best.map_or(true, |(bs, _, _, _)| score < bs) {
                    best = Some((score, *xa, *xb, sep));
                }
            }
        }
        // The fray census reads the offset's component
        // along the construction's own fray axis — the
        // in-surface direction perpendicular to the
        // spine, cross(lip normal, spine tangent). A
        // substituted pair (a neighbouring spine vertex's
        // copies) errs along the tangent (chain spacing)
        // and the normal (profile slope), both orthogonal
        // to that axis, so the projection reads the true
        // fray even when the pair search substitutes;
        // the unprojected distance read 85 µm over band
        // on a legitimate fray_m = 0.002 build. Near the
        // line's ends the lip direction degenerates and
        // the census falls back to the plain distance.
        let fray_axis = {
            let n = sub3(sp.a_unfrayed, sp.b_unfrayed);
            let t = if spine.len() >= 2 {
                let prev = spine[i.saturating_sub(1)].src_pos;
                let next = spine[(i + 1).min(spine.len() - 1)].src_pos;
                sub3(next, prev)
            } else {
                [0.0; 3]
            };
            let ax = cross3(norm3(n), norm3(t));
            let len = dist3(ax, [0.0; 3]);
            if len > 1e-9 {
                Some([ax[0] / len, ax[1] / len, ax[2] / len])
            } else {
                None
            }
        };
        let fray_of = |copy: [f64; 3], unfrayed: [f64; 3]| -> f64 {
            let o = sub3(copy, unfrayed);
            match fray_axis {
                Some(ax) => (o[0] * ax[0] + o[1] * ax[1] + o[2] * ax[2]).abs(),
                None => dist3(copy, unfrayed),
            }
        };
        let (sep, lips_found, fray_max) = match best {
            Some((_, xa, xb, sep)) => (
                sep,
                true,
                fray_of(xa, sp.a_unfrayed).max(fray_of(xb, sp.b_unfrayed)),
            ),
            None => (0.0, false, 0.0),
        };
        if lips_found {
            m.separated_vertices += 1;
            m.max_separation_m = m.max_separation_m.max(sep);
            m.max_fray_m = m.max_fray_m.max(fray_max);
        }
        m.worst_separation_err_m = m
            .worst_separation_err_m
            .max((sep - expected).abs());
        if profile(sp.s, extent) >= 0.5 {
            m.void_samples += 1;
            if !lips_found {
                // No opening at this spine vertex at all:
                // the surface there is the untorn sheet.
                m.void_covered += 1;
                continue;
            }
            let mid = [
                (sp.a_unfrayed[0] + sp.b_unfrayed[0]) / 2.0,
                (sp.a_unfrayed[1] + sp.b_unfrayed[1]) / 2.0,
                (sp.a_unfrayed[2] + sp.b_unfrayed[2]) / 2.0,
            ];
            // Covered: a panel triangle STILL INCIDENT to
            // the spine vertex's untorn position spans the
            // slit midpoint — the tear did not open here.
            // (A bare nearest-triangle distance is not the
            // measure: strip refinement leaves T-junction
            // vertices on neighbouring facets' interiors,
            // so an unrelated facet can pass through the
            // midpoint on the same sheet. Incidence to the
            // untorn position is the opening's own fact.)
            let covered = panel_tris.iter().any(|tri| {
                let incident = tri.iter().any(|p| {
                    dist3([p[0] as f64, p[1] as f64, p[2] as f64], sp.src_pos) < 1e-6
                });
                if !incident {
                    return false;
                }
                let tri64 = tri.map(|p| [p[0] as f64, p[1] as f64, p[2] as f64]);
                point_triangle_distance(mid, tri64) < 0.3 * expected
            });
            if covered {
                m.void_covered += 1;
            }
        }
    }
    m.separated_arc_m = arc;
    m
}

/// The torn-state gate verdicts over one measure set, as
/// (code, detail) failures — empty is a pass. The
/// builder refuses on the first; the checker reports
/// them all. Tolerances: separation reads through f32
/// positions and a nearest-vertex search, so its bar is
/// the declared fray width plus a fixed epsilon; the
/// fray census itself is hard at the declared width
/// plus float epsilon.
pub fn judge_tear(decl: &TearDecl, extent: f64, m: &TearMeasures) -> Vec<(&'static str, String)> {
    let mut failures = Vec::new();
    let sep_tol = decl.fray_m + 0.0005;
    if m.worst_separation_err_m > sep_tol {
        failures.push((
            "GWB-CHECK-TEAR-SEPARATION",
            format!(
                "tear `{}` at extent {extent}: worst lip separation reads {:.6} m off the \
                 declared profile (lip_lift_m {:.6} m; bar: profile +/- {:.6} m)",
                decl.id, m.worst_separation_err_m, decl.lip_lift_m, sep_tol
            ),
        ));
    }
    if m.max_fray_m > decl.fray_m + 1e-6 {
        failures.push((
            "GWB-CHECK-TEAR-FRAY",
            format!(
                "tear `{}` at extent {extent}: fray census reads {:.6} m, outside the \
                 declared fray band {:.6} m",
                decl.id, m.max_fray_m, decl.fray_m
            ),
        ));
    }
    if m.void_covered > 0 {
        failures.push((
            "GWB-CHECK-STATE-VOID",
            format!(
                "tear `{}` at extent {extent}: the exposed region still carries garment \
                 samples at {} of {} censused slit midpoints, which the torn state \
                 declares void",
                decl.id, m.void_covered, m.void_samples
            ),
        ));
    }
    failures
}

/// The GLB stamp a torn build carries (the wet stamp's
/// precedent): the declaration's scalars, the extent,
/// the template freeze, and the spine's unfrayed lip
/// positions. Census-invariant: the output census does
/// not read extras.
pub fn stamp_json(outcome: &TearBuildOutcome, decl: &TearDecl, template_freeze: &str) -> Value {
    json!({
        "id": outcome.id,
        "panel": outcome.panel,
        "extent": outcome.extent,
        "template_freeze": template_freeze,
        "lip_lift_m": decl.lip_lift_m,
        "fray_m": decl.fray_m,
        "spine": outcome.spine.iter().map(|sp| json!({
            "s": sp.s,
            "a": sp.a_unfrayed,
            "b": sp.b_unfrayed,
        })).collect::<Vec<_>>(),
    })
}

/// Parse a tear stamp back into (extent, spine) for the
/// checker's census. Field-malformed stamps refuse as
/// declaration skew (`GWB-CHECK-TEAR-DECL` at the call
/// site, which owns the code).
pub fn parse_stamp(stamp: &Value) -> Result<(f64, Vec<SpinePoint>), String> {
    let extent = stamp
        .get("extent")
        .and_then(Value::as_f64)
        .ok_or_else(|| "tear stamp carries no numeric `extent`".to_string())?;
    let raw = stamp
        .get("spine")
        .and_then(Value::as_array)
        .ok_or_else(|| "tear stamp carries no `spine` array".to_string())?;
    let mut spine = Vec::with_capacity(raw.len());
    for (i, entry) in raw.iter().enumerate() {
        let pt = |key: &str| -> Result<[f64; 3], String> {
            let arr = entry
                .get(key)
                .and_then(Value::as_array)
                .ok_or_else(|| format!("tear stamp spine[{i}] carries no `{key}` point"))?;
            if arr.len() != 3 {
                return Err(format!("tear stamp spine[{i}] `{key}` is not a 3-point"));
            }
            Ok([
                arr[0].as_f64().unwrap_or(0.0),
                arr[1].as_f64().unwrap_or(0.0),
                arr[2].as_f64().unwrap_or(0.0),
            ])
        };
        let a = pt("a")?;
        let b = pt("b")?;
        spine.push(SpinePoint {
            s: entry
                .get("s")
                .and_then(Value::as_f64)
                .ok_or_else(|| format!("tear stamp spine[{i}] carries no `s`"))?,
            src: usize::MAX,
            // The unfrayed lips are symmetric about the
            // spine vertex, so their midpoint IS its
            // position — the void census's incidence
            // test needs it on the check side too.
            src_pos: [
                (a[0] + b[0]) / 2.0,
                (a[1] + b[1]) / 2.0,
                (a[2] + b[2]) / 2.0,
            ],
            a_unfrayed: a,
            b_unfrayed: b,
        });
    }
    Ok((extent, spine))
}
