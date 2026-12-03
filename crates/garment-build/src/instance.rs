//! The `garment-instance/1` document (garment
//! state-effects programme S1, 2026-12-03): a boudoir
//! instance kind under the family's instance law
//! (FORMATS.md, "Instance kinds"). An instance binds one
//! frozen garment template to one body and carries the
//! state the instance is authored in:
//!
//! ```text
//! garment-instance = template (frozen) + body binding + state
//! ```
//!
//! - `base_template` — a `{id, format, sha256}` reference,
//!   exactly the family's shape. Enrolment resolves it
//!   against an already-enrolled structure: an unresolvable
//!   base refuses `BDR-NOTFOUND`, a pending base refuses
//!   `BDR-PENDING`, a base whose enrolled freeze differs
//!   from the named one refuses `BDR-FREEZE` (both hashes
//!   named). Provenance is the family's manifest-grade
//!   `{source_workflow, record, date}`, all non-empty
//!   (`BDR-PROVENANCE`).
//! - `body` — the body binding reference `{id, sha256}`,
//!   the resolved document's body-ref shape.
//! - `rest_state` — the don/doff state the instance is
//!   authored in (a name from the closed set below) plus
//!   the state-channel values it rests at. Channel values
//!   validate against the base template's state anatomy:
//!   a channel the anatomy does not declare refuses by
//!   name, and any channel at all against a stateless
//!   base (a `/1` template, or a `/2` with no
//!   `state_anatomy`) refuses by name — stateless law.
//! - `states` — the per-state G4-S declaration tables
//!   (DESIGN §6): for each state, per (panel, shell)
//!   population, one of `clear` (the worn bar verbatim),
//!   `contact` (an expected press/crossing, with a depth
//!   envelope and a negative-count sign expectation — a
//!   population that reads outside its envelope fails in
//!   either direction, and the absence of a declared
//!   contact is the planted wrong-state failure
//!   `GWB-CHECK-STATE-ABSENT` at census time), or `void`
//!   (the population is expected absent). S1 carries the
//!   tables and their law; the census that executes them
//!   is S2's. Undeclared populations default to `clear` —
//!   a declaration can only be added by editing this
//!   frozen document, never by a build or a flag.
//!
//! The parse is two-stage, like the family's law:
//! `InstanceDoc::parse` runs the intrinsic law (fields,
//! shapes, ranges, the closed don set, table well-formedness);
//! `verify_base` runs the relational law against a resolved
//! base. The CLI runs both when given a base, and reports
//! the relational stage NOT RUN when it is not — never
//! silently passed.

use std::collections::BTreeMap;

use serde_json::Value;

use crate::error::{GwbError, GwbResult};
use crate::inputs::{arr_field, str_field, LoadedDoc};
use crate::template::{valid_id, Template};

/// The closed don/doff state set (DESIGN §3.3). A state
/// name outside this set refuses; evaluation of the `don`
/// track is stepwise, so no state interpolates into
/// another.
pub const DON_STATES: &[&str] = &[
    "worn",
    "loosened",
    "displaced",
    "off_held",
    "off_dropped",
    "absent",
];

/// A `{id, format, sha256}` base reference, the family's
/// instance-law shape exactly.
#[derive(Debug, Clone)]
pub struct BaseRef {
    pub id: String,
    pub format: String,
    pub sha256: String,
}

/// A `{id, sha256}` body binding reference.
#[derive(Debug, Clone)]
pub struct BodyRef {
    pub id: String,
    pub sha256: String,
}

/// Manifest-grade provenance: `{source_workflow, record,
/// date}`, all non-empty.
#[derive(Debug, Clone)]
pub struct Provenance {
    pub source_workflow: String,
    pub record: String,
    pub date: String,
}

/// The state an instance is authored in: a don-state name
/// plus the state-channel values it rests at (channel →
/// amount in [0, 1]), in document order.
#[derive(Debug, Clone)]
pub struct RestState {
    pub state: String,
    pub channels: Vec<(String, f64)>,
}

/// The negative-count sign expectation of a `contact`
/// population.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Negatives {
    Zero,
    Nonzero,
}

impl Negatives {
    pub fn as_str(&self) -> &'static str {
        match self {
            Negatives::Zero => "zero",
            Negatives::Nonzero => "nonzero",
        }
    }
}

