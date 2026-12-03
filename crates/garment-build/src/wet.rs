//! The material-layer channel (garment state-effects S4):
//! the estate's one channel class whose target is a
//! material factor set rather than geometry.
//!
//! A garment's wet block (`WetDecl` in the template)
//! declares a response; this module resolves it per
//! material slot against the artefact's own dry factors
//! and evaluates the factor set at any wet value in
//! [0, 1]. The law:
//!
//! - albedo(w)  = dry_albedo * (1 + (darken - 1) * w)
//!   per colour channel (alpha unchanged);
//! - roughness(w) = dry + (wet_end - dry) * w, where
//!   wet_end = clamp01(dry - (roughness_hi -
//!   roughness_lo)): the response is the declared span,
//!   anchored at each slot's own dry roughness (slots
//!   differ in dry roughness; an absolute law would be
//!   unsatisfiable across slots);
//! - metallic(w) = dry metallic (wet changes no metal);
//! - transmission(w) = translucency * w.
//!
//! Endpoint law: at w = 0 every factor equals the dry
//! factor EXACTLY (the dry build's materials are the
//! wet = 0 wet build's materials); at w = 1 every factor
//! equals the resolved response end. The factor census
//! (`judge_factors`) verifies both endpoints against the
//! artefact's own materials, never against the table
//! that declared them (the L-228 corollary: presence and
//! values are proven on the artefact).
//!
//! THE SHARED CONTRACT (the GB3 join). This channel is
//! designed once for two consumers. The garment consumer
//! is this module: the scalar is the reserved channel
//! name `Wet`, the response vocabulary is the template
//! wet block, the factor set is {albedo multiplier,
//! roughness span, transmission}. GB3's sweat sub-gap
//! (rig-lessons L-228: a specular/sheen term with no
//! carrier in the freeze format) consumes the same
//! channel mechanics — one bounded scalar, a per-slot
//! response resolved against the artefact's dry factors,
//! endpoint identity at 0, artefact-verified
//! declarations — with its own response vocabulary in
//! its own format (sweat declares a sheen/specular
//! response on skin slots; it does not darken albedo
//! the way water darkens fabric, so the vocabulary is
//! per-surface while the mechanics are shared). The
//! factor-law test vectors in FORMATS.md (S4 section)
//! are the contract surface GB3's implementation gates
//! against; no redesign is needed on either side.

use crate::error::GwbResult;
use crate::template::WetDecl;
use serde_json::{json, Value};

/// The reserved material-layer channel name. In the
/// motion-clip garment group it is the one channel
/// exempt from the endpoint law (DESIGN section 4,
/// carriage amendment): a material factor may sit at
/// any point of its range at a don key.
pub const WET_CHANNEL: &str = "Wet";

/// One material slot's dry factors, read from the
/// artefact (built GLB) or from the builder's own
/// material resolution — never from a declaration.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DryFactors {
    pub albedo: [f64; 4],
    pub roughness: f64,
    pub metallic: f64,
}

/// A wet response resolved for one GLB material (one
/// style): the declaration's curves anchored at the
/// artefact's dry factors for that style.
#[derive(Debug, Clone, PartialEq)]
pub struct WetSlotResponse {
    /// The GLB material name (the style id).
    pub style: String,
    /// Template material slots resolving to this style.
    pub slots: Vec<String>,
    pub dry_albedo: [f64; 4],
    pub dry_roughness: f64,
    pub dry_metallic: f64,
    /// The resolved roughness at wet = 1.
    pub wet_roughness: f64,
    pub darken: f64,
    pub translucency: f64,
}

/// The evaluated material factor set at one wet value.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WetFactors {
    pub albedo: [f64; 4],
    pub roughness: f64,
    pub metallic: f64,
    pub transmission: f64,
}

/// The one factor law (see the module docs). Pure:
/// same inputs, same bits, on every consumer.
pub fn evaluate_factors(slot: &WetSlotResponse, wet: f64) -> WetFactors {
    let multiplier = 1.0 + (slot.darken - 1.0) * wet;
    WetFactors {
        albedo: [
            slot.dry_albedo[0] * multiplier,
            slot.dry_albedo[1] * multiplier,
            slot.dry_albedo[2] * multiplier,
            slot.dry_albedo[3],
        ],
        roughness: slot.dry_roughness + (slot.wet_roughness - slot.dry_roughness) * wet,
        metallic: slot.dry_metallic,
        transmission: slot.translucency * wet,
    }
}

