//! Cloth behaviour: the `garment-behaviour/1` document
//! (animation quality-gap programme, Lane GC, item C1).
//!
//! The builder drafts and lofts a *static* fit: a built garment
//! GLB is skinned by the W-5 weight transfer and carries no
//! morph targets and no statement of how it is meant to move.
//! This module is the crate's behaviour vocabulary. A behaviour
//! document classifies one enrolled garment template — as a
//! whole, with optional per-panel overrides — into exactly one
//! behaviour class per panel, and names the deformation route
//! that class ships by:
//!
//! - `rigid` — the panel does not deform. It follows a single
//!   anchor joint (a headdress band, a waist trim plate). The
//!   route is the skin itself with weights concentrated on the
//!   anchor joint; a rigid panel names its `anchor_joint` and
//!   carries no correctives and no bake.
//! - `fitted-flex` — the panel follows the body by bone-follow
//!   skinning (the builder's transfer, unchanged), plus zero or
//!   more *corrective morph channels* authored exactly like the
//!   face panel's `Fac_` channels: a named channel, a driver
//!   joint, and the joint-angle range over which the channel
//!   ramps 0 → 1. Correctives are ordinary morph-target data in
//!   the shipped GLB and ordinary channels in a frozen clip —
//!   no runtime cloth code exists on this route.
//! - `loose` — the panel's motion is produced by a deterministic
//!   simulation run at AUTHORING time only (e.g. a Blender cloth
//!   bake) and baked to frozen curve/morph data. The shipped
//!   artefact is the frozen bake, never the simulator: the
//!   behaviour document carries the bake's identity (artefact
//!   sha256, frame range, channel names) and the freeze law
//!   applies to it like any other frozen document (D-1397).
//!
//! The optional `material` block is the C2 sheen/gloss parity
//! surface: it names the toon+gloss treatment the garment's
//! materials must carry (the same treatment family the finished
//! body route proves) in glTF terms — a sheen layer
//! (`KHR_materials_sheen` colour/roughness) over a toon base
//! with a stated gloss roughness. The builder does not yet
//! consume this block when lofting (the built GLB's materials
//! are name-only PBR stubs today); the block is the spec the
//! material-parity tranche builds against, and its presence is
//! validated here so a behaviour document cannot promise a
//! treatment in undefined terms.
//!
//! Dual usability: this typed reader plus the
//! `garment-build behaviour` CLI are the code surface; the
//! document itself is plain readable JSON in the family's
//! canonical form — an animator edits it by hand, re-freezes it
//! with `garment-build hash`, and the reader verifies it the
//! same way either route produced it.
//!
//! Refusals: a wrong `format` refuses `GWB-INPUT-KIND`; a
//! class/route violation (unknown class, a rigid panel with
//! correctives, a loose panel with no bake identity, an
//! inverted corrective range, a material value out of range)
//! refuses `GWB-BEHAVIOUR` naming the panel and the number.

use serde_json::Value;

use crate::error::{GwbError, GwbResult};
use crate::inputs::{arr_field, f64_field, str_field, LoadedDoc};

/// One behaviour class. The class of a panel decides its
/// deformation route; there is no fourth route.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BehaviourClass {
    Rigid,
    FittedFlex,
    Loose,
}

impl BehaviourClass {
    pub fn parse(text: &str, what: &str) -> GwbResult<BehaviourClass> {
        match text {
            "rigid" => Ok(BehaviourClass::Rigid),
            "fitted-flex" => Ok(BehaviourClass::FittedFlex),
            "loose" => Ok(BehaviourClass::Loose),
            other => Err(GwbError::new(
                "GWB-BEHAVIOUR",
                format!(
                    "{what}: unknown behaviour class `{other}` \
                     (rigid / fitted-flex / loose are the whole vocabulary)"
                ),
            )),
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            BehaviourClass::Rigid => "rigid",
            BehaviourClass::FittedFlex => "fitted-flex",
            BehaviourClass::Loose => "loose",
        }
    }
}

/// A corrective morph channel on the fitted-flex route,
/// authored like a `Fac_` channel: at the driver joint's angle
/// `angle_lo_deg` the channel is 0; at `angle_hi_deg` it is 1;
/// between, the frozen clip's interpolation law applies.
#[derive(Debug, Clone)]
pub struct Corrective {
    pub channel: String,
    pub driver_joint: String,
    pub angle_lo_deg: f64,
    pub angle_hi_deg: f64,
}