/// One population's G4-S expectation (DESIGN §6).
#[derive(Debug, Clone, PartialEq)]
pub enum Expect {
    /// The worn bar applies verbatim: worst >= 0,
    /// negatives fail.
    Clear,
    /// The population is expected to press or cross:
    /// its worst sample must read inside `depth_m`
    /// ([min, max], both <= 0) and its negative count
    /// must match `negatives` — in either direction of
    /// failure, by name.
    Contact {
        depth_m: [f64; 2],
        negatives: Negatives,
    },
    /// The population is expected absent: the vacated
    /// region's garment-sample count must read zero.
    Void,
}

/// One (panel, shell) row of a state's G4-S table.
#[derive(Debug, Clone)]
pub struct TableEntry {
    pub panel: String,
    pub shell: String,
    pub expect: Expect,
}

/// One state's G4-S declaration table.
#[derive(Debug, Clone)]
pub struct StateTable {
    pub state: String,
    pub entries: Vec<TableEntry>,
}

/// A verified `garment-instance/1` document (intrinsic
/// law; relational law runs in `verify_base`).
pub struct InstanceDoc {
    pub loaded: LoadedDoc,
    pub id: String,
    pub version: u64,
    pub provenance: Provenance,
    pub base_template: BaseRef,
    pub body: BodyRef,
    pub rest_state: RestState,
    pub states: Vec<StateTable>,
}

/// How the caller resolved the instance's named base —
/// the enrolment states the instance law names.
pub enum BaseResolution<'a> {
    /// The base is enrolled; this is its parsed template.
    Enrolled(&'a Template),
    /// The base slot exists but its source has not landed.
    Pending,
    /// No enrolled structure carries the named id.
    NotFound,
}

fn instance_refusal(detail: String) -> GwbError {
    GwbError::new("GWB-INSTANCE", detail)
}

/// Field-strictness for the GWB-side readers (the Doc
/// machinery of template.rs is that module's own): an
/// object carrying a key outside `allowed` refuses,
/// naming the key.
fn strict_keys(value: &Value, allowed: &[&str], what: &str) -> GwbResult<()> {
    let map = value
        .as_object()
        .ok_or_else(|| GwbError::field(format!("{what}: expected an object")))?;
    let mut keys: Vec<&String> = map.keys().collect();
    keys.sort();
    for key in keys {
        if !allowed.contains(&key.as_str()) {
            return Err(GwbError::field(format!("{what}: unknown field `{key}`")));
        }
    }
    Ok(())
}

fn sha256_field(value: &Value, key: &str, what: &str) -> GwbResult<String> {
    let text = str_field(value, key, what)?;
    if text.len() != 64
        || !text
            .chars()
            .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase())
    {
        return Err(instance_refusal(format!(
            "{what}: `{key}` `{text}` is not a lowercase hex SHA-256"
        )));
    }
    Ok(text.to_string())
}

fn don_state(name: &str, what: &str) -> GwbResult<()> {
    if DON_STATES.contains(&name) {
        Ok(())
    } else {
        Err(instance_refusal(format!(
            "{what}: state `{name}` is outside the closed don set \
             (worn | loosened | displaced | off_held | off_dropped | absent)"
        )))
    }
}

fn parse_provenance(doc: &Value) -> GwbResult<Provenance> {
    let what = "instance document provenance";
    let raw = doc
        .get("provenance")
        .ok_or_else(|| GwbError::new("BDR-PROVENANCE", format!("{what}: missing `provenance`")))?;
    strict_keys(raw, &["source_workflow", "record", "date"], what)
        .map_err(|e| GwbError::new("BDR-PROVENANCE", e.detail))?;
    let mut fields = Vec::new();
    for key in ["source_workflow", "record", "date"] {
        let v = raw.get(key).and_then(Value::as_str).unwrap_or("");
        if v.is_empty() {
            return Err(GwbError::new(
                "BDR-PROVENANCE",
                format!("{what}: `{key}` is missing or empty — manifest-grade provenance names all three"),
            ));
        }
        fields.push(v.to_string());
    }
    Ok(Provenance {
        source_workflow: fields[0].clone(),
        record: fields[1].clone(),
        date: fields[2].clone(),
    })
}