/// Resolve a template wet block against dry factors:
/// one response per dry entry (per style), in the dry
/// list's order, carrying the template slots that
/// resolve to each style.
pub fn resolve_response(
    decl: &WetDecl,
    slot_styles: &[(String, String)],
    dry: &[(String, DryFactors)],
) -> Vec<WetSlotResponse> {
    let span = decl.roughness_hi - decl.roughness_lo;
    dry.iter()
        .map(|(style, factors)| WetSlotResponse {
            style: style.clone(),
            slots: slot_styles
                .iter()
                .filter(|(_, s)| s == style)
                .map(|(slot, _)| slot.clone())
                .collect(),
            dry_albedo: factors.albedo,
            dry_roughness: factors.roughness,
            dry_metallic: factors.metallic,
            wet_roughness: (factors.roughness - span).clamp(0.0, 1.0),
            darken: decl.darken,
            translucency: decl.translucency,
        })
        .collect()
}

/// Declaration census: every response must be the
/// declared block resolved by the law — the darken and
/// translucency carried verbatim, the wet roughness end
/// the declared span below the response's own dry
/// roughness (clamped at 0). Failures are
/// GWB-CHECK-WET-RANGE: the response is not the one the
/// declaration and the law produce.
pub fn judge_declaration(
    decl: &WetDecl,
    responses: &[WetSlotResponse],
) -> Vec<(&'static str, String)> {
    let span = decl.roughness_hi - decl.roughness_lo;
    let mut failures = Vec::new();
    for response in responses {
        if response.darken != decl.darken || response.translucency != decl.translucency {
            failures.push((
                "GWB-CHECK-WET-RANGE",
                format!(
                    "style `{}`: response carries darken {} / translucency {}, \
                     the wet block declares {} / {}",
                    response.style, response.darken, response.translucency, decl.darken,
                    decl.translucency
                ),
            ));
        }
        let expected_end = (response.dry_roughness - span).clamp(0.0, 1.0);
        if response.wet_roughness != expected_end {
            failures.push((
                "GWB-CHECK-WET-RANGE",
                format!(
                    "style `{}`: wet roughness end {} is not the declared span \
                     (dry {} - span {}) = {}",
                    response.style, response.wet_roughness, response.dry_roughness, span,
                    expected_end
                ),
            ));
        }
    }
    failures
}

/// Factor census: the endpoint law against the
/// artefact's own dry factors. At wet = 0 the evaluated
/// factors must equal the artefact's dry factors
/// exactly (GWB-CHECK-WET-DRY); at wet = 1 they must
/// equal the law's response end (GWB-CHECK-WET-RANGE).
/// A response naming a style the artefact does not
/// carry fails GWB-CHECK-WET-DECL.
pub fn judge_factors(
    responses: &[WetSlotResponse],
    artefact_dry: &[(String, DryFactors)],
) -> Vec<(&'static str, String)> {
    let mut failures = Vec::new();
    for response in responses {
        let Some((_, dry)) = artefact_dry.iter().find(|(style, _)| style == &response.style)
        else {
            failures.push((
                "GWB-CHECK-WET-DECL",
                format!(
                    "style `{}`: the wet response names a material the artefact \
                     does not carry",
                    response.style
                ),
            ));
            continue;
        };
        if response.dry_albedo != dry.albedo
            || response.dry_roughness != dry.roughness
            || response.dry_metallic != dry.metallic
        {
            failures.push((
                "GWB-CHECK-WET-DRY",
                format!(
                    "style `{}`: stamped dry factors (albedo {:?}, roughness {}, \
                     metallic {}) differ from the artefact's materials \
                     (albedo {:?}, roughness {}, metallic {})",
                    response.style,
                    response.dry_albedo,
                    response.dry_roughness,
                    response.dry_metallic,
                    dry.albedo,
                    dry.roughness,
                    dry.metallic
                ),
            ));
            continue;
        }
        let at_zero = evaluate_factors(response, 0.0);
        if at_zero.albedo != dry.albedo
            || at_zero.roughness != dry.roughness
            || at_zero.metallic != dry.metallic
            || at_zero.transmission != 0.0
        {
            failures.push((
                "GWB-CHECK-WET-DRY",
                format!(
                    "style `{}`: wet = 0 does not reproduce the dry factors exactly",
                    response.style
                ),
            ));
        }
        let at_one = evaluate_factors(response, 1.0);
        let law_albedo = [
            dry.albedo[0] * response.darken,
            dry.albedo[1] * response.darken,
            dry.albedo[2] * response.darken,
            dry.albedo[3],
        ];
        if at_one.albedo != law_albedo
            || at_one.roughness != response.wet_roughness
            || at_one.metallic != dry.metallic
            || at_one.transmission != response.translucency
        {
            failures.push((
                "GWB-CHECK-WET-RANGE",
                format!(
                    "style `{}`: wet = 1 factors (albedo {:?}, roughness {}, \
                     transmission {}) are not the declared response end \
                     (albedo {:?}, roughness {}, transmission {})",
                    response.style,
                    at_one.albedo,
                    at_one.roughness,
                    at_one.transmission,
                    law_albedo,
                    response.wet_roughness,
                    response.translucency
                ),
            ));
        }
    }
    failures
}

