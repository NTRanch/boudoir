//! The `garment-template/1`, `garment-template/2`,
//! `hair-template/1`, and `body-parameters/1` reader and
//! binder — the clothing family's template law, homed in
//! the garment-build crate on 2026-12-02. `/2` is `/1` plus
//! the optional `state_anatomy` block (garment state-effects
//! programme S1, 2026-12-03): the declarations of what
//! states a garment can be in — tear lines, displacement
//! channels, fasteners, wet response — frozen with the
//! pattern, because channel names are governed vocabulary.
//! A `/2` template with no `state_anatomy` is a stateless
//! garment and behaves exactly as `/1`; `/1` documents
//! remain valid and refuse every state operation by name. Lineage: ported from torogao-garment's
//! template reader (NTRanch-side, same estate; the garment
//! programme's Lane A tooling of record) into boudoir's
//! registry module, where it gained the E2E-4
//! GTM-STATION-BIND law; boudoir's module is now a re-export
//! of this one, so the enrolled catalogue's own law executes
//! here unchanged — one implementation, in the crate.
//!
//! The formats are the shared contract (see the programme
//! FORMAT.md): parametric pattern data relative to a body,
//! field-strict documents, a closed body-quantity
//! vocabulary, bounded parameters, and a pure deterministic
//! binding to resolved measurements.
//!
//! Refusals are typed with the contract's `GTM-*` codes.

use std::collections::BTreeMap;
use std::fmt;

use serde_json::{Map, Value};

use crate::canonical::{sha256_hex, to_canonical_a as to_canonical_json};

/// Document size bound shared with the format contract.
pub const MAX_DOC_BYTES: usize = 4 * 1024 * 1024;

const QUANTITIES: &[&str] = &[
    "height",
    "circumference:neck",
    "circumference:bust",
    "circumference:underbust",
    "circumference:waist",
    "circumference:hip",
    "circumference:thigh",
    "circumference:calf",
    "circumference:ankle",
    "circumference:upper_arm",
    "circumference:forearm",
    "circumference:wrist",
    "length:torso",
    "length:leg",
    "length:upper_leg",
    "length:lower_leg",
    "length:arm",
    "length:upper_arm",
    "length:lower_arm",
    "width:shoulder",
    "width:hip",
    "head:circumference",
    "head:height",
];

const STATIONS: &[&str] = &[
    "circumference:neck",
    "circumference:bust",
    "circumference:underbust",
    "circumference:waist",
    "circumference:hip",
    "circumference:thigh",
    "circumference:calf",
    "circumference:ankle",
    "circumference:upper_arm",
    "circumference:forearm",
    "circumference:wrist",
    "head:circumference",
];

/// A typed refusal: stable `GTM-*` code + a message naming
/// the offending field, id, or quantity.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GarmentError {
    pub code: &'static str,
    pub message: String,
}

impl GarmentError {
    pub(crate) fn new(code: &'static str, message: String) -> Self {
        GarmentError { code, message }
    }
}

impl fmt::Display for GarmentError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.code, self.message)
    }
}

impl std::error::Error for GarmentError {}

pub type GarmentResult<T> = Result<T, GarmentError>;

fn refusal(code: &'static str, msg: impl Into<String>) -> GarmentError {
    GarmentError::new(code, msg.into())
}

// --- strict document access ----------------------------------------------

struct Doc<'a> {
    map: &'a Map<String, Value>,
    ctx: String,
}

impl<'a> Doc<'a> {
    fn new(value: &'a Value, ctx: &str, allowed: &[&str]) -> GarmentResult<Doc<'a>> {
        let map = value
            .as_object()
            .ok_or_else(|| refusal("GTM-PARSE", format!("{ctx}: expected an object")))?;
        let mut keys: Vec<&String> = map.keys().collect();
        keys.sort();
        for key in keys {
            if !allowed.contains(&key.as_str()) {
                return Err(refusal(
                    "GTM-FIELD",
                    format!("{ctx}: unknown field `{key}`"),
                ));
            }
        }
        Ok(Doc {
            map,
            ctx: ctx.to_string(),
        })
    }

    fn sub(&self, field: &str, allowed: &[&str]) -> GarmentResult<Doc<'a>> {
        let raw = self.need(field)?;
        Doc::new(raw, &format!("{}.{}", self.ctx, field), allowed)
    }

    fn need(&self, field: &str) -> GarmentResult<&'a Value> {
        self.map.get(field).ok_or_else(|| {
            refusal(
                "GTM-PARSE",
                format!("{}: missing required field `{field}`", self.ctx),
            )
        })
    }

    fn get(&self, field: &str) -> Option<&'a Value> {
        self.map.get(field)
    }

    fn string(&self, field: &str) -> GarmentResult<String> {
        self.need(field)?
            .as_str()
            .map(str::to_string)
            .ok_or_else(|| {
                refusal(
                    "GTM-PARSE",
                    format!("{}: field `{field}` must be a string", self.ctx),
                )
            })
    }

    fn string_opt(&self, field: &str) -> GarmentResult<Option<String>> {
        match self.map.get(field) {
            None => Ok(None),
            Some(v) => v.as_str().map(|s| Some(s.to_string())).ok_or_else(|| {
                refusal(
                    "GTM-PARSE",
                    format!("{}: field `{field}` must be a string", self.ctx),
                )
            }),
        }
    }

    fn number(&self, field: &str) -> GarmentResult<f64> {
        let v = self.need(field)?.as_f64().ok_or_else(|| {
            refusal(
                "GTM-PARSE",
                format!("{}: field `{field}` must be a number", self.ctx),
            )
        })?;
        if !v.is_finite() {
            return Err(refusal(
                "GTM-BOUND",
                format!("{}: field `{field}` must be finite", self.ctx),
            ));
        }
        Ok(v)
    }

    fn number_opt(&self, field: &str) -> GarmentResult<Option<f64>> {
        match self.map.get(field) {
            None => Ok(None),
            Some(raw) => {
                let v = raw.as_f64().ok_or_else(|| {
                    refusal(
                        "GTM-PARSE",
                        format!("{}: field `{field}` must be a number", self.ctx),
                    )
                })?;
                if !v.is_finite() {
                    return Err(refusal(
                        "GTM-BOUND",
                        format!("{}: field `{field}` must be finite", self.ctx),
                    ));
                }
                Ok(Some(v))
            }
        }
    }
}

pub(crate) fn valid_id(id: &str, ctx: &str) -> GarmentResult<()> {
    let ok = !id.is_empty()
        && id.len() <= 64
        && id
            .chars()
            .next()
            .map(|c| c.is_ascii_alphanumeric())
            .unwrap_or(false)
        && id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '.');
    if !ok {
        return Err(refusal(
            "GTM-ID",
            format!("{ctx}: id `{id}` is malformed or over 64 bytes"),
        ));
    }
    Ok(())
}

fn valid_param_name(name: &str, ctx: &str) -> GarmentResult<()> {
    let mut chars = name.chars();
    let ok = matches!(chars.next(), Some(c) if c.is_ascii_lowercase())
        && chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_');
    if !ok {
        return Err(refusal(
            "GTM-ID",
            format!("{ctx}: name `{name}` must match [a-z][a-z0-9_]*"),
        ));
    }
    Ok(())
}

