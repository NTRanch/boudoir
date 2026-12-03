//! Garment state-effects S3: `off` builds — the don/doff
//! selection forms of DESIGN §3.3.
//!
//! For a template that declares fasteners, the builder emits
//! an `off` build of the garment: the worn build's geometry
//! with its skinning removed, so a runtime can parent the
//! garment to a hand (`off_held`) or rest it in the scene
//! (`off_dropped`) instead of drawing it on the body. The
//! conversion is a pure, deterministic function of the worn
//! GLB bytes (the estate's conversion doctrine: a named,
//! deterministic transform, never a re-build), so twin runs
//! are byte-identical by construction and the gated build
//! path is untouched.
//!
//! What the conversion does, exactly:
//! - drops the `skins` array and every node's `skin` field;
//! - drops the body skeleton nodes (an off garment has no
//!   body; the garment meshes become the scene roots, in
//!   their worn order);
//! - drops `JOINTS_0` / `WEIGHTS_0` attributes and every
//!   morph `targets` block (state morphs belong to the worn
//!   form; an off garment is a rigid prop in v1);
//! - carries positions, normals, UVs, tangents, indices and
//!   materials over unchanged, and stamps
//!   `extras.garment-build.off_form` + `off_source_sha256`
//!   beside the source build's own extras.
//!
//! v1 limit, named (DESIGN §3.3): `held` and `dropped` carry
//! the same geometry — the worn build rigid-posed. A draped
//! dropped form needs a loose behaviour bake; where none
//! exists the design names this limit rather than hiding it.
//! The forms differ in the recorded `off_form` and in the
//! runtime placement they declare, not in the mesh.
//!
//! Refusals (all by name, fail-closed):
//! - `GTM-STATE-OFF` — the template declares no fasteners
//!   (a garment that cannot open cannot be taken off through
//!   the state machine), or the source GLB is not a
//!   garment-build output.
//! - `GWB-STATE-OFF-FORM` — the form token is neither
//!   `held` nor `dropped`.

use serde_json::{json, Map, Value};

use crate::canonical::sha256_hex;
use crate::mesh::geom::extract_parts;
use crate::mesh::glb::GlbDocument;
use crate::mesh::glb_build::BinSink;
use crate::{GwbError, GwbResult};

/// The two off forms (DESIGN §3.3's `off_*` states).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum OffForm {
    /// Parented to a hand at runtime (`off_held`).
    Held,
    /// Resting in the scene (`off_dropped`).
    Dropped,
}

impl OffForm {
    pub fn parse(token: &str) -> GwbResult<OffForm> {
        match token {
            "held" => Ok(OffForm::Held),
            "dropped" => Ok(OffForm::Dropped),
            other => Err(GwbError::new(
                "GWB-STATE-OFF-FORM",
                format!("off form `{other}` is neither `held` nor `dropped`"),
            )),
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            OffForm::Held => "held",
            OffForm::Dropped => "dropped",
        }
    }

    /// The don/doff state this form serves.
    pub fn state_name(&self) -> &'static str {
        match self {
            OffForm::Held => "off_held",
            OffForm::Dropped => "off_dropped",
        }
    }
}

/// The off-build census: what the conversion produced,
/// counted mechanically from the output document.
#[derive(Debug, Clone)]
pub struct OffBuildOutcome {
    pub form: OffForm,
    pub source_sha256: String,
    pub output_sha256: String,
    pub meshes: usize,
    pub vertices: usize,
    pub triangles: usize,
}