fn parse_expect(entry: &Value, what: &str) -> GwbResult<Expect> {
    let kind = str_field(entry, "expect", what)?;
    match kind {
        "clear" => {
            strict_keys(entry, &["panel", "shell", "expect"], what)?;
            Ok(Expect::Clear)
        }
        "void" => {
            strict_keys(entry, &["panel", "shell", "expect"], what)?;
            Ok(Expect::Void)
        }
        "contact" => {
            strict_keys(
                entry,
                &["panel", "shell", "expect", "depth_m", "negatives"],
                what,
            )?;
            let raw = entry
                .get("depth_m")
                .and_then(Value::as_array)
                .ok_or_else(|| {
                    GwbError::field(format!("{what}: `depth_m` must be a [min_m, max_m] pair"))
                })?;
            if raw.len() != 2 {
                return Err(GwbError::field(format!(
                    "{what}: `depth_m` must be a [min_m, max_m] pair"
                )));
            }
            let (lo, hi) = (
                raw[0].as_f64().ok_or_else(|| {
                    GwbError::field(format!("{what}: `depth_m` min must be a number"))
                })?,
                raw[1].as_f64().ok_or_else(|| {
                    GwbError::field(format!("{what}: `depth_m` max must be a number"))
                })?,
            );
            if !lo.is_finite() || !hi.is_finite() || !(-0.5 <= lo && lo <= hi && hi <= 0.0) {
                return Err(instance_refusal(format!(
                    "{what}: depth envelope [{lo}, {hi}] must satisfy \
                     -0.5 <= min <= max <= 0 — a contact's worst sample \
                     presses at or below the surface; a positive max would \
                     let a clear reading pass as contact"
                )));
            }
            let negatives = match str_field(entry, "negatives", what)? {
                "zero" => Negatives::Zero,
                "nonzero" => Negatives::Nonzero,
                other => {
                    return Err(instance_refusal(format!(
                        "{what}: negatives `{other}` is not zero | nonzero"
                    )))
                }
            };
            Ok(Expect::Contact {
                depth_m: [lo, hi],
                negatives,
            })
        }
        other => Err(instance_refusal(format!(
            "{what}: expect `{other}` is not clear | contact | void"
        ))),
    }
}