fn parse_json(text: &str) -> GarmentResult<Value> {
    if text.len() > MAX_DOC_BYTES {
        return Err(refusal(
            "GTM-PARSE",
            format!("document over the {MAX_DOC_BYTES} byte bound"),
        ));
    }
    serde_json::from_str(text).map_err(|e| refusal("GTM-PARSE", format!("malformed JSON: {e}")))
}

// --- provenance ------------------------------------------------------------

#[derive(Debug, Clone, PartialEq)]
pub struct Provenance {
    pub class: String,
    pub source: String,
    pub note: Option<String>,
}

fn read_provenance(doc: &Doc<'_>) -> GarmentResult<Provenance> {
    let sub = doc.sub("provenance", &["class", "source", "note"])?;
    let class = sub.string("class")?;
    if class != "authored" && class != "derived-from-canon" {
        return Err(refusal(
            "GTM-BOUND",
            format!("provenance: class `{class}` is not authored | derived-from-canon"),
        ));
    }
    let source = sub.string("source")?;
    if source.is_empty() {
        return Err(refusal(
            "GTM-BOUND",
            "provenance: source must name the drafting basis or canon artefact",
        ));
    }
    Ok(Provenance {
        class,
        source,
        note: sub.string_opt("note")?,
    })
}

// --- parameters --------------------------------------------------------------

#[derive(Debug, Clone, PartialEq)]
pub struct Parameter {
    pub name: String,
    pub default: f64,
    pub min: f64,
    pub max: f64,
}

fn read_parameters(doc: &Doc<'_>) -> GarmentResult<Vec<Parameter>> {
    let raw = doc.need("parameters")?;
    let items = raw
        .as_array()
        .ok_or_else(|| refusal("GTM-PARSE", "parameters: must be an array"))?;
    if items.len() > 64 {
        return Err(refusal(
            "GTM-BOUND",
            format!("parameters: {} over the 64 bound", items.len()),
        ));
    }
    let mut out: Vec<Parameter> = Vec::new();
    for (i, item) in items.iter().enumerate() {
        let ictx = format!("parameters[{i}]");
        let d = Doc::new(item, &ictx, &["name", "default", "min", "max"])?;
        let name = d.string("name")?;
        valid_param_name(&name, &ictx)?;
        if out.iter().any(|p: &Parameter| p.name == name) {
            return Err(refusal(
                "GTM-ID",
                format!("{ictx}: duplicate parameter `{name}`"),
            ));
        }
        let (default, min, max) = (d.number("default")?, d.number("min")?, d.number("max")?);
        for (label, v) in [("default", default), ("min", min), ("max", max)] {
            if !(0.0..=1.0).contains(&v) {
                return Err(refusal(
                    "GTM-BOUND",
                    format!("{ictx}: `{name}` {label} {v} outside [0, 1]"),
                ));
            }
        }
        if !(min <= default && default <= max) {
            return Err(refusal(
                "GTM-BOUND",
                format!("{ictx}: `{name}` must satisfy min <= default <= max"),
            ));
        }
        out.push(Parameter {
            name,
            default,
            min,
            max,
        });
    }
    Ok(out)
}

fn effective(
    params: &[Parameter],
    assignment: &Map<String, Value>,
) -> GarmentResult<BTreeMap<String, f64>> {
    let mut values: BTreeMap<String, f64> =
        params.iter().map(|p| (p.name.clone(), p.default)).collect();
    let mut names: Vec<&String> = assignment.keys().collect();
    names.sort();
    for name in names {
        let declared = params.iter().find(|p| &p.name == name).ok_or_else(|| {
            refusal(
                "GTM-PARAM-UNKNOWN",
                format!("assignment names undeclared parameter `{name}`"),
            )
        })?;
        let v = assignment[name]
            .as_f64()
            .ok_or_else(|| refusal("GTM-PARSE", format!("assignment `{name}` must be a number")))?;
        if !v.is_finite() || v < declared.min || v > declared.max {
            return Err(refusal(
                "GTM-PARAM-RANGE",
                format!(
                    "assignment `{name}` = {v} outside [{}, {}]",
                    declared.min, declared.max
                ),
            ));
        }
        values.insert(name.clone(), v);
    }
    Ok(values)
}

// --- measurements ------------------------------------------------------------