/// Convert a worn garment-build GLB into an off build.
///
/// `fastener_count` is the template's declared fastener
/// count, checked by the caller against the template of
/// record; the conversion itself refuses a GLB that is not
/// a garment-build output (no `extras.garment-build`).
pub fn convert_off_build(
    worn_glb: &[u8],
    form: OffForm,
    fastener_count: usize,
) -> GwbResult<(Vec<u8>, OffBuildOutcome)> {
    if fastener_count == 0 {
        return Err(GwbError::new(
            "GTM-STATE-OFF",
            "the template declares no fasteners: a garment that cannot \
             open has no off build (DESIGN §3.3)"
                .into(),
        ));
    }
    let source_sha256 = sha256_hex(worn_glb);
    let doc = GlbDocument::parse(worn_glb).map_err(|e| {
        GwbError::new("GTM-STATE-OFF", format!("source GLB parse: {e}"))
    })?;
    let src_extras = doc
        .json
        .get("extras")
        .and_then(|e| e.get("garment-build"))
        .cloned()
        .ok_or_else(|| {
            GwbError::new(
                "GTM-STATE-OFF",
                "source GLB carries no extras.garment-build block: \
                 not a garment-build output"
                    .into(),
            )
        })?;

    let parts = extract_parts(&doc).map_err(|e| {
        GwbError::new("GTM-STATE-OFF", format!("source GLB parts: {e}"))
    })?;

    // Group parts back into their source meshes, in order.
    let src_meshes = doc
        .json
        .get("meshes")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let mut sink = BinSink::new();
    let mut meshes_json: Vec<Value> = Vec::new();
    let mut total_vertices = 0usize;
    let mut total_triangles = 0usize;
    for (mesh_index, src_mesh) in src_meshes.iter().enumerate() {
        let mut primitives: Vec<Value> = Vec::new();
        for part in parts.iter().filter(|p| p.mesh_index == mesh_index) {
            let data = &part.data;
            let acc_pos = sink.accessor_vec3(&data.positions);
            let acc_nor = data.normals.as_ref().map(|n| sink.accessor_vec3(n));
            let acc_uv = data.uvs.as_ref().map(|u| sink.accessor_vec2(u));
            let acc_tan = tangent_rows(&doc, part.mesh_index, part.primitive_index)
                .map(|rows| sink.accessor_vec4_f32(&rows));
            let acc_idx = sink.accessor_indices(&data.indices);
            let mut attrs = Map::new();
            attrs.insert("POSITION".into(), json!(acc_pos));
            if let Some(a) = acc_nor {
                attrs.insert("NORMAL".into(), json!(a));
            }
            if let Some(a) = acc_uv {
                attrs.insert("TEXCOORD_0".into(), json!(a));
            }
            if let Some(a) = acc_tan {
                attrs.insert("TANGENT".into(), json!(a));
            }
            let mut prim = json!({
                "attributes": Value::Object(attrs),
                "indices": acc_idx,
            });
            if let Some(m) = src_mesh
                .get("primitives")
                .and_then(Value::as_array)
                .and_then(|ps| ps.get(part.primitive_index))
                .and_then(|p| p.get("material"))
            {
                prim["material"] = m.clone();
            }
            primitives.push(prim);
            total_vertices += data.positions.len();
            total_triangles += data.indices.len() / 3;
        }
        let mut mesh_obj = json!({
            "name": src_mesh.get("name").cloned().unwrap_or(json!(format!("mesh{mesh_index}"))),
            "primitives": primitives,
            "extras": {"targetNames": []},
        });
        if mesh_obj["primitives"].as_array().map(|p| p.is_empty()).unwrap_or(true) {
            // A mesh whose primitives all failed extraction
            // cannot occur (extract_parts is fail-closed);
            // keep the shape honest anyway.
            mesh_obj["primitives"] = json!([]);
        }
        meshes_json.push(mesh_obj);
    }

    let nodes: Vec<Value> = meshes_json
        .iter()
        .enumerate()
        .map(|(i, m)| {
            json!({
                "name": m.get("name").cloned().unwrap_or(json!(format!("mesh{i}"))),
                "mesh": i,
            })
        })
        .collect();
    let scene_nodes: Vec<Value> = (0..meshes_json.len()).map(|i| json!(i)).collect();

    let mut extras = Map::new();
    if let Value::Object(src) = &src_extras {
        for (k, v) in src {
            extras.insert(k.clone(), v.clone());
        }
    }
    extras.insert("off_form".into(), json!(form.as_str()));
    extras.insert("off_state".into(), json!(form.state_name()));
    extras.insert("off_source_sha256".into(), json!(source_sha256));

    let materials = doc
        .json
        .get("materials")
        .cloned()
        .unwrap_or_else(|| json!([]));
    let buffer_views = sink.buffer_views().to_vec();
    let accessors = sink.accessors().to_vec();
    let bin = sink.bin().to_vec();
    let out_doc = json!({
        "asset": {"version": "2.0", "generator": "torogao-garment-build/0.1.0"},
        "scene": 0,
        "scenes": [{"nodes": scene_nodes}],
        "nodes": nodes,
        "meshes": meshes_json,
        "materials": materials,
        "accessors": accessors,
        "bufferViews": buffer_views,
        "buffers": [{"byteLength": bin.len()}],
        "extras": {"garment-build": Value::Object(extras)},
    });
    let out_doc = sort_keys(&out_doc);
    let bytes = write_glb(&out_doc, &bin)?;
    let output_sha256 = sha256_hex(&bytes);
    Ok((
        bytes,
        OffBuildOutcome {
            form,
            source_sha256,
            output_sha256,
            meshes: meshes_json.len(),
            vertices: total_vertices,
            triangles: total_triangles,
        },
    ))
}