/// The frozen bake identity a loose panel ships by. The
/// simulation that produced the bake is authoring-time only
/// and is named, never shipped.
#[derive(Debug, Clone)]
pub struct BakeRef {
    /// Producing route, e.g. "blender-cloth-bake".
    pub source: String,
    /// SHA-256 of the frozen baked-data artefact.
    pub artefact_sha256: String,
    pub frame_start: i64,
    pub frame_end: i64,
    /// Frozen channel names the bake drives.
    pub channels: Vec<String>,
}

/// The route fields one panel (or the garment default) carries.
#[derive(Debug, Clone)]
pub struct PanelBehaviour {
    /// Panel name, or "*" for the garment-level default entry.
    pub panel: String,
    pub class: BehaviourClass,
    /// Rigid route: the single joint the panel follows.
    pub anchor_joint: Option<String>,
    /// Fitted-flex route: corrective channels (may be empty —
    /// bone-follow alone is a complete fitted-flex statement).
    pub correctives: Vec<Corrective>,
    /// Loose route: the frozen bake identity.
    pub bake: Option<BakeRef>,
}

/// The C2 material treatment block (`toon-gloss/1`).
#[derive(Debug, Clone)]
pub struct MaterialTreatment {
    pub treatment: String,
    /// KHR_materials_sheen sheenColorFactor, linear RGB.
    pub sheen_color: [f64; 3],
    /// KHR_materials_sheen sheenRoughnessFactor, 0..=1.
    pub sheen_roughness: f64,
    /// Toon-base gloss: pbrMetallicRoughness roughnessFactor
    /// the gloss pass targets, 0..=1.
    pub gloss_roughness: f64,
    /// Optional per-material base colours (material name →
    /// linear RGB), for built GLBs whose stub materials carry
    /// no baseColorFactor of their own. Presentation data for
    /// the treatment applier, never a canon source.
    pub base_colors: Vec<(String, [f64; 3])>,
}

/// A verified `garment-behaviour/1` document.
pub struct BehaviourDoc {
    pub loaded: LoadedDoc,
    pub id: String,
    /// The `garment-template/1` id this document classifies.
    pub template_id: String,
    /// Garment-level default behaviour.
    pub default: PanelBehaviour,
    /// Per-panel overrides, in document order.
    pub panels: Vec<PanelBehaviour>,
    pub material: Option<MaterialTreatment>,
}

fn behaviour_refusal(what: &str, detail: String) -> GwbError {
    GwbError::new("GWB-BEHAVIOUR", format!("{what}: {detail}"))
}

fn parse_corrective(entry: &Value, what: &str) -> GwbResult<Corrective> {
    let channel = str_field(entry, "channel", what)?.to_string();
    let driver_joint = str_field(entry, "driver_joint", what)?.to_string();
    let lo = f64_field(entry, "angle_lo_deg", what)?;
    let hi = f64_field(entry, "angle_hi_deg", what)?;
    if !(hi > lo) {
        return Err(behaviour_refusal(
            what,
            format!(
                "corrective `{channel}` has an empty or inverted angle range \
                 [{lo}, {hi}] deg on driver joint `{driver_joint}`"
            ),
        ));
    }
    if lo < 0.0 || hi > 360.0 {
        return Err(behaviour_refusal(
            what,
            format!("corrective `{channel}` angle range [{lo}, {hi}] deg is outside [0, 360]"),
        ));
    }
    Ok(Corrective {
        channel,
        driver_joint,
        angle_lo_deg: lo,
        angle_hi_deg: hi,
    })
}