#[derive(Debug, Clone, PartialEq)]
pub enum Measurement {
    Const(f64),
    Body {
        quantity: String,
        scale: Scale,
        offset_m: f64,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub enum Scale {
    Literal(f64),
    Param(String),
}

fn read_measurement(raw: &Value, params: &[Parameter], ctx: &str) -> GarmentResult<Measurement> {
    let d = Doc::new(
        raw,
        ctx,
        &["body", "const_m", "scale", "scale_param", "offset_m"],
    )?;
    match (d.get("body"), d.get("const_m")) {
        (Some(_), None) => {
            let quantity = d.string("body")?;
            if !QUANTITIES.contains(&quantity.as_str()) {
                return Err(refusal(
                    "GTM-BODY-UNKNOWN",
                    format!("{ctx}: body quantity `{quantity}` is outside the vocabulary"),
                ));
            }
            let scale = match (d.get("scale"), d.get("scale_param")) {
                (Some(_), None) => {
                    let v = d.number("scale")?;
                    if !(0.0..=4.0).contains(&v) {
                        return Err(refusal(
                            "GTM-BOUND",
                            format!("{ctx}: scale {v} outside [0, 4]"),
                        ));
                    }
                    Scale::Literal(v)
                }
                (None, Some(_)) => {
                    let name = d.string("scale_param")?;
                    if !params.iter().any(|p| p.name == name) {
                        return Err(refusal(
                            "GTM-PARAM-UNKNOWN",
                            format!("{ctx}: scale_param names undeclared parameter `{name}`"),
                        ));
                    }
                    Scale::Param(name)
                }
                _ => {
                    return Err(refusal(
                        "GTM-PARSE",
                        format!("{ctx}: exactly one of `scale` / `scale_param`"),
                    ));
                }
            };
            let offset_m = d.number_opt("offset_m")?.unwrap_or(0.0);
            if !(-1.0..=1.0).contains(&offset_m) {
                return Err(refusal(
                    "GTM-BOUND",
                    format!("{ctx}: offset_m {offset_m} outside [-1, 1]"),
                ));
            }
            Ok(Measurement::Body {
                quantity,
                scale,
                offset_m,
            })
        }
        (None, Some(_)) => {
            if d.get("scale").is_some()
                || d.get("scale_param").is_some()
                || d.get("offset_m").is_some()
            {
                return Err(refusal(
                    "GTM-FIELD",
                    format!("{ctx}: a const measurement carries no scale/offset fields"),
                ));
            }
            let v = d.number("const_m")?;
            if !(0.0 < v && v <= 4.0) {
                return Err(refusal(
                    "GTM-BOUND",
                    format!("{ctx}: const_m {v} outside (0, 4]"),
                ));
            }
            Ok(Measurement::Const(v))
        }
        _ => Err(refusal(
            "GTM-PARSE",
            format!("{ctx}: exactly one of `body` / `const_m`"),
        )),
    }
}

fn measure(
    m: &Measurement,
    body: &Body,
    values: &BTreeMap<String, f64>,
    ctx: &str,
) -> GarmentResult<f64> {
    let v = match m {
        Measurement::Const(c) => *c,
        Measurement::Body {
            quantity,
            scale,
            offset_m,
        } => {
            let base = body.quantities.get(quantity).ok_or_else(|| {
                refusal(
                    "GTM-BODY-MISSING",
                    format!(
                        "{ctx}: body `{}` does not carry quantity `{quantity}`",
                        body.id
                    ),
                )
            })?;
            let s = match scale {
                Scale::Literal(v) => *v,
                Scale::Param(name) => values[name],
            };
            base * s + offset_m
        }
    };
    if v <= 0.0 || !v.is_finite() {
        return Err(refusal(
            "GTM-RESOLVE-NONPOS",
            format!("{ctx}: measurement resolves to {v} m, not a positive length"),
        ));
    }
    Ok(v)
}

// --- body --------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq)]
pub struct Body {
    pub id: String,
    pub quantities: BTreeMap<String, f64>,
    pub station_z: BTreeMap<String, f64>,
    pub provenance: Option<Provenance>,
    document: Value,
}

impl Body {
    pub fn parse(text: &str) -> GarmentResult<Body> {
        let value = parse_json(text)?;
        Body::from_value(&value)
    }

    pub fn from_value(value: &Value) -> GarmentResult<Body> {
        let d = Doc::new(
            value,
            "body-parameters",
            &["format", "id", "quantities", "station_z", "provenance"],
        )?;
        if d.string("format")? != "body-parameters/1" {
            return Err(refusal(
                "GTM-FORMAT",
                "body: format is not body-parameters/1",
            ));
        }
        let id = d.string("id")?;
        valid_id(&id, "body")?;
        let qraw = d.need("quantities")?;
        let qmap = qraw
            .as_object()
            .ok_or_else(|| refusal("GTM-PARSE", "body.quantities: expected an object"))?;
        if qmap.is_empty() {
            return Err(refusal(
                "GTM-BOUND",
                "body.quantities: a body carries at least one quantity",
            ));
        }
        let mut quantities = BTreeMap::new();
        for (name, raw) in qmap.iter() {
            if !QUANTITIES.contains(&name.as_str()) {
                return Err(refusal(
                    "GTM-BODY-UNKNOWN",
                    format!("body.quantities: quantity `{name}` is outside the vocabulary"),
                ));
            }
            let v = raw.as_f64().ok_or_else(|| {
                refusal(
                    "GTM-PARSE",
                    format!("body.quantities.{name}: must be a number"),
                )
            })?;
            if !v.is_finite() || !(0.0 < v && v <= 4.0) {
                return Err(refusal(
                    "GTM-BOUND",
                    format!("body.quantities.{name}: {v} outside (0, 4] metres"),
                ));
            }
            quantities.insert(name.clone(), v);
        }
        let mut station_z = BTreeMap::new();
        if let Some(zraw) = d.get("station_z") {
            let zmap = zraw
                .as_object()
                .ok_or_else(|| refusal("GTM-PARSE", "body.station_z: expected an object"))?;
            for (name, raw) in zmap.iter() {
                if !STATIONS.contains(&name.as_str()) {
                    return Err(refusal(
                        "GTM-BODY-UNKNOWN",
                        format!("body.station_z: `{name}` is not a circumference station"),
                    ));
                }
                let v = raw.as_f64().ok_or_else(|| {
                    refusal(
                        "GTM-PARSE",
                        format!("body.station_z.{name}: must be a number"),
                    )
                })?;
                if !v.is_finite() || !(0.0..=4.0).contains(&v) {
                    return Err(refusal(
                        "GTM-BOUND",
                        format!("body.station_z.{name}: {v} outside [0, 4] metres"),
                    ));
                }
                station_z.insert(name.clone(), v);
            }
        }
        let provenance = if d.get("provenance").is_some() {
            Some(read_provenance(&d)?)
        } else {
            None
        };
        Ok(Body {
            id,
            quantities,
            station_z,
            provenance,
            document: value.clone(),
        })
    }

    pub fn freeze_sha256(&self) -> String {
        sha256_hex(to_canonical_json(&self.document).as_bytes())
    }
}

// --- templates -----------------------------------------------------------------

#[derive(Debug, Clone, PartialEq)]
pub struct Panel {
    pub name: String,
    pub anchor_station: String,
    pub anchor_offset_m: f64,
    pub width: Option<Measurement>,
    pub circumference: Option<Measurement>,
    pub height: Measurement,
    pub material: String,
}

// --- state anatomy (garment-template/2) --------------------------------------
//
// The declarations of what states a garment can be in
// (DESIGN.md §2 of the garment state-effects programme).
// Anatomy is a property of the pattern: a tear line runs
// along a seam the pattern has, a displacement channel
// names panels the pattern defines, a fastener is a
// construction element — so the declarations freeze with
// the template, and state channels everywhere else (the
// instance document, clips) validate against them. Each
// block is optional; absence declares the effect does not
// exist for this garment. All scalars are range-checked at
// read; a violation refuses naming the field and the
// number (the family's GTM-BOUND pattern).

/// One authored tear line: a polyline in the panel's
/// parameter space ((u, v) = ring fraction × arc fraction,
/// the loft's natural parameterization), the maximum lip
/// separation at extent 1, and the fray band width.
#[derive(Debug, Clone, PartialEq)]
pub struct TearDecl {
    pub id: String,
    pub panel: String,
    pub line: Vec<[f64; 2]>,
    pub lip_lift_m: f64,
    pub fray_m: f64,
}

/// One displacement channel: a governed `Grm_` name, the
/// panel region it moves, and the field rule the builder
/// generates the morph from (S2's machinery; S1 carries
/// the declaration and its law only).
#[derive(Debug, Clone, PartialEq)]
pub struct DisplacementDecl {
    pub channel: String,
    pub panel: String,
    pub region_u: [f64; 2],
    pub region_v: [f64; 2],
    /// Field kind — a closed set; `surface_slide` (follow
    /// the body surface) is the only kind `/2` names.
    pub field_kind: String,
    pub dir_uv: [f64; 2],
    pub max_slide_m: f64,
    /// Region-edge falloff law — a closed set; `smooth` is
    /// the only law `/2` names.
    pub falloff: String,
}

/// One fastener: a construction element whose opening
/// drives the don/doff state machine's `loosened` state.
#[derive(Debug, Clone, PartialEq)]
pub struct FastenerDecl {
    pub id: String,
    /// continuous | clasp | strap (closed set).
    pub kind: String,
    pub panels: Vec<String>,
}

/// The wet response block: the material curves at wet = 1
/// and the cling geometry term. `cling_channel` names the
/// generated cling morph's channel (DESIGN §3.2: cling is
/// declared here, not in the displacements list, because
/// the wet scalar drives it).
#[derive(Debug, Clone, PartialEq)]
pub struct WetDecl {
    /// Albedo multiplier at wet = 1, per material slot.
    pub darken: f64,
    /// Dry end of the dry→wet roughness range.
    pub roughness_hi: f64,
    /// Wet end of the dry→wet roughness range.
    pub roughness_lo: f64,
    /// Fraction of panel offset closed at wet = 1.
    pub cling_max: f64,
    /// Thin-surface transmission term at wet = 1.
    pub translucency: f64,
    pub cling_channel: Option<String>,
}

/// A template's whole state anatomy. An anatomy with no
/// displacements and no cling channel declares no state
/// channels; state operations against it refuse by name.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct StateAnatomy {
    pub tears: Vec<TearDecl>,
    pub displacements: Vec<DisplacementDecl>,
    pub fasteners: Vec<FastenerDecl>,
    pub wet: Option<WetDecl>,
}

impl StateAnatomy {
    /// Every governed state channel this anatomy declares:
    /// the displacement channels, plus the wet block's
    /// cling channel when one is named.
    pub fn channels(&self) -> Vec<&str> {
        let mut out: Vec<&str> = self
            .displacements
            .iter()
            .map(|d| d.channel.as_str())
            .collect();
        if let Some(w) = &self.wet {
            if let Some(c) = &w.cling_channel {
                out.push(c.as_str());
            }
        }
        out
    }