/// TANGENT rows for one source primitive, when it carries
/// the attribute (PrimitiveData does not decode tangents;
/// the off build carries them over rather than dropping
/// data silently).
fn tangent_rows(doc: &GlbDocument, mesh_index: usize, primitive_index: usize) -> Option<Vec<[f32; 4]>> {
    let prim = doc
        .json
        .get("meshes")
        .and_then(Value::as_array)
        .and_then(|ms| ms.get(mesh_index))
        .and_then(|m| m.get("primitives"))
        .and_then(Value::as_array)
        .and_then(|ps| ps.get(primitive_index))?;
    let acc = prim
        .get("attributes")
        .and_then(|a| a.get("TANGENT"))
        .and_then(Value::as_u64)? as usize;
    let flat = doc.accessor_f32(acc).ok()?;
    if flat.len() % 4 != 0 {
        return None;
    }
    Some(flat.chunks_exact(4).map(|c| [c[0], c[1], c[2], c[3]]).collect())
}

fn sort_keys(value: &Value) -> Value {
    match value {
        Value::Object(map) => {
            let sorted: Map<String, Value> = map
                .iter()
                .collect::<std::collections::BTreeMap<_, _>>()
                .into_iter()
                .map(|(k, v)| (k.clone(), sort_keys(v)))
                .collect();
            Value::Object(sorted)
        }
        Value::Array(items) => Value::Array(items.iter().map(sort_keys).collect()),
        other => other.clone(),
    }
}