fn parse_bake(entry: &Value, what: &str) -> GwbResult<BakeRef> {
    let source = str_field(entry, "source", what)?.to_string();
    let artefact_sha256 = str_field(entry, "artefact_sha256", what)?.to_string();
    if artefact_sha256.len() != 64
        || !artefact_sha256
            .chars()
            .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase())
    {
        return Err(behaviour_refusal(
            what,
            format!("bake artefact_sha256 `{artefact_sha256}` is not a lowercase hex SHA-256"),
        ));
    }
    let frame_start = entry
        .get("frame_start")
        .and_then(Value::as_i64)
        .ok_or_else(|| GwbError::field(format!("{what}: missing integer field `frame_start`")))?;
    let frame_end = entry
        .get("frame_end")
        .and_then(Value::as_i64)
        .ok_or_else(|| GwbError::field(format!("{what}: missing integer field `frame_end`")))?;
    if frame_end < frame_start {
        return Err(behaviour_refusal(
            what,
            format!("bake frame range [{frame_start}, {frame_end}] is inverted"),
        ));
    }
    let mut channels = Vec::new();
    for ch in arr_field(entry, "channels", what)? {
        channels.push(
            ch.as_str()
                .ok_or_else(|| GwbError::field(format!("{what}: bake channel is not a string")))?
                .to_string(),
        );
    }
    if channels.is_empty() {
        return Err(behaviour_refusal(
            what,
            "bake names no channels — a bake that drives nothing is not a route".into(),
        ));
    }
    Ok(BakeRef {
        source,
        artefact_sha256,
        frame_start,
        frame_end,
        channels,
    })
}

fn parse_panel_behaviour(entry: &Value, panel: &str, what: &str) -> GwbResult<PanelBehaviour> {
    let class = BehaviourClass::parse(str_field(entry, "class", what)?, what)?;
    let anchor_joint = entry
        .get("anchor_joint")
        .and_then(Value::as_str)
        .map(str::to_string);
    let mut correctives = Vec::new();
    if let Some(list) = entry.get("correctives").and_then(Value::as_array) {
        for c in list {
            correctives.push(parse_corrective(c, what)?);
        }
    }
    let bake = match entry.get("bake") {
        Some(b) => Some(parse_bake(b, what)?),
        None => None,
    };
    // Route law: each class ships by exactly its own route.
    match class {
        BehaviourClass::Rigid => {
            if anchor_joint.is_none() {
                return Err(behaviour_refusal(
                    what,
                    format!("panel `{panel}` is rigid but names no anchor_joint"),
                ));
            }
            if !correctives.is_empty() || bake.is_some() {
                return Err(behaviour_refusal(
                    what,
                    format!(
                        "panel `{panel}` is rigid but carries correctives or a bake — \
                         a rigid panel's only route is its anchor joint"
                    ),
                ));
            }
        }
        BehaviourClass::FittedFlex => {
            if bake.is_some() {
                return Err(behaviour_refusal(
                    what,
                    format!(
                        "panel `{panel}` is fitted-flex but carries a bake — \
                         a bake is the loose route; classify the panel loose"
                    ),
                ));
            }
            if anchor_joint.is_some() {
                return Err(behaviour_refusal(
                    what,
                    format!(
                        "panel `{panel}` is fitted-flex but names an anchor_joint — \
                         an anchor joint is the rigid route"
                    ),
                ));
            }
        }
        BehaviourClass::Loose => {
            if bake.is_none() {
                return Err(behaviour_refusal(
                    what,
                    format!(
                        "panel `{panel}` is loose but carries no bake — the loose route \
                         ships frozen baked data only (D-1397); name its bake identity"
                    ),
                ));
            }
            if !correctives.is_empty() {
                return Err(behaviour_refusal(
                    what,
                    format!(
                        "panel `{panel}` is loose but carries correctives — \
                         correctives are the fitted-flex route"
                    ),
                ));
            }
        }
    }
    Ok(PanelBehaviour {
        panel: panel.to_string(),
        class,
        anchor_joint,
        correctives,
        bake,
    })
}