impl InstanceDoc {
    /// The intrinsic law: format, envelope, provenance,
    /// field-strict shapes, the closed don set, channel
    /// value ranges, and table well-formedness. The
    /// relational law (base resolution, anatomy binding)
    /// is `verify_base`.
    pub fn parse(loaded: LoadedDoc) -> GwbResult<InstanceDoc> {
        let doc = &loaded.value;
        let what = "instance document";
        strict_keys(
            doc,
            &[
                "format",
                "id",
                "version",
                "provenance",
                "base_template",
                "body",
                "rest_state",
                "states",
            ],
            what,
        )?;
        let format = str_field(doc, "format", what)?;
        if format != "garment-instance/1" {
            return Err(GwbError::new(
                "GWB-INPUT-KIND",
                format!("instance reader consumes garment-instance/1 only; got `{format}`"),
            ));
        }
        let id = str_field(doc, "id", what)?.to_string();
        valid_id(&id, what).map_err(|e| instance_refusal(e.message))?;
        let version = doc.get("version").and_then(Value::as_u64).ok_or_else(|| {
            GwbError::field(format!("{what}: `version` must be an unsigned integer"))
        })?;
        if version < 1 {
            return Err(instance_refusal(format!(
                "{what}: version {version} is below 1"
            )));
        }
        let provenance = parse_provenance(doc)?;

        let base_raw = doc
            .get("base_template")
            .ok_or_else(|| GwbError::field(format!("{what}: missing `base_template`")))?;
        strict_keys(
            base_raw,
            &["id", "format", "sha256"],
            "instance base_template",
        )?;
        let base_template = BaseRef {
            id: str_field(base_raw, "id", "instance base_template")?.to_string(),
            format: str_field(base_raw, "format", "instance base_template")?.to_string(),
            sha256: sha256_field(base_raw, "sha256", "instance base_template")?,
        };
        if !["garment-template/1", "garment-template/2"].contains(&base_template.format.as_str()) {
            return Err(instance_refusal(format!(
                "{what}: base_template format `{}` is not a garment template token \
                 (garment-instance/1 binds garment templates only)",
                base_template.format
            )));
        }

        let body_raw = doc
            .get("body")
            .ok_or_else(|| GwbError::field(format!("{what}: missing `body`")))?;
        strict_keys(body_raw, &["id", "sha256"], "instance body")?;
        let body = BodyRef {
            id: str_field(body_raw, "id", "instance body")?.to_string(),
            sha256: sha256_field(body_raw, "sha256", "instance body")?,
        };

        let rest_raw = doc
            .get("rest_state")
            .ok_or_else(|| GwbError::field(format!("{what}: missing `rest_state`")))?;
        strict_keys(rest_raw, &["state", "channels"], "instance rest_state")?;
        let rest_name = str_field(rest_raw, "state", "instance rest_state")?.to_string();
        don_state(&rest_name, "instance rest_state")?;
        let mut rest_channels: Vec<(String, f64)> = Vec::new();
        if let Some(map) = rest_raw.get("channels") {
            let map = map.as_object().ok_or_else(|| {
                GwbError::field("instance rest_state: `channels` must be an object".into())
            })?;
            let mut names: Vec<&String> = map.keys().collect();
            names.sort();
            for name in names {
                let v = map[name].as_f64().ok_or_else(|| {
                    GwbError::field(format!(
                        "instance rest_state: channel `{name}` value must be a number"
                    ))
                })?;
                if !v.is_finite() || !(0.0..=1.0).contains(&v) {
                    return Err(instance_refusal(format!(
                        "instance rest_state: channel `{name}` rests at {v}, outside [0, 1]"
                    )));
                }
                rest_channels.push((name.clone(), v));
            }
        }
        let rest_state = RestState {
            state: rest_name,
            channels: rest_channels,
        };

        let mut states: Vec<StateTable> = Vec::new();
        for entry in arr_field(doc, "states", what)? {
            let swhat = "instance states";
            strict_keys(entry, &["state", "table"], swhat)?;
            let state = str_field(entry, "state", swhat)?.to_string();
            don_state(&state, swhat)?;
            if states.iter().any(|t: &StateTable| t.state == state) {
                return Err(instance_refusal(format!(
                    "{swhat}: state `{state}` carries two tables — one table per state"
                )));
            }
            let mut entries: Vec<TableEntry> = Vec::new();
            for row in arr_field(entry, "table", swhat)? {
                let rwhat = format!("instance state `{state}` table");
                let panel = str_field(row, "panel", &rwhat)?.to_string();
                let shell = str_field(row, "shell", &rwhat)?.to_string();
                if shell.is_empty() || shell.len() > 64 {
                    return Err(instance_refusal(format!(
                        "{rwhat}: shell name `{shell}` is empty or over 64 bytes"
                    )));
                }
                if entries
                    .iter()
                    .any(|e: &TableEntry| e.panel == panel && e.shell == shell)
                {
                    return Err(instance_refusal(format!(
                        "{rwhat}: population (panel `{panel}`, shell `{shell}`) is declared twice"
                    )));
                }
                let expect = parse_expect(row, &rwhat)?;
                entries.push(TableEntry {
                    panel,
                    shell,
                    expect,
                });
            }
            states.push(StateTable { state, entries });
        }
        if states.is_empty() {
            return Err(instance_refusal(format!(
                "{what}: `states` is empty — an instance declares at least \
                 its rest state's G4-S table"
            )));
        }
        if !states.iter().any(|t| t.state == rest_state.state) {
            return Err(instance_refusal(format!(
                "{what}: rest state `{}` carries no G4-S table — a state \
                 with no table refuses (DESIGN §6 rule 2)",
                rest_state.state
            )));
        }

        Ok(InstanceDoc {
            loaded,
            id,
            version,
            provenance,
            base_template,
            body,
            rest_state,
            states,
        })
    }

    /// The G4-S table declared for a state, if the
    /// instance carries one.
    pub fn table_for(&self, state: &str) -> Option<&StateTable> {
        self.states.iter().find(|t| t.state == state)
    }