/// The GLB container write, byte-shaped like the builder's
/// own (assemble_glb): JSON chunk space-padded, BIN chunk
/// zero-padded, both 4-byte aligned.
fn write_glb(doc: &Value, bin: &[u8]) -> GwbResult<Vec<u8>> {
    let json_bytes = serde_json::to_vec(doc)
        .map_err(|e| GwbError::field(format!("off GLB json: {e}")))?;
    let json_pad = (4 - json_bytes.len() % 4) % 4;
    let bin_pad = (4 - bin.len() % 4) % 4;
    let total = 12 + 8 + json_bytes.len() + json_pad + 8 + bin.len() + bin_pad;
    let mut out = Vec::with_capacity(total);
    out.extend_from_slice(b"glTF");
    out.extend_from_slice(&2u32.to_le_bytes());
    out.extend_from_slice(&(total as u32).to_le_bytes());
    out.extend_from_slice(&((json_bytes.len() + json_pad) as u32).to_le_bytes());
    out.extend_from_slice(b"JSON");
    out.extend_from_slice(&json_bytes);
    out.extend(std::iter::repeat(b' ').take(json_pad));
    out.extend_from_slice(&((bin.len() + bin_pad) as u32).to_le_bytes());
    out.extend_from_slice(b"BIN\0");
    out.extend_from_slice(bin);
    out.extend(std::iter::repeat(0u8).take(bin_pad));
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh::glb_build::BinSink;

    /// A minimal skinned garment-build-shaped GLB: one mesh,
    /// one primitive with skinning attributes and a morph
    /// target, a one-joint skin, and the garment-build
    /// extras block.
    fn synthetic_worn_glb() -> Vec<u8> {
        let mut sink = BinSink::new();
        let pos: Vec<[f32; 3]> = vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
        let nor: Vec<[f32; 3]> = vec![[0.0, 0.0, 1.0]; 3];
        let joints: Vec<[u16; 4]> = vec![[0, 0, 0, 0]; 3];
        let weights: Vec<[f32; 4]> = vec![[1.0, 0.0, 0.0, 0.0]; 3];
        let morph: Vec<[f32; 3]> = vec![[0.1, 0.0, 0.0]; 3];
        let ibm: Vec<[f32; 16]> = vec![[1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0]];
        let a_pos = sink.accessor_vec3(&pos);
        let a_nor = sink.accessor_vec3(&nor);
        let a_j = sink.accessor_vec4_u16(&joints);
        let a_w = sink.accessor_vec4_f32(&weights);
        let a_m = sink.accessor_vec3(&morph);
        let a_idx = sink.accessor_indices(&[0, 1, 2]);
        let a_ibm = sink.accessor_mat4(&ibm);
        let doc = json!({
            "asset": {"version": "2.0"},
            "scene": 0,
            "scenes": [{"nodes": [0, 1]}],
            "nodes": [
                {"name": "root"},
                {"name": "panel", "mesh": 0, "skin": 0},
            ],
            "meshes": [{
                "name": "panel",
                "primitives": [{
                    "attributes": {"POSITION": a_pos, "NORMAL": a_nor, "JOINTS_0": a_j, "WEIGHTS_0": a_w},
                    "indices": a_idx,
                    "targets": [{"POSITION": a_m}],
                }],
                "extras": {"targetNames": ["Grm_Panel_X"]},
            }],
            "materials": [{"name": "cloth"}],
            "skins": [{"joints": [0], "inverseBindMatrices": a_ibm}],
            "accessors": sink.accessors(),
            "bufferViews": sink.buffer_views(),
            "buffers": [{"byteLength": sink.bin().len()}],
            "extras": {"garment-build": {"output_form": "pieces"}},
        });
        write_glb(&sort_keys(&doc), sink.bin()).expect("synthetic GLB writes")
    }

    #[test]
    fn off_build_strips_skinning_and_morphs() {
        let worn = synthetic_worn_glb();
        let (bytes, outcome) = convert_off_build(&worn, OffForm::Held, 1).expect("converts");
        assert_eq!(outcome.vertices, 3);
        assert_eq!(outcome.triangles, 1);
        let doc = GlbDocument::parse(&bytes).expect("output parses");
        assert!(doc.json.get("skins").is_none(), "skins array dropped");
        let prim = &doc.json["meshes"][0]["primitives"][0];
        let attrs = prim["attributes"].as_object().expect("attributes");
        assert!(attrs.contains_key("POSITION"));
        assert!(!attrs.contains_key("JOINTS_0"), "joints dropped");
        assert!(!attrs.contains_key("WEIGHTS_0"), "weights dropped");
        assert!(prim.get("targets").is_none(), "morph targets dropped");
        assert_eq!(doc.json["extras"]["garment-build"]["off_form"], json!("held"));
        assert_eq!(
            doc.json["extras"]["garment-build"]["off_source_sha256"],
            json!(outcome.source_sha256)
        );
        // Positions survive verbatim.
        let parts = extract_parts(&doc).expect("parts extract");
        assert_eq!(parts.len(), 1);
        assert_eq!(parts[0].data.positions.len(), 3);
        assert_eq!(parts[0].data.indices, vec![0, 1, 2]);
    }

    #[test]
    fn off_build_is_deterministic() {
        let worn = synthetic_worn_glb();
        let (a, _) = convert_off_build(&worn, OffForm::Dropped, 2).expect("a");
        let (b, _) = convert_off_build(&worn, OffForm::Dropped, 2).expect("b");
        assert_eq!(a, b, "twin conversions are byte-identical");
    }

    #[test]
    fn off_build_refuses_without_fasteners() {
        let worn = synthetic_worn_glb();
        let err = convert_off_build(&worn, OffForm::Held, 0).expect_err("must refuse");
        assert_eq!(err.code, "GTM-STATE-OFF");
    }

    #[test]
    fn off_form_tokens() {
        assert_eq!(OffForm::parse("held").expect("held").state_name(), "off_held");
        assert_eq!(OffForm::parse("dropped").expect("dropped").state_name(), "off_dropped");
        assert_eq!(OffForm::parse("worn").expect_err("worn is not an off form").code, "GWB-STATE-OFF-FORM");
    }
}