fn parse_material(doc: &Value) -> GwbResult<Option<MaterialTreatment>> {
    let Some(m) = doc.get("material") else {
        return Ok(None);
    };
    let what = "behaviour document material";
    let treatment = str_field(m, "treatment", what)?.to_string();
    if treatment != "toon-gloss/1" {
        return Err(behaviour_refusal(
            what,
            format!(
                "unknown material treatment `{treatment}` \
                 (toon-gloss/1 is the only treatment this spec names)"
            ),
        ));
    }
    let sheen = m
        .get("sheen")
        .ok_or_else(|| GwbError::field(format!("{what}: missing `sheen`")))?;
    let color_arr = arr_field(sheen, "color", what)?;
    if color_arr.len() != 3 {
        return Err(behaviour_refusal(
            what,
            format!("sheen color has {} components, expected 3", color_arr.len()),
        ));
    }
    let mut sheen_color = [0.0; 3];
    for (i, c) in color_arr.iter().enumerate() {
        let v = c.as_f64().ok_or_else(|| {
            GwbError::field(format!("{what}: sheen color component {i} is not a number"))
        })?;
        if !(0.0..=1.0).contains(&v) {
            return Err(behaviour_refusal(
                what,
                format!("sheen color component {i} is {v}, outside [0, 1]"),
            ));
        }
        sheen_color[i] = v;
    }
    let sheen_roughness = f64_field(sheen, "roughness", what)?;
    let gloss_roughness = f64_field(m, "gloss_roughness", what)?;
    for (name, v) in [
        ("sheen roughness", sheen_roughness),
        ("gloss_roughness", gloss_roughness),
    ] {
        if !(0.0..=1.0).contains(&v) {
            return Err(behaviour_refusal(
                what,
                format!("{name} is {v}, outside [0, 1]"),
            ));
        }
    }
    let mut base_colors = Vec::new();
    if let Some(map) = m.get("base_colors").and_then(Value::as_object) {
        for (name, rgb) in map {
            let arr = rgb.as_array().ok_or_else(|| {
                GwbError::field(format!("{what}: base colour for `{name}` is not an array"))
            })?;
            if arr.len() != 3 {
                return Err(behaviour_refusal(
                    what,
                    format!("base colour for `{name}` has {} components, expected 3", arr.len()),
                ));
            }
            let mut color = [0.0; 3];
            for (i, c) in arr.iter().enumerate() {
                let v = c.as_f64().ok_or_else(|| {
                    GwbError::field(format!(
                        "{what}: base colour for `{name}` component {i} is not a number"
                    ))
                })?;
                if !(0.0..=1.0).contains(&v) {
                    return Err(behaviour_refusal(
                        what,
                        format!("base colour for `{name}` component {i} is {v}, outside [0, 1]"),
                    ));
                }
                color[i] = v;
            }
            base_colors.push((name.clone(), color));
        }
    }
    Ok(Some(MaterialTreatment {
        treatment,
        sheen_color,
        sheen_roughness,
        gloss_roughness,
        base_colors,
    }))
}

impl BehaviourDoc {
    pub fn parse(loaded: LoadedDoc) -> GwbResult<BehaviourDoc> {
        let doc = &loaded.value;
        let format = str_field(doc, "format", "behaviour document")?;
        if format != "garment-behaviour/1" {
            return Err(GwbError::new(
                "GWB-INPUT-KIND",
                format!("behaviour reader consumes garment-behaviour/1 only; got `{format}`"),
            ));
        }
        let id = str_field(doc, "id", "behaviour document")?.to_string();
        let template_id = str_field(doc, "template", "behaviour document")?.to_string();
        let default_entry = doc.get("default").ok_or_else(|| {
            GwbError::field("behaviour document: missing `default` behaviour".into())
        })?;
        let default = parse_panel_behaviour(default_entry, "*", "behaviour document default")?;
        let mut panels = Vec::new();
        if let Some(list) = doc.get("panels").and_then(Value::as_array) {
            for entry in list {
                let name = str_field(entry, "panel", "behaviour document panels")?.to_string();
                if panels.iter().any(|p: &PanelBehaviour| p.panel == name) {
                    return Err(behaviour_refusal(
                        "behaviour document",
                        format!("panel `{name}` is classified twice"),
                    ));
                }
                panels.push(parse_panel_behaviour(
                    entry,
                    &name,
                    "behaviour document panels",
                )?);
            }
        }
        let material = parse_material(doc)?;
        Ok(BehaviourDoc {
            loaded,
            id,
            template_id,
            default,
            panels,
            material,
        })
    }

    /// The effective behaviour of one panel: its override if
    /// the document names one, else the garment default.
    pub fn behaviour_of(&self, panel: &str) -> &PanelBehaviour {
        self.panels
            .iter()
            .find(|p| p.panel == panel)
            .unwrap_or(&self.default)
    }

    /// Every corrective channel name this document declares,
    /// in document order (default first, then panels).
    pub fn corrective_channels(&self) -> Vec<&str> {
        let mut out = Vec::new();
        for c in &self.default.correctives {
            out.push(c.channel.as_str());
        }
        for p in &self.panels {
            for c in &p.correctives {
                out.push(c.channel.as_str());
            }
        }
        out
    }
}