    /// The displacement declaration for a channel, if the
    /// anatomy declares one under that name.
    pub fn displacement(&self, channel: &str) -> Option<&DisplacementDecl> {
        self.displacements.iter().find(|d| d.channel == channel)
    }

    /// The wet block's cling channel name, when the wet
    /// block names one (S4).
    pub fn cling_channel_name(&self) -> Option<&str> {
        self.wet
            .as_ref()
            .and_then(|w| w.cling_channel.as_deref())
    }

    /// Whether a channel name is the wet block's cling
    /// channel (S4).
    pub fn is_cling_channel(&self, channel: &str) -> bool {
        self.cling_channel_name() == Some(channel)
    }
}

fn valid_channel_name(name: &str, ctx: &str) -> GarmentResult<()> {
    let rest = name.strip_prefix("Grm_");
    let ok = match rest {
        Some(r) => {
            !r.is_empty()
                && name.len() <= 64
                && r.chars()
                    .next()
                    .map(|c| c.is_ascii_alphabetic())
                    .unwrap_or(false)
                && r.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
        }
        None => false,
    };
    if !ok {
        return Err(refusal(
            "GTM-ID",
            format!(
                "{ctx}: channel `{name}` is not a governed Grm_ name \
                 (Grm_ + [A-Za-z][A-Za-z0-9_]*)"
            ),
        ));
    }
    Ok(())
}

fn anatomy_panel(panels: &[Panel], name: &str, ctx: &str) -> GarmentResult<()> {
    if panels.iter().any(|p| p.name == name) {
        Ok(())
    } else {
        Err(refusal(
            "GTM-STATE-PANEL",
            format!(
                "{ctx}: panel `{name}` is not declared by this template \
                 (state anatomy names the pattern's own panels only)"
            ),
        ))
    }
}

fn anatomy_number(d: &Doc<'_>, field: &str, lo: f64, hi: f64, ctx: &str) -> GarmentResult<f64> {
    let v = d.number(field)?;
    if !(lo <= v && v <= hi) {
        return Err(refusal(
            "GTM-BOUND",
            format!("{ctx}: `{field}` is {v}, outside [{lo}, {hi}]"),
        ));
    }
    Ok(v)
}

fn read_state_anatomy(raw: &Value, panels: &[Panel]) -> GarmentResult<StateAnatomy> {
    let ctx = "state_anatomy";
    let d = Doc::new(raw, ctx, &["tears", "displacements", "fasteners", "wet"])?;
    let mut anatomy = StateAnatomy::default();
    let mut channels: Vec<String> = Vec::new();

    if let Some(raw_tears) = d.get("tears") {
        let items = raw_tears
            .as_array()
            .ok_or_else(|| refusal("GTM-PARSE", "state_anatomy.tears: must be an array"))?;
        if items.len() > 32 {
            return Err(refusal(
                "GTM-BOUND",
                format!("state_anatomy.tears: {} over the 32 bound", items.len()),
            ));
        }
        for (i, item) in items.iter().enumerate() {
            let ictx = format!("state_anatomy.tears[{i}]");
            let td = Doc::new(
                item,
                &ictx,
                &["id", "panel", "line", "lip_lift_m", "fray_m"],
            )?;
            let id = td.string("id")?;
            valid_id(&id, &ictx)?;
            if anatomy.tears.iter().any(|t: &TearDecl| t.id == id) {
                return Err(refusal(
                    "GTM-ID",
                    format!("{ictx}: duplicate tear id `{id}`"),
                ));
            }
            let panel = td.string("panel")?;
            anatomy_panel(panels, &panel, &ictx)?;
            let line_raw = td.need("line")?;
            let points = line_raw.as_array().ok_or_else(|| {
                refusal(
                    "GTM-PARSE",
                    format!("{ictx}.line: must be an array of [u, v] points"),
                )
            })?;
            if points.len() < 2 || points.len() > 64 {
                return Err(refusal(
                    "GTM-BOUND",
                    format!(
                        "{ictx}.line: {} points outside [2, 64] — a tear line is a polyline",
                        points.len()
                    ),
                ));
            }
            let mut line = Vec::new();
            for (j, point) in points.iter().enumerate() {
                let pair = point.as_array().ok_or_else(|| {
                    refusal(
                        "GTM-PARSE",
                        format!("{ictx}.line[{j}]: must be a [u, v] pair"),
                    )
                })?;
                if pair.len() != 2 {
                    return Err(refusal(
                        "GTM-PARSE",
                        format!("{ictx}.line[{j}]: must be a [u, v] pair"),
                    ));
                }
                let (u, v) = (
                    pair[0].as_f64().ok_or_else(|| {
                        refusal("GTM-PARSE", format!("{ictx}.line[{j}]: u must be a number"))
                    })?,
                    pair[1].as_f64().ok_or_else(|| {
                        refusal("GTM-PARSE", format!("{ictx}.line[{j}]: v must be a number"))
                    })?,
                );
                if !u.is_finite()
                    || !v.is_finite()
                    || !(0.0..=1.0).contains(&u)
                    || !(0.0..=1.0).contains(&v)
                {
                    return Err(refusal(
                        "GTM-BOUND",
                        format!(
                            "{ictx}.line[{j}]: point [{u}, {v}] is outside the panel \
                             parameter bounds [0, 1] x [0, 1]"
                        ),
                    ));
                }
                line.push([u, v]);
            }
            let lip_lift_m = td.number("lip_lift_m")?;
            if !(0.0 < lip_lift_m && lip_lift_m <= 0.05) {
                return Err(refusal(
                    "GTM-BOUND",
                    format!("{ictx}: `lip_lift_m` is {lip_lift_m}, outside (0, 0.05]"),
                ));
            }
            let fray_m = anatomy_number(&td, "fray_m", 0.0, 0.02, &ictx)?;
            anatomy.tears.push(TearDecl {
                id,
                panel,
                line,
                lip_lift_m,
                fray_m,
            });
        }
    }

    if let Some(raw_disps) = d.get("displacements") {
        let items = raw_disps
            .as_array()
            .ok_or_else(|| refusal("GTM-PARSE", "state_anatomy.displacements: must be an array"))?;
        if items.len() > 32 {
            return Err(refusal(
                "GTM-BOUND",
                format!(
                    "state_anatomy.displacements: {} over the 32 bound",
                    items.len()
                ),
            ));
        }
        for (i, item) in items.iter().enumerate() {
            let ictx = format!("state_anatomy.displacements[{i}]");
            let dd = Doc::new(
                item,
                &ictx,
                &["channel", "panel", "region", "field", "falloff"],
            )?;
            let channel = dd.string("channel")?;
            valid_channel_name(&channel, &ictx)?;
            if channels.contains(&channel) {
                return Err(refusal(
                    "GTM-STATE-CHANNEL",
                    format!("{ictx}: duplicate channel name `{channel}`"),
                ));
            }
            let panel = dd.string("panel")?;
            anatomy_panel(panels, &panel, &ictx)?;
            let region = dd.sub("region", &["u", "v"])?;
            let axis = |name: &str| -> GarmentResult<[f64; 2]> {
                let raw = region.need(name)?;
                let pair = raw.as_array().ok_or_else(|| {
                    refusal(
                        "GTM-PARSE",
                        format!("{ictx}.region.{name}: must be a [lo, hi] pair"),
                    )
                })?;
                if pair.len() != 2 {
                    return Err(refusal(
                        "GTM-PARSE",
                        format!("{ictx}.region.{name}: must be a [lo, hi] pair"),
                    ));
                }
                let (lo, hi) = (
                    pair[0].as_f64().ok_or_else(|| {
                        refusal(
                            "GTM-PARSE",
                            format!("{ictx}.region.{name}: lo must be a number"),
                        )
                    })?,
                    pair[1].as_f64().ok_or_else(|| {
                        refusal(
                            "GTM-PARSE",
                            format!("{ictx}.region.{name}: hi must be a number"),
                        )
                    })?,
                );
                if !lo.is_finite() || !hi.is_finite() || !(0.0 <= lo && lo < hi && hi <= 1.0) {
                    return Err(refusal(
                        "GTM-BOUND",
                        format!(
                            "{ictx}.region.{name}: [{lo}, {hi}] must satisfy \
                             0 <= lo < hi <= 1 (panel parameter bounds)"
                        ),
                    ));
                }
                Ok([lo, hi])
            };
            let region_u = axis("u")?;
            let region_v = axis("v")?;
            let field = dd.sub("field", &["kind", "dir_uv", "max_slide_m"])?;
            let field_kind = field.string("kind")?;
            if field_kind != "surface_slide" {
                return Err(refusal(
                    "GTM-BOUND",
                    format!(
                        "{ictx}.field: kind `{field_kind}` is not admitted \
                         (surface_slide is the closed set garment-template/2 names)"
                    ),
                ));
            }
            let dir_raw = field.need("dir_uv")?;
            let dir_pair = dir_raw.as_array().ok_or_else(|| {
                refusal(
                    "GTM-PARSE",
                    format!("{ictx}.field.dir_uv: must be a [du, dv] pair"),
                )
            })?;
            if dir_pair.len() != 2 {
                return Err(refusal(
                    "GTM-PARSE",
                    format!("{ictx}.field.dir_uv: must be a [du, dv] pair"),
                ));
            }
            let (du, dv) = (
                dir_pair[0].as_f64().ok_or_else(|| {
                    refusal(
                        "GTM-PARSE",
                        format!("{ictx}.field.dir_uv: du must be a number"),
                    )
                })?,
                dir_pair[1].as_f64().ok_or_else(|| {
                    refusal(
                        "GTM-PARSE",
                        format!("{ictx}.field.dir_uv: dv must be a number"),
                    )
                })?,
            );
            if !du.is_finite()
                || !dv.is_finite()
                || !(-1.0..=1.0).contains(&du)
                || !(-1.0..=1.0).contains(&dv)
                || (du == 0.0 && dv == 0.0)
            {
                return Err(refusal(
                    "GTM-BOUND",
                    format!(
                        "{ictx}.field.dir_uv: [{du}, {dv}] must lie in [-1, 1] x [-1, 1] \
                         and not be the zero direction"
                    ),
                ));
            }
            let max_slide_m = field.number("max_slide_m")?;
            if !(0.0 < max_slide_m && max_slide_m <= 0.5) {
                return Err(refusal(
                    "GTM-BOUND",
                    format!("{ictx}.field: `max_slide_m` is {max_slide_m}, outside (0, 0.5]"),
                ));
            }
            let falloff = dd.string("falloff")?;
            if falloff != "smooth" {
                return Err(refusal(
                    "GTM-BOUND",
                    format!(
                        "{ictx}: falloff `{falloff}` is not admitted \
                         (smooth is the closed set garment-template/2 names)"
                    ),
                ));
            }
            channels.push(channel.clone());
            anatomy.displacements.push(DisplacementDecl {
                channel,
                panel,
                region_u,
                region_v,
                field_kind,
                dir_uv: [du, dv],
                max_slide_m,
                falloff,
            });
        }
    }

    if let Some(raw_fasteners) = d.get("fasteners") {
        let items = raw_fasteners
            .as_array()
            .ok_or_else(|| refusal("GTM-PARSE", "state_anatomy.fasteners: must be an array"))?;
        if items.len() > 32 {
            return Err(refusal(
                "GTM-BOUND",
                format!("state_anatomy.fasteners: {} over the 32 bound", items.len()),
            ));
        }
        for (i, item) in items.iter().enumerate() {
            let ictx = format!("state_anatomy.fasteners[{i}]");
            let fd = Doc::new(item, &ictx, &["id", "kind", "panels"])?;
            let id = fd.string("id")?;
            valid_id(&id, &ictx)?;
            if anatomy.fasteners.iter().any(|f: &FastenerDecl| f.id == id) {
                return Err(refusal(
                    "GTM-ID",
                    format!("{ictx}: duplicate fastener id `{id}`"),
                ));
            }
            let kind = fd.string("kind")?;
            if !["continuous", "clasp", "strap"].contains(&kind.as_str()) {
                return Err(refusal(
                    "GTM-BOUND",
                    format!("{ictx}: fastener kind `{kind}` is not continuous | clasp | strap"),
                ));
            }
            let panels_raw = fd.need("panels")?;
            let panel_items = panels_raw.as_array().ok_or_else(|| {
                refusal(
                    "GTM-PARSE",
                    format!("{ictx}.panels: must be an array of panel names"),
                )
            })?;
            if panel_items.is_empty() || panel_items.len() > 16 {
                return Err(refusal(
                    "GTM-BOUND",
                    format!(
                        "{ictx}.panels: {} names outside [1, 16] — a fastener joins panels",
                        panel_items.len()
                    ),
                ));
            }
            let mut fastener_panels: Vec<String> = Vec::new();
            for raw_name in panel_items {
                let name = raw_name.as_str().ok_or_else(|| {
                    refusal("GTM-PARSE", format!("{ictx}.panels: names must be strings"))
                })?;
                anatomy_panel(panels, name, &ictx)?;
                if fastener_panels.iter().any(|n| n == name) {
                    return Err(refusal(
                        "GTM-ID",
                        format!("{ictx}.panels: panel `{name}` named twice"),
                    ));
                }
                fastener_panels.push(name.to_string());
            }
            anatomy.fasteners.push(FastenerDecl {
                id,
                kind,
                panels: fastener_panels,
            });
        }
    }

    if let Some(raw_wet) = d.get("wet") {
        let wctx = "state_anatomy.wet";
        let wd = Doc::new(
            raw_wet,
            wctx,
            &[
                "darken",
                "roughness_hi",
                "roughness_lo",
                "cling_max",
                "translucency",
                "cling_channel",
            ],
        )?;
        let darken = anatomy_number(&wd, "darken", 0.0, 1.0, wctx)?;
        let roughness_hi = anatomy_number(&wd, "roughness_hi", 0.0, 1.0, wctx)?;
        let roughness_lo = anatomy_number(&wd, "roughness_lo", 0.0, 1.0, wctx)?;
        if roughness_lo > roughness_hi {
            return Err(refusal(
                "GTM-BOUND",
                format!(
                    "{wctx}: `roughness_lo` is {roughness_lo}, above `roughness_hi` \
                     {roughness_hi} — the dry→wet range is [lo, hi]"
                ),
            ));
        }
        let cling_max = anatomy_number(&wd, "cling_max", 0.0, 1.0, wctx)?;
        let translucency = anatomy_number(&wd, "translucency", 0.0, 1.0, wctx)?;
        let cling_channel = wd.string_opt("cling_channel")?;
        if let Some(channel) = &cling_channel {
            valid_channel_name(channel, wctx)?;
            if channels.contains(channel) {
                return Err(refusal(
                    "GTM-STATE-CHANNEL",
                    format!("{wctx}: duplicate channel name `{channel}`"),
                ));
            }
            channels.push(channel.clone());
        }
        anatomy.wet = Some(WetDecl {
            darken,
            roughness_hi,
            roughness_lo,
            cling_max,
            translucency,
            cling_channel,
        });
    }

    Ok(anatomy)
}

#[derive(Debug, Clone, PartialEq)]
pub struct GarmentTemplate {
    pub id: String,
    pub version: u64,
    /// The format token this template was read under:
    /// `garment-template/1` or `garment-template/2`.
    pub token: &'static str,
    pub kind: String,
    pub provenance: Provenance,
    pub parameters: Vec<Parameter>,
    pub panels: Vec<Panel>,
    pub materials: Vec<(String, String)>,
    pub coverage: BTreeMap<String, f64>,
    /// `/2` only: the state anatomy, when the document
    /// declares one. `None` — every `/1` template, and a
    /// `/2` template with no `state_anatomy` block — is a
    /// stateless garment: it behaves exactly as `/1` and
    /// every state operation against it refuses by name.
    pub state_anatomy: Option<StateAnatomy>,
    document: Value,
}

impl GarmentTemplate {
    /// The displacement declaration for a state channel —
    /// the template-level state operation. A stateless
    /// template refuses by name (`GTM-STATELESS`); a
    /// stateful template that does not declare the channel
    /// refuses by name (`GTM-STATE-CHANNEL`).
    pub fn displacement_channel(&self, channel: &str) -> GarmentResult<&DisplacementDecl> {
        match &self.state_anatomy {
            None => Err(refusal(
                "GTM-STATELESS",
                format!(
                    "template `{}` is stateless ({} with no state_anatomy); \
                     state channel `{channel}` refuses",
                    self.id, self.token
                ),
            )),
            Some(anatomy) => anatomy.displacement(channel).ok_or_else(|| {
                refusal(
                    "GTM-STATE-CHANNEL",
                    format!(
                        "template `{}` declares no displacement channel `{channel}`",
                        self.id
                    ),
                )
            }),
        }
    }