/// The GLB extras stamp a wet build carries under
/// `extras.garment-build.wet`: the resolved response
/// (amount-free) plus the build's own wet amount. The
/// artefact carries its response so a consumer never
/// re-derives it from declarations.
pub fn stamp_json(amount: f64, responses: &[WetSlotResponse]) -> Value {
    json!({
        "channel": WET_CHANNEL,
        "amount": amount,
        "slots": responses.iter().map(|r| json!({
            "style": r.style,
            "slots": r.slots,
            "dry_albedo": r.dry_albedo,
            "dry_roughness": r.dry_roughness,
            "dry_metallic": r.dry_metallic,
            "wet_roughness": r.wet_roughness,
            "darken": r.darken,
            "translucency": r.translucency,
        })).collect::<Vec<_>>(),
    })
}

/// Read a wet stamp back (the check surface). Parse
/// failures name the field, in the checker's voice.
pub fn parse_stamp(stamp: &Value) -> Result<(f64, Vec<WetSlotResponse>), String> {
    let object = stamp
        .as_object()
        .ok_or_else(|| "wet stamp is not an object".to_string())?;
    if object.get("channel").and_then(Value::as_str) != Some(WET_CHANNEL) {
        return Err("wet stamp does not name the Wet channel".to_string());
    }
    let amount = object
        .get("amount")
        .and_then(Value::as_f64)
        .ok_or_else(|| "wet stamp carries no amount".to_string())?;
    let raw_slots = object
        .get("slots")
        .and_then(Value::as_array)
        .ok_or_else(|| "wet stamp carries no slots".to_string())?;
    let mut responses = Vec::new();
    for raw in raw_slots {
        let get_f = |key: &str| -> Result<f64, String> {
            raw.get(key)
                .and_then(Value::as_f64)
                .ok_or_else(|| format!("wet stamp slot is missing `{key}`"))
        };
        let albedo_raw = raw
            .get("dry_albedo")
            .and_then(Value::as_array)
            .ok_or_else(|| "wet stamp slot is missing `dry_albedo`".to_string())?;
        if albedo_raw.len() != 4 {
            return Err("wet stamp `dry_albedo` is not four numbers".to_string());
        }
        let mut dry_albedo = [0.0; 4];
        for (i, component) in albedo_raw.iter().enumerate() {
            dry_albedo[i] = component
                .as_f64()
                .ok_or_else(|| "wet stamp `dry_albedo` holds a non-number".to_string())?;
        }
        let slots = raw
            .get("slots")
            .and_then(Value::as_array)
            .map(|entries| {
                entries
                    .iter()
                    .filter_map(|entry| entry.as_str().map(str::to_string))
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();
        responses.push(WetSlotResponse {
            style: raw
                .get("style")
                .and_then(Value::as_str)
                .ok_or_else(|| "wet stamp slot is missing `style`".to_string())?
                .to_string(),
            slots,
            dry_albedo,
            dry_roughness: get_f("dry_roughness")?,
            dry_metallic: get_f("dry_metallic")?,
            wet_roughness: get_f("wet_roughness")?,
            darken: get_f("darken")?,
            translucency: get_f("translucency")?,
        });
    }
    Ok((amount, responses))
}

/// One evaluated factor set as report JSON.
pub fn factors_json(factors: &WetFactors) -> Value {
    json!({
        "albedo": factors.albedo,
        "roughness": factors.roughness,
        "metallic": factors.metallic,
        "transmission": factors.transmission,
    })
}

/// The build-side self-gate: resolution must satisfy
/// the declaration census and the factor census against
/// the builder's own dry factors before anything is
/// stamped. (The check surface re-runs the same judges
/// against the artefact's materials.)
pub fn judge_resolution(
    decl: &WetDecl,
    responses: &[WetSlotResponse],
    dry: &[(String, DryFactors)],
) -> GwbResult<()> {
    let mut failures = judge_declaration(decl, responses);
    failures.extend(judge_factors(responses, dry));
    match failures.into_iter().next() {
        Some((code, detail)) => Err(crate::error::GwbError::new(code, detail)),
        None => Ok(()),
    }
}