    /// The relational law: resolve the named base and bind
    /// the instance's state vocabulary to the base
    /// template's declarations.
    ///
    /// - `NotFound` → `BDR-NOTFOUND`; `Pending` →
    ///   `BDR-PENDING` (the family's enrolment refusals).
    /// - An enrolled base whose id or freeze differs from
    ///   the named reference refuses `BDR-FREEZE` / by name.
    /// - Every rest-state channel must be declared by the
    ///   base's state anatomy; a stateless base refuses
    ///   every channel, and any non-`worn` rest state or
    ///   non-`worn` state table, by name.
    /// - Every table row must name a panel the base
    ///   declares.
    pub fn verify_base(&self, base: &BaseResolution<'_>) -> GwbResult<()> {
        let named = &self.base_template;
        let template = match base {
            BaseResolution::NotFound => {
                return Err(GwbError::new(
                    "BDR-NOTFOUND",
                    format!(
                        "instance `{}`: base template `{}` ({}) is not enrolled",
                        self.id, named.id, named.format
                    ),
                ))
            }
            BaseResolution::Pending => {
                return Err(GwbError::new(
                    "BDR-PENDING",
                    format!(
                        "instance `{}`: base template `{}` ({}) is a pending \
                         enrolment — an instance enrols only against a landed base",
                        self.id, named.id, named.format
                    ),
                ))
            }
            BaseResolution::Enrolled(t) => *t,
        };
        if template.id() != named.id {
            return Err(GwbError::new(
                "BDR-NOTFOUND",
                format!(
                    "instance `{}`: named base `{}` resolved to enrolled \
                     template `{}` — not the named base",
                    self.id,
                    named.id,
                    template.id()
                ),
            ));
        }
        if template.format() != named.format {
            return Err(GwbError::new(
                "BDR-FREEZE",
                format!(
                    "instance `{}`: named base format {} but the enrolled \
                     template `{}` is {}",
                    self.id,
                    named.format,
                    named.id,
                    template.format()
                ),
            ));
        }
        let enrolled_freeze = template.freeze_sha256();
        if enrolled_freeze != named.sha256 {
            return Err(GwbError::new(
                "BDR-FREEZE",
                format!(
                    "instance `{}`: base `{}` named freeze {} but the enrolled \
                     template freezes {}",
                    self.id, named.id, named.sha256, enrolled_freeze
                ),
            ));
        }
        let garment = match template {
            Template::Garment(g) => g,
            Template::Hair(h) => {
                return Err(instance_refusal(format!(
                    "instance `{}`: base `{}` is a hair template — \
                     garment-instance/1 binds garment templates only",
                    self.id, h.id
                )))
            }
        };
        let stateless = garment.state_anatomy.is_none();
        // Rest-state channels bind to the anatomy's
        // declarations; a stateless base refuses them all.
        for (channel, _) in &self.rest_state.channels {
            if stateless {
                return Err(instance_refusal(format!(
                    "instance `{}`: template `{}` is stateless ({} with no \
                     state_anatomy); rest-state channel `{channel}` refuses",
                    self.id, garment.id, garment.token
                )));
            }
            if !garment.declares_channel(channel) {
                return Err(instance_refusal(format!(
                    "instance `{}`: rest state names channel `{channel}`, \
                     which template `{}` does not declare",
                    self.id, garment.id
                )));
            }
        }
        if stateless && self.rest_state.state != "worn" {
            return Err(instance_refusal(format!(
                "instance `{}`: template `{}` is stateless; rest state `{}` \
                 is a state operation and refuses",
                self.id, garment.id, self.rest_state.state
            )));
        }
        for table in &self.states {
            if stateless && table.state != "worn" {
                return Err(instance_refusal(format!(
                    "instance `{}`: template `{}` is stateless; the `{}` \
                     state table is a state operation and refuses",
                    self.id, garment.id, table.state
                )));
            }
            for row in &table.entries {
                if !garment.panels.iter().any(|p| p.name == row.panel) {
                    return Err(instance_refusal(format!(
                        "instance `{}`: state `{}` table names panel `{}`, \
                         which template `{}` does not declare",
                        self.id, table.state, row.panel, garment.id
                    )));
                }
            }
        }
        Ok(())
    }

    /// The instance's declared state vocabulary, for
    /// summaries: rest state, rest channels, tabled states.
    pub fn summary_counts(&self) -> (usize, usize) {
        let rows: usize = self.states.iter().map(|t| t.entries.len()).sum();
        (self.states.len(), rows)
    }

    /// Rest-state channel values as a map (channel →
    /// amount), for consumers that key by name.
    pub fn rest_channels(&self) -> BTreeMap<&str, f64> {
        self.rest_state
            .channels
            .iter()
            .map(|(k, v)| (k.as_str(), *v))
            .collect()
    }
}