    /// Whether this template's anatomy declares a state
    /// channel under this name (a displacement channel or
    /// the wet block's cling channel).
    pub fn declares_channel(&self, channel: &str) -> bool {
        match &self.state_anatomy {
            None => false,
            Some(anatomy) => anatomy.channels().contains(&channel),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct PullResponse {
    pub displacement: Option<Measurement>,
    pub settle_s: Option<f64>,
    pub overshoot: Option<bool>,
    pub residual_disorder: Option<f64>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct HairTemplate {
    pub id: String,
    pub version: u64,
    pub provenance: Provenance,
    pub parameters: Vec<Parameter>,
    pub hem: Measurement,
    pub volume_scale: f64,
    pub parting: String,
    pub colour_main: String,
    pub colour_accent: Option<String>,
    pub pull: Option<PullResponse>,
    document: Value,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Template {
    Garment(GarmentTemplate),
    Hair(HairTemplate),
}

fn read_header(d: &Doc<'_>) -> GarmentResult<(String, u64)> {
    let id = d.string("id")?;
    valid_id(&id, "template")?;
    let version = d
        .need("version")?
        .as_u64()
        .ok_or_else(|| refusal("GTM-PARSE", "template: version must be an unsigned integer"))?;
    if version < 1 {
        return Err(refusal("GTM-BOUND", "template: version must be >= 1"));
    }
    Ok((id, version))
}

fn read_garment(value: &Value, token: &'static str) -> GarmentResult<GarmentTemplate> {
    let ctx = "garment-template";
    // Field-strict by token: `state_anatomy` is a `/2`
    // field; a `/1` document carrying one refuses it as an
    // unknown field — the version token is the mechanism,
    // never a silent reinterpretation.
    let mut allowed: Vec<&str> = vec![
        "format",
        "id",
        "version",
        "kind",
        "provenance",
        "parameters",
        "panels",
        "materials",
        "coverage",
    ];
    if token == "garment-template/2" {
        allowed.push("state_anatomy");
    }
    let d = Doc::new(value, ctx, &allowed)?;
    let (id, version) = read_header(&d)?;
    let kind = d.string("kind")?;
    if !["garment", "undergarment", "outfit"].contains(&kind.as_str()) {
        return Err(refusal(
            "GTM-BOUND",
            format!("{ctx}: kind `{kind}` is not garment | undergarment | outfit"),
        ));
    }
    let provenance = read_provenance(&d)?;
    let parameters = read_parameters(&d)?;

    let materials_raw = d.need("materials")?;
    let materials_items = materials_raw
        .as_array()
        .ok_or_else(|| refusal("GTM-PARSE", "materials: must be an array"))?;
    if materials_items.is_empty() || materials_items.len() > 64 {
        return Err(refusal(
            "GTM-BOUND",
            format!("materials: count {} outside [1, 64]", materials_items.len()),
        ));
    }
    let mut materials: Vec<(String, String)> = Vec::new();
    for (i, item) in materials_items.iter().enumerate() {
        let md = Doc::new(item, &format!("materials[{i}]"), &["slot", "style"])?;
        let slot = md.string("slot")?;
        valid_param_name(&slot, "materials")?;
        if materials.iter().any(|(s, _)| *s == slot) {
            return Err(refusal(
                "GTM-ID",
                format!("materials: duplicate slot `{slot}`"),
            ));
        }
        let style = md.string("style")?;
        valid_id(&style, "materials")?;
        materials.push((slot, style));
    }

    let panels_raw = d.need("panels")?;
    let panel_items = panels_raw
        .as_array()
        .ok_or_else(|| refusal("GTM-PARSE", "panels: must be an array"))?;
    if panel_items.is_empty() || panel_items.len() > 256 {
        return Err(refusal(
            "GTM-BOUND",
            format!("panels: count {} outside [1, 256]", panel_items.len()),
        ));
    }
    let mut panels = Vec::new();
    for (i, item) in panel_items.iter().enumerate() {
        let pctx = format!("panels[{i}]");
        let pd = Doc::new(
            item,
            &pctx,
            &[
                "name",
                "anchor_station",
                "anchor_offset_m",
                "width",
                "circumference",
                "height",
                "material",
            ],
        )?;
        let name = pd.string("name")?;
        valid_param_name(&name, &pctx)?;
        if panels.iter().any(|p: &Panel| p.name == name) {
            return Err(refusal(
                "GTM-ID",
                format!("{pctx}: duplicate panel `{name}`"),
            ));
        }
        let anchor_station = pd.string("anchor_station")?;
        if !STATIONS.contains(&anchor_station.as_str()) {
            return Err(refusal(
                "GTM-BODY-UNKNOWN",
                format!("{pctx}: anchor_station `{anchor_station}` is not a circumference station"),
            ));
        }
        let anchor_offset_m = pd.number_opt("anchor_offset_m")?.unwrap_or(0.0);
        if !(-0.5..=0.5).contains(&anchor_offset_m) {
            return Err(refusal(
                "GTM-BOUND",
                format!("{pctx}: anchor_offset_m {anchor_offset_m} outside [-0.5, 0.5]"),
            ));
        }
        let (width, circumference) = match (pd.get("width"), pd.get("circumference")) {
            (Some(raw), None) => (
                Some(read_measurement(
                    raw,
                    &parameters,
                    &format!("{pctx}.width"),
                )?),
                None,
            ),
            (None, Some(raw)) => (
                None,
                Some(read_measurement(
                    raw,
                    &parameters,
                    &format!("{pctx}.circumference"),
                )?),
            ),
            _ => {
                return Err(refusal(
                    "GTM-PARSE",
                    format!("{pctx}: exactly one of `width` / `circumference`"),
                ));
            }
        };
        // Station-binding law for skirt panels (E2E-4 cure,
        // 2026-12-01): a skirt is anchored at its top station
        // and the builder's anchor-ring law drafts the anchor
        // ring to the panel's circumference, so a skirt
        // circumference bound to a different station's
        // quantity is drafted at that quantity's ratio
        // against the anchor loop. Prima's F3 skirt bound
        // hip x1.02 at the waist anchor and was refused
        // GWB-FIT (clearance min 0.0544 m at ease 1.758;
        // GARMENTS-RECORD §5). A skirt's circumference must
        // derive from the quantity at its anchor station;
        // the flare to the hip is the loft's, as the loft
        // follows the body rings. Other panel kinds keep the
        // general binding: waistbands, fractional front/back
        // panels, trousers and arm-sized sleeves legitimately
        // size from another station (corpus census, E2E-4).
        if name.to_lowercase().contains("skirt") {
            if let Some(Measurement::Body { quantity, .. }) = &circumference {
                if quantity != &anchor_station {
                    return Err(refusal(
                        "GTM-STATION-BIND",
                        format!(
                            "{pctx}: skirt panel `{name}` binds its circumference to \
                             `{quantity}` but is anchored at `{anchor_station}`; a \
                             skirt's circumference must derive from its anchor \
                             station's quantity (the loft supplies the flare)"
                        ),
                    ));
                }
            }
        }
        let height = read_measurement(pd.need("height")?, &parameters, &format!("{pctx}.height"))?;
        let material = pd.string("material")?;
        if !materials.iter().any(|(s, _)| *s == material) {
            return Err(refusal(
                "GTM-MATERIAL-UNKNOWN",
                format!("{pctx}: material slot `{material}` is not declared"),
            ));
        }
        panels.push(Panel {
            name,
            anchor_station,
            anchor_offset_m,
            width,
            circumference,
            height,
            material,
        });
    }

    let cdoc = d.sub("coverage", &["torso", "hip", "upper_leg", "leg", "arm"])?;
    let mut coverage = BTreeMap::new();
    for (region, raw) in cdoc.map.iter() {
        let v = raw
            .as_f64()
            .ok_or_else(|| refusal("GTM-PARSE", format!("coverage.{region}: must be a number")))?;
        if !v.is_finite() || !(0.0..=1.0).contains(&v) {
            return Err(refusal(
                "GTM-BOUND",
                format!("coverage.{region}: {v} outside [0, 1]"),
            ));
        }
        coverage.insert(region.clone(), v);
    }

    let state_anatomy = match d.get("state_anatomy") {
        Some(raw) => Some(read_state_anatomy(raw, &panels)?),
        None => None,
    };

    Ok(GarmentTemplate {
        id,
        version,
        token,
        kind,
        provenance,
        parameters,
        panels,
        materials,
        coverage,
        state_anatomy,
        document: value.clone(),
    })
}

fn read_hair(value: &Value) -> GarmentResult<HairTemplate> {
    let ctx = "hair-template";
    let d = Doc::new(
        value,
        ctx,
        &[
            "format",
            "id",
            "version",
            "provenance",
            "parameters",
            "hem",
            "volume_scale",
            "parting",
            "colour",
            "physics",
        ],
    )?;
    let (id, version) = read_header(&d)?;
    let provenance = read_provenance(&d)?;
    let parameters = read_parameters(&d)?;
    let hem = read_measurement(d.need("hem")?, &parameters, "hair.hem")?;
    let volume_scale = d.number("volume_scale")?;
    if !(0.25..=3.0).contains(&volume_scale) {
        return Err(refusal(
            "GTM-BOUND",
            format!("{ctx}: volume_scale {volume_scale} outside [0.25, 3]"),
        ));
    }
    let parting = d.string("parting")?;
    if !["left", "right", "centre", "none"].contains(&parting.as_str()) {
        return Err(refusal(
            "GTM-BOUND",
            format!("{ctx}: parting `{parting}` is not left | right | centre | none"),
        ));
    }
    let colour = d.sub("colour", &["main", "accent"])?;
    let colour_main = colour.string("main")?;
    valid_id(&colour_main, "hair.colour")?;
    let colour_accent = colour.string_opt("accent")?;
    if let Some(accent) = &colour_accent {
        valid_id(accent, "hair.colour")?;
    }
    let mut pull = None;
    if d.get("physics").is_some() {
        let physics = d.sub("physics", &["pull"])?;
        if physics.get("pull").is_some() {
            let p = physics.sub(
                "pull",
                &["displacement", "settle_s", "overshoot", "residual_disorder"],
            )?;
            let displacement = match p.get("displacement") {
                None => None,
                Some(raw) => Some(read_measurement(
                    raw,
                    &parameters,
                    "hair.physics.pull.displacement",
                )?),
            };
            let settle_s = p.number_opt("settle_s")?;
            if let Some(s) = settle_s {
                if !(0.0..=10.0).contains(&s) {
                    return Err(refusal(
                        "GTM-BOUND",
                        format!("hair.physics.pull: settle_s {s} outside [0, 10]"),
                    ));
                }
            }
            let overshoot = match p.get("overshoot") {
                None => None,
                Some(v) => Some(v.as_bool().ok_or_else(|| {
                    refusal(
                        "GTM-PARSE",
                        "hair.physics.pull: overshoot must be a boolean",
                    )
                })?),
            };
            let residual_disorder = p.number_opt("residual_disorder")?;
            if let Some(r) = residual_disorder {
                if !(0.0..=1.0).contains(&r) {
                    return Err(refusal(
                        "GTM-BOUND",
                        format!("hair.physics.pull: residual_disorder {r} outside [0, 1]"),
                    ));
                }
            }
            pull = Some(PullResponse {
                displacement,
                settle_s,
                overshoot,
                residual_disorder,
            });
        }
    }
    Ok(HairTemplate {
        id,
        version,
        provenance,
        parameters,
        hem,
        volume_scale,
        parting,
        colour_main,
        colour_accent,
        pull,
        document: value.clone(),
    })
}

impl Template {
    pub fn parse(text: &str) -> GarmentResult<Template> {
        let value = parse_json(text)?;
        Template::from_value(&value)
    }

    pub fn from_value(value: &Value) -> GarmentResult<Template> {
        // Probe only the format field here; the per-kind
        // readers then check the full field set strictly.
        let obj = value
            .as_object()
            .ok_or_else(|| refusal("GTM-PARSE", "template: expected an object"))?;
        let format = obj
            .get("format")
            .and_then(Value::as_str)
            .ok_or_else(|| refusal("GTM-PARSE", "template: missing string field `format`"))?;
        match format {
            "garment-template/1" => Ok(Template::Garment(read_garment(
                value,
                "garment-template/1",
            )?)),
            "garment-template/2" => Ok(Template::Garment(read_garment(
                value,
                "garment-template/2",
            )?)),
            "hair-template/1" => Ok(Template::Hair(read_hair(value)?)),
            other => Err(refusal(
                "GTM-FORMAT",
                format!(
                    "format `{other}` is not garment-template/1 | garment-template/2 \
                     | hair-template/1"
                ),
            )),
        }
    }

    pub fn id(&self) -> &str {
        match self {
            Template::Garment(g) => &g.id,
            Template::Hair(h) => &h.id,
        }
    }

    pub fn version(&self) -> u64 {
        match self {
            Template::Garment(g) => g.version,
            Template::Hair(h) => h.version,
        }
    }

    pub fn format(&self) -> &'static str {
        match self {
            Template::Garment(g) => g.token,
            Template::Hair(_) => "hair-template/1",
        }
    }

    /// The garment template's material (slot, style)
    /// pairs (empty for hair templates).
    pub fn material_pairs(&self) -> Vec<(String, String)> {
        match self {
            Template::Garment(g) => g.materials.clone(),
            Template::Hair(_) => Vec::new(),
        }
    }

    /// The state anatomy of a garment template, when its
    /// document declares one. Hair templates and stateless
    /// garment templates return `None`.
    pub fn state_anatomy(&self) -> Option<&StateAnatomy> {
        match self {
            Template::Garment(g) => g.state_anatomy.as_ref(),
            Template::Hair(_) => None,
        }
    }

    pub fn parameters(&self) -> &[Parameter] {
        match self {
            Template::Garment(g) => &g.parameters,
            Template::Hair(h) => &h.parameters,
        }
    }

    pub fn style_ids(&self) -> Vec<String> {
        match self {
            Template::Garment(g) => g.materials.iter().map(|(_, s)| s.clone()).collect(),
            Template::Hair(h) => {
                let mut ids = vec![h.colour_main.clone()];
                if let Some(accent) = &h.colour_accent {
                    ids.push(accent.clone());
                }
                ids
            }
        }
    }

    pub fn freeze_sha256(&self) -> String {
        let document = match self {
            Template::Garment(g) => &g.document,
            Template::Hair(h) => &h.document,
        };
        sha256_hex(to_canonical_json(document).as_bytes())
    }

    pub fn to_value(&self) -> Value {
        match self {
            Template::Garment(g) => g.document.clone(),
            Template::Hair(h) => h.document.clone(),
        }
    }
}

// --- binding -------------------------------------------------------------------

/// Binds a template to a body under an optional parameter
/// assignment. Pure: same inputs give byte-identical
/// canonical output.
pub fn resolve(
    template: &Template,
    body: &Body,
    assignment: &Map<String, Value>,
) -> GarmentResult<Value> {
    let values = effective(template.parameters(), assignment)?;
    let params_value = Value::Object(
        values
            .iter()
            .map(|(k, v)| (k.clone(), serde_json::json!(v)))
            .collect(),
    );
    let template_ref = serde_json::json!({
        "format": template.format(),
        "id": template.id(),
        "version": template.version(),
        "sha256": template.freeze_sha256(),
    });
    let body_ref = serde_json::json!({
        "id": body.id,
        "sha256": body.freeze_sha256(),
    });
    match template {
        Template::Garment(g) => {
            let mut panels = Vec::new();
            for panel in &g.panels {
                let pctx = format!("resolve.panel `{}`", panel.name);
                let mut po = Map::new();
                po.insert("name".into(), Value::String(panel.name.clone()));
                po.insert(
                    "anchor_station".into(),
                    Value::String(panel.anchor_station.clone()),
                );
                po.insert(
                    "anchor_offset_m".into(),
                    serde_json::json!(panel.anchor_offset_m),
                );
                if let Some(z) = body.station_z.get(&panel.anchor_station) {
                    po.insert(
                        "anchor_z_m".into(),
                        serde_json::json!(z + panel.anchor_offset_m),
                    );
                }
                if let Some(m) = &panel.width {
                    po.insert(
                        "width_m".into(),
                        serde_json::json!(measure(m, body, &values, &format!("{pctx}.width"))?),
                    );
                }
                if let Some(m) = &panel.circumference {
                    po.insert(
                        "circumference_m".into(),
                        serde_json::json!(measure(
                            m,
                            body,
                            &values,
                            &format!("{pctx}.circumference")
                        )?),
                    );
                }
                po.insert(
                    "height_m".into(),
                    serde_json::json!(measure(
                        &panel.height,
                        body,
                        &values,
                        &format!("{pctx}.height")
                    )?),
                );
                po.insert("material".into(), Value::String(panel.material.clone()));
                panels.push(Value::Object(po));
            }
            Ok(serde_json::json!({
                "format": "resolved-garment/1",
                "template": template_ref,
                "body": body_ref,
                "kind": g.kind,
                "parameters": params_value,
                "panels": panels,
                "materials": g.materials.iter()
                    .map(|(slot, style)| serde_json::json!({ "slot": slot, "style": style }))
                    .collect::<Vec<_>>(),
                "coverage": Value::Object(
                    g.coverage
                        .iter()
                        .map(|(k, v)| (k.clone(), serde_json::json!(v)))
                        .collect(),
                ),
            }))
        }
        Template::Hair(h) => {
            let mut out = serde_json::json!({
                "format": "resolved-hair/1",
                "template": template_ref,
                "body": body_ref,
                "parameters": params_value,
                "hem_m": measure(&h.hem, body, &values, "resolve.hem")?,
                "volume_scale": h.volume_scale,
                "parting": h.parting,
            });
            let out_obj = out.as_object_mut().expect("object just built");
            let mut colour = Map::new();
            colour.insert("main".into(), Value::String(h.colour_main.clone()));
            if let Some(accent) = &h.colour_accent {
                colour.insert("accent".into(), Value::String(accent.clone()));
            }
            out_obj.insert("colour".into(), Value::Object(colour));
            if let Some(pull) = &h.pull {
                let mut po = Map::new();
                if let Some(d) = &pull.displacement {
                    po.insert(
                        "displacement_m".into(),
                        serde_json::json!(measure(
                            d,
                            body,
                            &values,
                            "resolve.physics.pull.displacement"
                        )?),
                    );
                }
                if let Some(s) = pull.settle_s {
                    po.insert("settle_s".into(), serde_json::json!(s));
                }
                if let Some(o) = pull.overshoot {
                    po.insert("overshoot".into(), Value::Bool(o));
                }
                if let Some(r) = pull.residual_disorder {
                    po.insert("residual_disorder".into(), serde_json::json!(r));
                }
                let mut physics = Map::new();
                physics.insert("pull".into(), Value::Object(po));
                out_obj.insert("physics".into(), Value::Object(physics));
            }
            Ok(out)
        }
    }
}
